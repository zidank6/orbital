use std::f64::consts::PI;

/// The chase camera follows the ISS from behind, keeping it in view
/// on the front face of the rotating sphere.
///
/// Key insight: we don't move the camera. Instead, we rotate Earth
/// so the ISS's position ends up facing the viewer. The camera offsets
/// shift it slightly right of center for a natural "chase" perspective.
///
/// Supports manual override via keyboard controls.
pub struct Camera {
    /// ISS latitude in radians.
    pub latitude: f64,
    /// ISS longitude in radians.
    pub longitude: f64,
    /// How far to offset the ISS from dead-center (radians).
    /// Positive = ISS appears to the right of sphere center.
    pub chase_offset: f64,
    /// Manual pan offset (radians) — added to auto-follow rotation.
    pub manual_pan_x: f64,
    /// Manual tilt offset (radians) — added to auto-follow tilt.
    pub manual_pan_y: f64,
    /// Zoom factor (1.0 = normal, >1 = zoomed in, <1 = zoomed out).
    pub zoom: f64,
    /// Whether auto-follow is enabled.
    pub auto_follow: bool,
    /// Smooth damping for manual controls.
    pub pan_velocity_x: f64,
    pub pan_velocity_y: f64,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            latitude: 0.0,
            longitude: 0.0,
            // 20° offset — ISS appears slightly right of center.
            chase_offset: 20.0_f64.to_radians(),
            manual_pan_x: 0.0,
            manual_pan_y: 0.0,
            zoom: 1.0,
            auto_follow: true,
            pan_velocity_x: 0.0,
            pan_velocity_y: 0.0,
        }
    }

    /// Update camera to track the ISS position.
    pub fn follow_iss(&mut self, iss_lat_deg: f64, iss_lon_deg: f64) {
        if self.auto_follow {
            self.latitude = iss_lat_deg.to_radians();
            self.longitude = iss_lon_deg.to_radians();
        }
    }

    /// Apply smooth damping to manual pan (call every frame).
    pub fn update(&mut self, _dt: f64) {
        // Dampen manual pan when auto-follow is on.
        if self.auto_follow {
            self.manual_pan_x *= 0.95;
            self.manual_pan_y *= 0.95;
            if self.manual_pan_x.abs() < 0.001 {
                self.manual_pan_x = 0.0;
            }
            if self.manual_pan_y.abs() < 0.001 {
                self.manual_pan_y = 0.0;
            }
        }

        // Apply velocity with damping.
        self.manual_pan_x += self.pan_velocity_x;
        self.manual_pan_y += self.pan_velocity_y;

        // Clamp manual tilt.
        self.manual_pan_y = self.manual_pan_y.clamp(-1.0, 1.0);

        // Dampen velocity.
        self.pan_velocity_x *= 0.85;
        self.pan_velocity_y *= 0.85;
    }

    /// Pan the camera manually (arrow keys).
    pub fn pan(&mut self, dx: f64, dy: f64) {
        self.pan_velocity_x += dx * 0.05;
        self.pan_velocity_y += dy * 0.05;
    }

    /// Zoom in/out.
    pub fn zoom_by(&mut self, factor: f64) {
        self.zoom = (self.zoom * factor).clamp(0.5, 2.5);
    }

    /// Toggle auto-follow mode.
    pub fn toggle_auto_follow(&mut self) {
        self.auto_follow = !self.auto_follow;
        if self.auto_follow {
            // Reset manual pan when re-enabling auto-follow.
            self.manual_pan_x = 0.0;
            self.manual_pan_y = 0.0;
        }
    }

    /// Reset camera to default state.
    pub fn reset(&mut self) {
        self.manual_pan_x = 0.0;
        self.manual_pan_y = 0.0;
        self.zoom = 1.0;
        self.auto_follow = true;
        self.pan_velocity_x = 0.0;
        self.pan_velocity_y = 0.0;
    }

    /// The Y-axis rotation to apply so the ISS appears on the front face.
    ///
    /// Math: In our coordinate system, a point at spherical angle theta
    /// has z-component proportional to sin(theta - rotation_y).
    /// For z > 0 (visible), we need 0 < (theta - rotation_y) < PI.
    /// ISS is at theta_iss = (lon + 180)° in radians.
    /// Setting rotation_y = theta_iss - PI/2 + offset puts the ISS at
    /// effective angle PI/2 - offset, which gives:
    ///   z = sin(PI/2 - offset) = cos(offset) > 0  ✓ visible
    ///   x = cos(PI/2 - offset) = sin(offset) > 0  ✓ right of center
    pub fn earth_rotation(&self) -> f64 {
        let theta_iss = self.longitude + PI; // ISS in spherical coords
        theta_iss - PI / 2.0 + self.chase_offset + self.manual_pan_x
    }

    /// X-axis tilt so the viewer sees the ISS's latitude.
    /// Dampened so it doesn't flip the globe too aggressively.
    pub fn view_tilt(&self) -> f64 {
        self.latitude * 0.3 + self.manual_pan_y
    }

    /// Get the effective zoom factor for radius calculation.
    pub fn effective_zoom(&self) -> f64 {
        self.zoom
    }
}
