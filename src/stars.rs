use crate::render::Renderer;
use crate::types::TermColor;

/// Starfield renderer — draws a dense, dynamic starfield with:
/// - Multiple star layers (bright, medium, dim)
/// - Realistic twinkling with varying frequencies
/// - Milky Way band across the sky
/// - Occasional shooting stars
pub struct Starfield {
    /// Bright foreground stars — fewer but more visible.
    bright_stars: Vec<Star>,
    /// Medium brightness stars — the bulk of visible stars.
    medium_stars: Vec<Star>,
    /// Dim background stars — subtle fill.
    dim_stars: Vec<Star>,
    /// Milky Way "stars" — dense cluster along a band.
    milky_way: Vec<Star>,
    /// Active shooting stars.
    shooting_stars: Vec<ShootingStar>,
    /// Time since last shooting star spawn check.
    last_spawn_check: f64,
}

struct Star {
    /// Normalized position (0.0 to 1.0) — multiplied by terminal size at render time.
    x: f64,
    y: f64,
    /// Base brightness level (0.0 to 1.0).
    brightness: f64,
    /// Phase offset for twinkling animation so they don't all blink together.
    phase: f64,
    /// Twinkle frequency — some stars flicker faster than others.
    frequency: f64,
}

struct ShootingStar {
    /// Starting position (normalized).
    start_x: f64,
    start_y: f64,
    /// Direction and speed.
    dx: f64,
    dy: f64,
    /// How long this star has been active.
    age: f64,
    /// Total lifetime before fading.
    lifetime: f64,
    /// Trail length in characters.
    length: usize,
}

impl Starfield {
    /// Generate a new starfield with multiple layers for depth.
    pub fn new(_count: usize) -> Self {
        let mut seed: u64 = 42;

        // Bright stars — rare but eye-catching.
        let bright_stars = generate_stars(&mut seed, 40, 0.7, 1.0, 1.5, 3.0);

        // Medium stars — the main visible layer.
        let medium_stars = generate_stars(&mut seed, 120, 0.4, 0.7, 1.0, 2.5);

        // Dim stars — subtle background fill.
        let dim_stars = generate_stars(&mut seed, 200, 0.15, 0.4, 0.5, 2.0);

        // Milky Way — dense band across the sky (diagonal from lower-left to upper-right).
        let milky_way = generate_milky_way(&mut seed, 300);

        Self {
            bright_stars,
            medium_stars,
            dim_stars,
            milky_way,
            shooting_stars: Vec::new(),
            last_spawn_check: 0.0,
        }
    }

    /// Render all star layers. Stars are drawn before Earth so the sphere covers them.
    pub fn render(&mut self, renderer: &mut Renderer, time: f64) {
        let width = renderer.width as f64;
        let height = renderer.height as f64;

        // Render layers from back to front.
        self.render_milky_way(renderer, width, height, time);
        self.render_layer(renderer, &self.dim_stars, width, height, time);
        self.render_layer(renderer, &self.medium_stars, width, height, time);
        self.render_layer(renderer, &self.bright_stars, width, height, time);
    }

    fn render_milky_way(&self, renderer: &mut Renderer, width: f64, height: f64, time: f64) {
        for star in &self.milky_way {
            let x = (star.x * width) as u16;
            let y = (star.y * height) as u16;

            if x >= renderer.width || y >= renderer.height {
                continue;
            }

            // Subtle, slow twinkling for the Milky Way.
            let twinkle = (time * star.frequency * 0.3 + star.phase).sin() * 0.2 + 0.8;
            let brightness = star.brightness * twinkle;

            // Milky Way uses subtle purple-white tones.
            let ch = if brightness > 0.5 { '·' } else { '.' };
            let color = if brightness > 0.6 {
                TermColor::MilkyWay
            } else {
                TermColor::StarDim
            };

            renderer.draw_char(x, y, ch, color);
        }
    }

    fn render_layer(&self, renderer: &mut Renderer, stars: &[Star], width: f64, height: f64, time: f64) {
        for star in stars {
            let x = (star.x * width) as u16;
            let y = (star.y * height) as u16;

            if x >= renderer.width || y >= renderer.height {
                continue;
            }

            // Multi-frequency twinkling for more natural variation.
            let twinkle1 = (time * star.frequency + star.phase).sin();
            let twinkle2 = (time * star.frequency * 2.3 + star.phase * 1.7).sin() * 0.3;
            let twinkle = (twinkle1 + twinkle2) * 0.25 + 0.75;
            let brightness = star.brightness * twinkle;

            // Pick character based on brightness — more variety.
            let ch = if brightness > 0.85 {
                '✦'
            } else if brightness > 0.7 {
                '*'
            } else if brightness > 0.55 {
                '+'
            } else if brightness > 0.4 {
                '·'
            } else if brightness > 0.25 {
                '.'
            } else {
                continue; // Too dim to render.
            };

            // Color varies with brightness for more depth.
            let color = if brightness > 0.75 {
                TermColor::StarBright
            } else if brightness > 0.5 {
                TermColor::White
            } else if brightness > 0.3 {
                TermColor::Gray
            } else {
                TermColor::StarDim
            };

            renderer.draw_char(x, y, ch, color);
        }
    }

    /// Spawn and render shooting stars. Called every frame.
    pub fn render_shooting_star(&mut self, renderer: &mut Renderer, time: f64) {
        let dt = time - self.last_spawn_check;

        // Check for new shooting star spawn every frame.
        // Average: 1-2 per minute (spawn probability ~0.03 per second).
        if dt > 0.0 {
            let spawn_chance = dt * 0.035; // ~2 per minute
            let seed = lcg_next((time * 1000.0) as u64);
            let roll = (seed % 10000) as f64 / 10000.0;

            if roll < spawn_chance && self.shooting_stars.len() < 3 {
                self.spawn_shooting_star(time);
            }
            self.last_spawn_check = time;
        }

        // Update and render active shooting stars.
        let width = renderer.width as f64;
        let height = renderer.height as f64;

        self.shooting_stars.retain_mut(|star| {
            star.age += dt.max(0.016); // Ensure minimum time step.

            if star.age >= star.lifetime {
                return false; // Remove expired star.
            }

            let progress = star.age / star.lifetime;

            // Draw the shooting star trail.
            for i in 0..star.length {
                let t = i as f64 / star.length as f64;
                let trail_offset = progress * 0.15; // How far the head has traveled.

                let x = ((star.start_x + star.dx * (trail_offset - t * 0.08)) * width) as i32;
                let y = ((star.start_y + star.dy * (trail_offset - t * 0.04)) * height) as i32;

                if x >= 0 && x < renderer.width as i32 && y >= 0 && y < renderer.height as i32 {
                    let fade = 1.0 - t;
                    let age_fade = 1.0 - (progress * 0.5); // Fade out as it ages.

                    let (ch, color) = if i == 0 && fade * age_fade > 0.7 {
                        ('★', TermColor::ShootingStar)
                    } else if fade * age_fade > 0.5 {
                        ('─', TermColor::White)
                    } else if fade * age_fade > 0.3 {
                        ('-', TermColor::Gray)
                    } else {
                        ('·', TermColor::StarDim)
                    };

                    renderer.draw_char(x as u16, y as u16, ch, color);
                }
            }

            true // Keep this star.
        });
    }

    fn spawn_shooting_star(&mut self, time: f64) {
        let seed = lcg_next((time * 7919.0) as u64);

        // Start from upper portion of screen.
        let start_x = (lcg_next(seed) % 8000) as f64 / 10000.0 + 0.1;
        let start_y = (lcg_next(lcg_next(seed)) % 4000) as f64 / 10000.0 + 0.05;

        // Direction: generally down-right with some variation.
        let angle_seed = lcg_next(lcg_next(lcg_next(seed)));
        let angle_var = (angle_seed % 1000) as f64 / 1000.0 - 0.5; // -0.5 to 0.5
        let dx = 0.6 + angle_var * 0.3;
        let dy = 0.3 + angle_var.abs() * 0.2;

        let lifetime_seed = lcg_next(angle_seed);
        let lifetime = 0.4 + (lifetime_seed % 400) as f64 / 1000.0; // 0.4 to 0.8 seconds

        self.shooting_stars.push(ShootingStar {
            start_x,
            start_y,
            dx,
            dy,
            age: 0.0,
            lifetime,
            length: 6,
        });
    }
}

/// Generate a layer of stars with the given parameters.
fn generate_stars(
    seed: &mut u64,
    count: usize,
    min_brightness: f64,
    max_brightness: f64,
    min_freq: f64,
    max_freq: f64,
) -> Vec<Star> {
    let mut stars = Vec::with_capacity(count);
    let brightness_range = max_brightness - min_brightness;
    let freq_range = max_freq - min_freq;

    for _ in 0..count {
        *seed = lcg_next(*seed);
        let x = (*seed % 10000) as f64 / 10000.0;
        *seed = lcg_next(*seed);
        let y = (*seed % 10000) as f64 / 10000.0;
        *seed = lcg_next(*seed);
        let brightness = min_brightness + (*seed % 1000) as f64 / 1000.0 * brightness_range;
        *seed = lcg_next(*seed);
        let phase = (*seed % 6283) as f64 / 1000.0; // 0 to ~2π
        *seed = lcg_next(*seed);
        let frequency = min_freq + (*seed % 1000) as f64 / 1000.0 * freq_range;

        stars.push(Star {
            x,
            y,
            brightness,
            phase,
            frequency,
        });
    }

    stars
}

/// Generate the Milky Way as a dense band of dim stars.
fn generate_milky_way(seed: &mut u64, count: usize) -> Vec<Star> {
    let mut stars = Vec::with_capacity(count);

    for _ in 0..count {
        *seed = lcg_next(*seed);

        // Band runs diagonally from lower-left to upper-right.
        // Base position along the band.
        let t = (*seed % 10000) as f64 / 10000.0;
        let base_x = t;
        let base_y = 1.0 - t * 0.6 - 0.2; // Diagonal, upper portion of screen.

        // Gaussian-ish spread perpendicular to the band.
        *seed = lcg_next(*seed);
        let spread1 = (*seed % 1000) as f64 / 1000.0 - 0.5;
        *seed = lcg_next(*seed);
        let spread2 = (*seed % 1000) as f64 / 1000.0 - 0.5;
        let spread = (spread1 + spread2) * 0.15; // More concentrated in center.

        let x = (base_x + spread * 0.7).clamp(0.0, 1.0);
        let y = (base_y + spread).clamp(0.0, 1.0);

        *seed = lcg_next(*seed);
        let brightness = 0.2 + (*seed % 500) as f64 / 1000.0;
        *seed = lcg_next(*seed);
        let phase = (*seed % 6283) as f64 / 1000.0;
        *seed = lcg_next(*seed);
        let frequency = 0.3 + (*seed % 500) as f64 / 1000.0;

        stars.push(Star {
            x,
            y,
            brightness,
            phase,
            frequency,
        });
    }

    stars
}

/// Simple linear congruential generator for reproducible pseudo-random numbers.
fn lcg_next(seed: u64) -> u64 {
    seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}
