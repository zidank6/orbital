use chrono::{Datelike, Timelike, Utc};
use std::f64::consts::PI;

use crate::types::Vec3;

/// Calculates an approximate sun direction vector based on the current UTC time.
/// Uses a simplified solar position algorithm — accurate enough for day/night
/// terminator rendering (within ~1° of true position).
pub fn sun_direction(time: &chrono::DateTime<Utc>) -> Vec3 {
    // Day of year as a fractional value.
    let day_of_year = time.ordinal() as f64
        + (time.hour() as f64) / 24.0
        + (time.minute() as f64) / 1440.0;

    // Solar declination: the tilt of Earth relative to the sun.
    // Varies between -23.44° and +23.44° over the year.
    // This approximation uses a sinusoidal model offset to match the solstices.
    let declination = -23.44_f64.to_radians()
        * ((360.0 / 365.0) * (day_of_year + 10.0)).to_radians().cos();

    // Equation of Time (EoT) accounts for the discrepancy between solar time and clock time
    // due to Earth's elliptical orbit and axial tilt.
    // Result is in minutes.
    let b = (360.0 / 365.0) * (day_of_year - 81.0);
    let b_rad = b.to_radians();
    let eot = 9.87 * (2.0 * b_rad).sin() - 7.53 * b_rad.cos() - 1.5 * b_rad.sin();

    // Hour angle: where the sun is longitudinally based on time of day.
    // The sun is directly overhead at solar noon (12:00 UTC at 0° longitude).
    let hours_utc =
        time.hour() as f64 + time.minute() as f64 / 60.0 + time.second() as f64 / 3600.0;
    
    // Adjust UTC time by EoT (add EoT minutes converted to hours)
    let solar_time = hours_utc + eot / 60.0;

    let hour_angle = (solar_time - 12.0) * (PI / 12.0); // 15° per hour

    // Convert solar position to a 3D direction vector in Earth-centered coords.
    // Adjusted: X and Z flipped 180 degrees to fix "Midnight at Noon" bug.
    // At UTC 12 (HA=0): x=-1, z=0. Matches Lon 0 Normal (-1, 0).
    Vec3::new(
        -declination.cos() * hour_angle.cos(),
        declination.sin(),
        declination.cos() * hour_angle.sin(),
    )
    .normalize()
}

/// Calculate how much sunlight a point on Earth's surface receives.
/// Returns a value from 0.0 (full night) to 1.0 (full day).
/// The transition zone at the terminator uses a smooth gradient.
pub fn sunlight_intensity(surface_normal: &Vec3, sun_dir: &Vec3) -> f64 {
    let dot = surface_normal.dot(sun_dir);
    // Smoothstep the terminator — creates a gradual day/night transition
    // instead of a harsh line. The 0.15 range controls the width of twilight.
    smoothstep(-0.15, 0.15, dot)
}

/// Attempt at a smooth interpolation for nicer transitions --
/// standard hermite smoothstep function.
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
