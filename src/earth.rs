use std::f64::consts::PI;

use crate::geography::{self, Biome};
use crate::render::Renderer;
use crate::types::{Cell, TermColor, Vec3};

/// Render Earth as a 100% solid, richly colored 3D sphere with atmospheric glow.
///
/// APPROACH: Screen-space ray casting (not forward sphere sampling).
///
/// Instead of iterating over sphere surface points and projecting to screen
/// (which leaves gaps), we iterate over EVERY screen pixel and check if it
/// falls inside the sphere circle. If yes, we compute the 3D sphere point,
/// inverse-rotate to get world-space lat/lon, and look up geography.
///
/// This guarantees 100% pixel fill — every pixel inside the sphere is colored.
/// It's also more efficient: we only compute pixels that are actually visible.
pub fn render_earth(
    renderer: &mut Renderer,
    rotation_y: f64,
    tilt_x: f64,
    sun_dir: &Vec3,
    center_x: f64,
    center_y: f64,
    radius: f64,
) {
    let w = renderer.width as usize;
    let h = renderer.height as usize;

    // Precompute rotation trig for INVERSE rotation (view → world).
    let (ca, sa) = (rotation_y.cos(), rotation_y.sin());
    let (ct, st) = (tilt_x.cos(), tilt_x.sin());

    let aspect = 0.5; // Terminal chars are ~2x taller than wide.
    let r2 = radius * radius;

    // Atmospheric glow extends slightly beyond the sphere.
    let atmo_outer = radius * 1.08;
    let atmo_outer2 = atmo_outer * atmo_outer;

    // Rotate sun direction into view space (once, not per-pixel).
    // Forward rotation: Rx(tilt) * Ry(rot) applied to world coords.
    let sx1 = sun_dir.x * ca + sun_dir.z * sa;
    let sy1 = sun_dir.y;
    let sz1 = -sun_dir.x * sa + sun_dir.z * ca;
    let sun_vx = sx1;
    let sun_vy = sy1 * ct - sz1 * st;
    let sun_vz = sy1 * st + sz1 * ct;

    // Iterate every screen pixel.
    for sy in 0..h {
        for sx in 0..w {
            // Convert screen pixel to view-space coordinates.
            // Note: Screen Y increases downward, but we want north (positive Y) at top.
            let vx = -(sx as f64 - center_x);
            let vy = (center_y - sy as f64) / aspect; // Flip Y so north is up.

            // Check if this pixel is inside the sphere circle.
            let d2 = vx * vx + vy * vy;

            // ── ATMOSPHERIC GLOW ──
            // Draw glow in the ring between sphere edge and outer atmosphere.
            if d2 >= r2 && d2 < atmo_outer2 {
                // How far into the atmosphere (0 = sphere edge, 1 = outer edge)
                let atmo_dist = ((d2).sqrt() - radius) / (atmo_outer - radius);

                // Only glow on the lit side (check if this direction faces the sun)
                let norm_vx = vx / d2.sqrt();
                let norm_vy = vy / d2.sqrt();
                let sun_facing = norm_vx * sun_vx + norm_vy * sun_vy;

                // Stronger glow on the sunlit side
                let glow_intensity = (1.0 - atmo_dist) * (0.3 + sun_facing.max(0.0) * 0.7);

                if glow_intensity > 0.1 {
                    let (ch, color) = if glow_intensity > 0.6 {
                        ('░', TermColor::AtmoBright)
                    } else if glow_intensity > 0.35 {
                        ('·', TermColor::AtmoMid)
                    } else {
                        ('.', TermColor::AtmoDim)
                    };
                    renderer.set(
                        sx as u16, sy as u16,
                        Cell { ch, fg: color, bg: TermColor::Reset },
                    );
                }
                continue;
            }

            if d2 >= r2 {
                continue; // Outside sphere and atmosphere — skip.
            }

            // Compute z on the FRONT face of the sphere.
            let vz = (r2 - d2).sqrt();

            // View-space surface normal (unit sphere).
            let nx = vx / radius;
            let ny = vy / radius;
            let nz = vz / radius;

            // ── ATMOSPHERIC RIM (inside sphere, near edge) ──
            // nz approaches 0 at the silhouette edge.
            let rim_factor = 1.0 - nz; // 0 at center, 1 at edge

            // ── SHAPE BRIGHTNESS (camera-facing light, always in view space) ──
            let raw_shape = (nx * 0.25 + ny * 0.40 + nz * 0.88).max(0.0);
            let shape = 0.30 + raw_shape * 0.70; // Floor: never too dark.

            // ── SUN DOT (both in view space) ──
            let sun_dot = nx * sun_vx + ny * sun_vy + nz * sun_vz;

            // ── INVERSE ROTATION: view → world ──
            // Undo Rx (tilt around X axis):
            let wx1 = vx;
            let wy1 = vy * ct + vz * st;
            let wz1 = -vy * st + vz * ct;
            // Undo Ry (rotation around Y axis):
            let wx = wx1 * ca - wz1 * sa;
            let wy = wy1;
            let wz = wx1 * sa + wz1 * ca;

            // ── WORLD COORDS → LAT/LON ──
            let phi = (wy / radius).clamp(-1.0, 1.0).acos(); // 0 = north pole, PI = south pole
            let theta_raw = wz.atan2(wx); // [-PI, PI]
            let theta = if theta_raw < 0.0 { theta_raw + 2.0 * PI } else { theta_raw };

            let lat_deg = 90.0 - phi.to_degrees();
            let lon_deg = theta.to_degrees() - 180.0;

            // ── GEOGRAPHY LOOKUP ──
            let is_land = geography::is_land(lat_deg, lon_deg);
            let is_ice = geography::is_ice(lat_deg);
            let elevation = if is_land {
                geography::elevation(lat_deg, lon_deg)
            } else {
                0.0
            };

            // Dither using WORLD-SPACE coordinates, not screen coords.
            // Screen-space dither aligns with rows → visible horizontal bands.
            // World-space dither rotates with the Earth → no screen-aligned patterns.
            let dither = dither_noise(
                (lat_deg * 10.0) as i32,
                (lon_deg * 10.0) as i32,
            );
            let (mut ch, mut color) = pick_appearance(
                shape, sun_dot, dither, lat_deg, lon_deg,
                is_land, is_ice, elevation, rim_factor,
            );

            // ── RIM LIGHTING on day side ──
            // Add cyan tint to the very edge of the sphere on the lit side.
            if rim_factor > 0.85 && sun_dot > 0.0 {
                let rim_strength = (rim_factor - 0.85) / 0.15 * sun_dot;
                if rim_strength > 0.5 {
                    color = TermColor::AtmoBright;
                    ch = '▓';
                } else if rim_strength > 0.25 {
                    color = TermColor::AtmoMid;
                }
            }

            renderer.set(
                sx as u16, sy as u16,
                Cell { ch, fg: color, bg: TermColor::Reset },
            );
        }
    }

    // City lights on the night side.
    render_city_lights(renderer, rotation_y, tilt_x, sun_dir, center_x, center_y, radius);

    // Aurora borealis/australis near the poles on the night side.
    render_aurora(renderer, rotation_y, tilt_x, sun_dir, center_x, center_y, radius);
}

/// Render city lights as warm amber dots on the night side.
/// Uses brightness-scaled rendering for megacities vs smaller cities.
fn render_city_lights(
    renderer: &mut Renderer,
    rot_y: f64,
    tilt_x: f64,
    sun_dir: &Vec3,
    cx: f64,
    cy: f64,
    radius: f64,
) {
    let (ca, sa) = (rot_y.cos(), rot_y.sin());
    let (ct, st) = (tilt_x.cos(), tilt_x.sin());

    // Rotate sun to view space (once).
    let sx1 = sun_dir.x * ca + sun_dir.z * sa;
    let sy1 = sun_dir.y;
    let sz1 = -sun_dir.x * sa + sun_dir.z * ca;
    let svx = sx1;
    let svy = sy1 * ct - sz1 * st;
    let svz = sy1 * st + sz1 * ct;

    let city_lights = geography::get_city_lights();

    for city in &city_lights {
        let phi = (90.0 - city.lat).to_radians();
        let theta = (city.lon + 180.0).to_radians();
        let (sp, cp) = (phi.sin(), phi.cos());
        let (s_th, c_th) = (theta.sin(), theta.cos());

        // World-space position matching render_earth:
        // wx = r * cos(theta) -> x
        // wz = r * sin(theta) -> z
        let x = radius * sp * c_th;
        let y = radius * cp;
        let z = radius * sp * s_th;

        // Forward rotation to view space.
        let x1 = x * ca + z * sa;
        let y1 = y;
        let z1 = -x * sa + z * ca;
        let x2 = x1;
        let y2 = y1 * ct - z1 * st;
        let z2 = y1 * st + z1 * ct;

        // Only visible (front face).
        if z2 < radius * 0.05 {
            continue;
        }

        // Check if night side.
        let nx2 = x2 / radius;
        let ny2 = y2 / radius;
        let nz2 = z2 / radius;

        let sun_dot = nx2 * svx + ny2 * svy + nz2 * svz;
        
        // Screen projection matching render_earth
        // render_earth: vx = -(sx - cx)  =>  sx = cx - vx
        // We have x2 corresponding to vx.
        let screen_x = (cx - x2) as i32;
        let screen_y = (cy - y2 * 0.5) as i32;

        if screen_x >= 0 && screen_x < renderer.width as i32
            && screen_y >= 0 && screen_y < renderer.height as i32
        {
            let b = city.brightness;

            if sun_dot <= -0.05 {
                // ── Night Side Rendering ──
                // Brightness-based rendering with warm amber glow.
                if b >= 0.9 {
                    // Megacity — bright core with warm glow halo.
                    renderer.draw_char(screen_x as u16, screen_y as u16, '★', TermColor::CityLight);
                    // Inner glow ring only (no outer ring).
                    for (dx, dy) in &[(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let gx = screen_x + dx;
                        let gy = screen_y + dy;
                        if gx >= 0 && gx < renderer.width as i32 && gy >= 0 && gy < renderer.height as i32 {
                            renderer.draw_char(gx as u16, gy as u16, '·', TermColor::CityGlow);
                        }
                    }
                } else if b >= 0.7 {
                    // Major city — bright dot (no glow).
                    renderer.draw_char(screen_x as u16, screen_y as u16, '●', TermColor::CityLight);
                } else if b >= 0.5 {
                    // Medium city — bright dot.
                    renderer.draw_char(screen_x as u16, screen_y as u16, '·', TermColor::CityLight);
                } else if b >= 0.3 {
                    // Small city — dim dot.
                    renderer.draw_char(screen_x as u16, screen_y as u16, '·', TermColor::CityGlow);
                } else {
                    // Tiny city — faint glow.
                    renderer.draw_char(screen_x as u16, screen_y as u16, '·', TermColor::CityGlow);
                }
            } else {
                // ── Day Side Rendering ──
                // Subtle marker for major cities to help orientation.
                if b >= 0.7 {
                    renderer.draw_char(screen_x as u16, screen_y as u16, '·', TermColor::DarkGray);
                }
            }
        }
    }
}

/// Render aurora borealis (north) and australis (south) near the poles on the night side.
/// Aurora appears as shimmering curtains of green/teal/purple light.
fn render_aurora(
    renderer: &mut Renderer,
    rot_y: f64,
    tilt_x: f64,
    sun_dir: &Vec3,
    cx: f64,
    cy: f64,
    radius: f64,
) {
    let (ca, sa) = (rot_y.cos(), rot_y.sin());
    let (ct, st) = (tilt_x.cos(), tilt_x.sin());

    // Rotate sun to view space for night-side check.
    let sx1 = sun_dir.x * ca + sun_dir.z * sa;
    let sy1 = sun_dir.y;
    let sz1 = -sun_dir.x * sa + sun_dir.z * ca;
    let sun_vx = sx1;
    let sun_vy = sy1 * ct - sz1 * st;
    let sun_vz = sy1 * st + sz1 * ct;

    // Use time-based seed for animation.
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();

    // Aurora bands at approximately 65-75° latitude (auroral oval).
    let aurora_latitudes: &[(f64, bool)] = &[
        (68.0, true),  // North
        (70.0, true),
        (72.0, true),
        (-68.0, false), // South
        (-70.0, false),
        (-72.0, false),
    ];

    for (lat, _is_north) in aurora_latitudes {
        // Sample points along the latitude circle.
        for lon_step in 0..36 {
            let lon = (lon_step as f64) * 10.0 - 180.0;

            // Add some variation to position.
            let wave = (lon * 0.1 + time * 0.3).sin() * 2.0;
            let adj_lat = lat + wave;

            let phi = (90.0 - adj_lat).to_radians();
            let theta = (lon + 180.0).to_radians();
            let (sp, cp) = (phi.sin(), phi.cos());
            let (s_th, c_th) = (theta.sin(), theta.cos());

            // World-space position on sphere surface.
            let x = radius * sp * c_th;
            let y = radius * cp;
            let z = radius * sp * s_th;

            // Forward rotation to view space.
            let x1 = x * ca + z * sa;
            let y1 = y;
            let z1 = -x * sa + z * ca;
            let x2 = x1;
            let y2 = y1 * ct - z1 * st;
            let z2 = y1 * st + z1 * ct;

            // Only visible (front face).
            if z2 < radius * 0.1 {
                continue;
            }

            // Check if on night side.
            let nx = sp * c_th;
            let ny = cp;
            let nz = sp * s_th;
            let nx1 = nx * ca + nz * sa;
            let ny1 = ny;
            let nz1 = -nx * sa + nz * ca;
            let nx2 = nx1;
            let ny2 = ny1 * ct - nz1 * st;
            let nz2 = ny1 * st + nz1 * ct;

            let sun_dot = nx2 * sun_vx + ny2 * sun_vy + nz2 * sun_vz;
            if sun_dot > 0.1 {
                continue; // Not on night side.
            }

            // Project to screen (flip Y so north is up).
            let screen_x = (cx - x2) as i32;
            let screen_y = (cy - y2 * 0.5) as i32;

            if screen_x >= 0 && screen_x < renderer.width as i32
                && screen_y >= 0 && screen_y < renderer.height as i32
            {
                // Shimmer effect - brightness varies with position and time.
                let shimmer = ((lon * 0.2 + time * 2.0).sin() * 0.5 + 0.5)
                    * ((adj_lat * 0.3 + time * 1.5).cos() * 0.3 + 0.7);

                if shimmer > 0.7 {
                    renderer.draw_char(screen_x as u16, screen_y as u16, '▒', TermColor::AuroraBright);
                } else if shimmer > 0.5 {
                    renderer.draw_char(screen_x as u16, screen_y as u16, '░', TermColor::AuroraMid);
                } else if shimmer > 0.3 {
                    renderer.draw_char(screen_x as u16, screen_y as u16, '·', TermColor::AuroraDim);
                }
            }
        }
    }
}

/// Pseudo-random noise from integer coordinates.
/// Uses a fast integer hash for deterministic, repeatable noise.
fn dither_noise(x: i32, y: i32) -> f64 {
    let mut n = x.wrapping_mul(374761393);
    n = (n ^ y.wrapping_mul(668265263)).wrapping_add(x ^ y);
    n = ((n ^ (n >> 13)).wrapping_mul(1274126177)) ^ (n >> 16);
    (n & 0xFFF) as f64 / 4095.0 - 0.5
}

/// Per-pixel appearance based on biome, daylight, and shape brightness.
fn pick_appearance(
    shape: f64,
    sun_dot: f64,
    dither: f64,
    lat: f64,
    lon: f64,
    is_land: bool,
    is_ice: bool,
    elevation: f64,
    _rim_factor: f64,
) -> (char, TermColor) {
    // Stronger dither (0.15) to break up banding between brightness levels.
    let b = (shape + dither * 0.15).clamp(0.0, 1.0);

    let daylight = if sun_dot > 0.1 {
        1.0
    } else if sun_dot > -0.1 {
        (sun_dot + 0.1) / 0.2
    } else {
        0.0
    };

    // ── Night ───────────────────────────────────────────────────────
    // Dim but distinguishable: continents, ocean, and ice are visible
    // while still clearly reading as nighttime.
    if daylight < 0.05 {
        if is_ice {
            return ('-', TermColor::NightIce);
        }
        if is_land {
            let biome = geography::biome(lat, lon);
            let ch = if elevation > 0.6 {
                '^'
            } else {
                pick_from(&['.', ':'], b)
            };
            let color = match biome {
                Biome::Desert => TermColor::NightDesert,
                _ => TermColor::NightLand,
            };
            return (ch, color);
        }
        return ('·', TermColor::NightOcean);
    }

    // ── Twilight ────────────────────────────────────────────────────
    if daylight < 0.5 {
        let tb = b * (0.3 + daylight * 0.7);
        if is_ice {
            return (pick_from(&['-', '=', '*'], tb), TermColor::Gray);
        }
        if is_land {
            let biome = geography::biome(lat, lon);
            let ch = if elevation > 0.6 { '^' } else { pick_from(&[':', '=', '#'], tb) };
            let color = match biome {
                Biome::Desert => TermColor::Brown,
                _ => TermColor::DarkGreen,
            };
            return (ch, color);
        }
        return (pick_from(&['-', '~', '≈'], tb), TermColor::DarkBlue);
    }

    // ── Day ─────────────────────────────────────────────────────────

    if is_ice {
        let ch = pick_from(&['=', '*', '#', '@'], b);
        return (ch, if b > 0.5 { TermColor::IceBright } else { TermColor::White });
    }

    if is_land {
        if elevation > 0.6 {
            return ('^', TermColor::Brown);
        }

        let biome = geography::biome(lat, lon);
        match biome {
            Biome::Desert => {
                let ch = pick_from(&['~', '≈', '~', '='], b);
                (ch, if b > 0.5 { TermColor::Sand } else { TermColor::Yellow })
            }
            Biome::Tropical => {
                let ch = pick_from(&['#', '%', '@', '#', '%'], b);
                (ch, TermColor::Jungle)
            }
            Biome::Temperate => {
                let ch = pick_from(&['=', '+', '#', '%', '@'], b);
                (ch, TermColor::Green)
            }
            Biome::Boreal => {
                let ch = pick_from(&[':', '=', '+', '#'], b);
                (ch, TermColor::DarkGreen)
            }
            Biome::Tundra => {
                let ch = pick_from(&['-', '=', '+', '#'], b);
                (ch, TermColor::Tundra)
            }
        }
    } else {
        // Ocean — check for coastal shading.
        let coastal = geography::is_coastal(lat, lon);
        if coastal {
            let ch = pick_from(&['~', '≈', '~', '≈'], b);
            (ch, TermColor::ShallowOcean)
        } else {
            let ch = pick_from(&['-', '=', '~', '≈'], b);
            (ch, if b > 0.6 { TermColor::Blue } else { TermColor::DeepOcean })
        }
    }
}

#[inline]
fn pick_from(chars: &[char], brightness: f64) -> char {
    let max = chars.len() - 1;
    let idx = (brightness * max as f64) as usize;
    chars[idx.min(max)]
}

pub fn sphere_radius(term_width: u16, term_height: u16) -> f64 {
    let max_h = term_height as f64 * 0.8;
    let max_w = term_width as f64 * 0.38;
    let r = max_h.min(max_w);
    r.max(20.0)
}
