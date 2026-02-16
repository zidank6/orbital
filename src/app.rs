use std::time::Instant;

use anyhow::Result;
use chrono::{Duration, Utc};

use crate::camera::Camera;
use crate::earth;
use crate::hud;
use crate::satellite::{SatelliteQuery, SatelliteTracker};
use crate::render::Renderer;
use crate::stars::Starfield;
use crate::sun;
use crate::types::{TermColor, Units};

/// Time acceleration factor.
/// At 1.0x (real-time), ISS orbits every ~92 minutes.
/// That's 4°/min = 0.067°/s — barely noticeable moment-to-moment,
/// but over 30-60 seconds you see continents drifting past.
const TIME_WARP: f64 = 1.0;

/// Central application state.
pub struct App {
    pub renderer: Renderer,
    pub satellite: SatelliteTracker,
    pub camera: Camera,
    pub starfield: Starfield,
    pub units: Units,
    pub should_quit: bool,
    pub start_time: Instant,
    /// Accumulated simulated time offset in seconds.
    pub sim_offset: f64,
    /// Interval between SGP4 propagations (in real seconds).
    pub sgp4_interval: f64,
    pub last_sgp4_update: f64,
    pub trail: Vec<(f64, f64)>,
    /// How often to drop a trail point (in real seconds).
    pub trail_interval: f64,
    pub last_trail_drop: f64,
    /// Smoothed FPS counter (exponential moving average).
    pub fps: f64,
    /// User's location (latitude, longitude) if known.
    pub user_location: Option<(f64, f64)>,
    /// Minutes until next overhead pass (within ~500km).
    pub next_pass_minutes: Option<i32>,
    /// Last time we calculated the next pass.
    pub last_pass_calc: f64,
}

impl App {
    pub fn new(
        width: u16,
        height: u16,
        units: Units,
        manual_location: Option<(f64, f64)>,
        sat_query: &SatelliteQuery,
    ) -> Result<Self> {
        let satellite = SatelliteTracker::new(sat_query)?;

        // Use manual location if provided, otherwise try IP geolocation.
        let user_location = manual_location.or_else(get_user_location);

        if let Some((lat, lon)) = user_location {
            eprintln!("User location: {:.2}°, {:.2}°", lat, lon);
        }

        Ok(Self {
            renderer: Renderer::new(width, height),
            satellite,
            camera: Camera::new(),
            starfield: Starfield::new(150),
            units,
            should_quit: false,
            start_time: Instant::now(),
            sim_offset: 0.0,
            sgp4_interval: 0.05, // Every 50ms (20 Hz) for smooth motion
            last_sgp4_update: 0.0,
            trail: Vec::new(),
            trail_interval: 0.5,
            last_trail_drop: 0.0,
            fps: 60.0,
            user_location,
            next_pass_minutes: None,
            last_pass_calc: 0.0,
        })
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.renderer.resize(width, height);
    }

    /// Update all state. `dt` = real seconds since last frame.
    pub fn update(&mut self, dt: f64) -> Result<()> {
        // Update FPS with exponential moving average.
        if dt > 0.0 {
            let instant_fps = 1.0 / dt;
            self.fps = self.fps * 0.95 + instant_fps * 0.05;
        }
        let elapsed = self.start_time.elapsed().as_secs_f64();

        // Advance simulation clock offset.
        // At 1.0x speed, offset shouldn't change (we stick to Utc::now).
        // At >1.0x, we accumulate extra time.
        self.sim_offset += dt * (TIME_WARP - 1.0);

        // Propagate satellite to simulated time at high frequency.
        if elapsed - self.last_sgp4_update > self.sgp4_interval {
            let sim_time = Utc::now() + Duration::seconds(self.sim_offset as i64);
            self.satellite.update_at(&sim_time)?;
            self.last_sgp4_update = elapsed;
        }

        // Drop trail points periodically.
        if elapsed - self.last_trail_drop > self.trail_interval {
            self.trail.push((
                self.satellite.latitude,
                self.satellite.longitude,
            ));
            if self.trail.len() > 80 {
                self.trail.remove(0);
            }
            self.last_trail_drop = elapsed;
        }

        // Chase cam tracks satellite.
        self.camera.follow_iss(
            self.satellite.latitude,
            self.satellite.longitude,
        );

        // Update camera physics (smooth pan damping).
        self.camera.update(dt);

        // Calculate next overhead pass every 10 seconds.
        if elapsed - self.last_pass_calc > 10.0 {
            if let Some((user_lat, user_lon)) = self.user_location {
                self.next_pass_minutes = calculate_next_pass(
                    &self.satellite,
                    user_lat,
                    user_lon,
                );
            }
            self.last_pass_calc = elapsed;
        }

        Ok(())
    }

    /// Render the full scene.
    pub fn render(&mut self) -> Result<()> {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        let sim_time = Utc::now() + Duration::seconds(self.sim_offset as i64);

        self.renderer.clear();

        let center_x = self.renderer.width as f64 / 2.0;
        let center_y = self.renderer.height as f64 / 2.0;
        let base_radius = earth::sphere_radius(self.renderer.width, self.renderer.height);
        let radius = base_radius * self.camera.effective_zoom();

        let sun_dir = sun::sun_direction(&sim_time);

        let rotation_y = self.camera.earth_rotation();
        let tilt_x = self.camera.view_tilt();

        // 1. Stars (now mutable for shooting star state)
        self.starfield.render(&mut self.renderer, elapsed);
        self.starfield.render_shooting_star(&mut self.renderer, elapsed);

        // 2. Earth sphere
        earth::render_earth(
            &mut self.renderer,
            rotation_y,
            tilt_x,
            &sun_dir,
            center_x,
            center_y,
            radius,
        );

        // 3. Orbital trail
        self.render_trail(center_x, center_y, radius, rotation_y, tilt_x);

        // 4. User location marker (if known)
        if let Some((user_lat, user_lon)) = self.user_location {
            self.render_user_marker(center_x, center_y, radius, rotation_y, tilt_x, user_lat, user_lon);
        }

        // 5. Satellite (drawn LAST so it appears on top)
        self.render_satellite(center_x, center_y, radius, rotation_y, tilt_x);

        // Calculate distance from user to satellite.
        let distance_to_sat = self.user_location.map(|(user_lat, user_lon)| {
            calculate_distance(
                user_lat, user_lon,
                self.satellite.latitude,
                self.satellite.longitude,
                self.satellite.altitude_km,
            )
        });

        // 6. HUD
        let sat_display_name = self.satellite.display_name();
        hud::render_hud(
            &mut self.renderer,
            self.satellite.latitude,
            self.satellite.longitude,
            self.satellite.altitude_km,
            self.satellite.speed_kmh(),
            &self.units,
            self.fps,
            self.camera.auto_follow,
            self.camera.zoom,
            self.user_location,
            distance_to_sat,
            &sat_display_name,
            &sim_time,
        );

        self.renderer.flush()?;
        Ok(())
    }

    /// Draw the satellite sprite on the sphere surface.
    fn render_satellite(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        rot_y: f64,
        tilt_x: f64,
    ) {
        if let Some((sx, sy, z)) = project_latlon(
            self.satellite.latitude,
            self.satellite.longitude,
            radius * 1.06, // Float slightly above sphere surface
            rot_y,
            tilt_x,
            cx,
            cy,
        ) {
            // Only draw if on the visible hemisphere.
            if z < 0.0 {
                return;
            }

            let sprite = self.satellite.sprite();
            for (ri, line) in sprite.iter().enumerate() {
                let chars: Vec<char> = line.chars().collect();
                let hw = chars.len() as i32 / 2;
                let y = sy as i32 - 1 + ri as i32;

                for (ci, ch) in chars.iter().enumerate() {
                    if *ch == ' ' {
                        continue;
                    }
                    let x = sx as i32 - hw + ci as i32;
                    if x >= 0 && x < self.renderer.width as i32
                        && y >= 0 && y < self.renderer.height as i32
                    {
                        self.renderer.draw_char(x as u16, y as u16, *ch, TermColor::White);
                    }
                }
            }
        }
    }

    /// Draw orbital trail with smooth gradient fading and varied characters.
    fn render_trail(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        rot_y: f64,
        tilt_x: f64,
    ) {
        let len = self.trail.len();
        if len == 0 {
            return;
        }

        for (i, (lat, lon)) in self.trail.iter().enumerate() {
            // age: 0.0 = oldest, 1.0 = newest (near satellite)
            let freshness = i as f64 / len as f64;

            if let Some((sx, sy, z)) = project_latlon(
                *lat, *lon, radius * 1.02, rot_y, tilt_x, cx, cy,
            ) {
                if z < 0.0 {
                    continue;
                }
                let x = sx as u16;
                let y = sy as u16;
                if x < self.renderer.width && y < self.renderer.height {
                    let (ch, color) = if freshness > 0.9 {
                        ('●', TermColor::TrailBright)
                    } else if freshness > 0.75 {
                        ('○', TermColor::TrailBright)
                    } else if freshness > 0.55 {
                        ('•', TermColor::TrailMid)
                    } else if freshness > 0.35 {
                        ('·', TermColor::TrailMid)
                    } else if freshness > 0.15 {
                        ('·', TermColor::TrailDim)
                    } else if freshness > 0.05 {
                        ('.', TermColor::DarkGray)
                    } else {
                        continue;
                    };
                    self.renderer.draw_char(x, y, ch, color);
                }
            }
        }
    }

    /// Draw the user's location marker on the globe.
    fn render_user_marker(
        &mut self,
        cx: f64,
        cy: f64,
        radius: f64,
        rot_y: f64,
        tilt_x: f64,
        user_lat: f64,
        user_lon: f64,
    ) {
        if let Some((sx, sy, z)) = project_latlon(
            user_lat, user_lon, radius * 1.01, rot_y, tilt_x, cx, cy,
        ) {
            if z < radius * 0.1 {
                return;
            }

            let dx = sx - cx;
            let dy = (sy - cy) * 2.0;
            let screen_dist = (dx * dx + dy * dy).sqrt();
            if screen_dist > radius * 0.95 {
                return;
            }

            let x = sx as i32;
            let y = sy as i32;

            if x >= 2 && x < (self.renderer.width as i32 - 3)
                && y >= 1 && y < (self.renderer.height as i32 - 1)
            {
                self.renderer.draw_str((x - 1) as u16, (y - 1) as u16, "YOU", TermColor::Cyan);
                self.renderer.draw_char(x as u16, y as u16, '◉', TermColor::Cyan);
            }
        }
    }
}

/// Get user's approximate location via IP geolocation.
fn get_user_location() -> Option<(f64, f64)> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .ok()?;

    let response = client
        .get("http://ip-api.com/json/?fields=lat,lon,status")
        .send()
        .ok()?;

    let json: serde_json::Value = response.json().ok()?;

    if json.get("status")?.as_str()? == "success" {
        let lat = json.get("lat")?.as_f64()?;
        let lon = json.get("lon")?.as_f64()?;
        Some((lat, lon))
    } else {
        None
    }
}

/// Calculate minutes until the satellite passes within ~1000km of the user.
fn calculate_next_pass(tracker: &SatelliteTracker, user_lat: f64, user_lon: f64) -> Option<i32> {
    let max_minutes = 180;
    let step_minutes = 1;

    for minutes in (0..max_minutes).step_by(step_minutes) {
        let iss_lat = tracker.latitude;
        let iss_lon = tracker.longitude;

        let orbit_period = 92.0;
        let phase = (minutes as f64 / orbit_period) * 2.0 * std::f64::consts::PI;

        let future_lon = iss_lon - (minutes as f64 * 4.0);
        let future_lon = ((future_lon + 180.0) % 360.0) - 180.0;
        let future_lat = 51.6 * (phase + (iss_lat / 51.6).asin()).sin();

        let lat1 = user_lat.to_radians();
        let lat2 = future_lat.to_radians();
        let dlon = (user_lon - future_lon).to_radians();

        let cos_dist = lat1.sin() * lat2.sin() + lat1.cos() * lat2.cos() * dlon.cos();
        let dist_rad = cos_dist.clamp(-1.0, 1.0).acos();
        let dist_km = dist_rad * 6371.0;

        if dist_km < 1000.0 {
            return Some(minutes as i32);
        }
    }

    None
}

/// Calculate 3D distance from user to satellite in kilometers.
fn calculate_distance(
    user_lat: f64, user_lon: f64,
    sat_lat: f64, sat_lon: f64,
    sat_alt_km: f64,
) -> f64 {
    let earth_radius = 6371.0;

    let lat1 = user_lat.to_radians();
    let lon1 = user_lon.to_radians();
    let lat2 = sat_lat.to_radians();
    let lon2 = sat_lon.to_radians();

    let user_x = earth_radius * lat1.cos() * lon1.cos();
    let user_y = earth_radius * lat1.cos() * lon1.sin();
    let user_z = earth_radius * lat1.sin();

    let sat_r = earth_radius + sat_alt_km;
    let sat_x = sat_r * lat2.cos() * lon2.cos();
    let sat_y = sat_r * lat2.cos() * lon2.sin();
    let sat_z = sat_r * lat2.sin();

    let dx = sat_x - user_x;
    let dy = sat_y - user_y;
    let dz = sat_z - user_z;

    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Project a (lat, lon) to screen coordinates using the SAME rotation
/// matrices as earth.rs.
fn project_latlon(
    lat_deg: f64,
    lon_deg: f64,
    radius: f64,
    rotation_y: f64,
    tilt_x: f64,
    center_x: f64,
    center_y: f64,
) -> Option<(f64, f64, f64)> {
    let phi = (90.0 - lat_deg).to_radians();
    let theta = (lon_deg + 180.0).to_radians();

    let (sp, cp) = (phi.sin(), phi.cos());
    let (st, ct) = (theta.sin(), theta.cos());

    let x = radius * sp * ct;
    let y = radius * cp;
    let z = radius * sp * st;

    let (ca, sa) = (rotation_y.cos(), rotation_y.sin());
    let x1 = x * ca + z * sa;
    let y1 = y;
    let z1 = -x * sa + z * ca;

    let (cti, sti) = (tilt_x.cos(), tilt_x.sin());
    let x2 = x1;
    let y2 = y1 * cti - z1 * sti;
    let z2 = y1 * sti + z1 * cti;

    let aspect = 0.5;
    let screen_x = center_x - x2;
    let screen_y = center_y - y2 * aspect;

    Some((screen_x, screen_y, z2))
}
