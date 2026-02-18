use anyhow::{bail, Context, Result};
use chrono::Utc;

use crate::types::Vec3;

/// How to find the satellite to track.
#[derive(Debug, Clone)]
pub enum SatelliteQuery {
    /// Default: track the ISS (NORAD 25544).
    Default,
    /// Search by satellite name (partial, case-insensitive).
    ByName(String),
    /// Search by NORAD Catalog Number.
    ByNoradId(u64),
}

/// Handles satellite position tracking via SGP4 orbital propagation.
/// On startup, fetches TLE data from CelesTrak for the requested satellite.
/// Falls back to a hardcoded ISS TLE if the query is `Default` and fetch fails.
pub struct SatelliteTracker {
    /// SGP4 propagation constants derived from the TLE.
    constants: sgp4::Constants,
    /// The parsed TLE elements (needed for epoch reference).
    elements: sgp4::Elements,
    /// Satellite name (from TLE data).
    pub name: String,
    /// NORAD Catalog Number.
    pub norad_id: u64,
    /// Current position in geodetic coords.
    pub latitude: f64,
    pub longitude: f64,
    pub altitude_km: f64,
    /// Current velocity magnitude (km/s).
    pub speed_km_s: f64,
}

impl SatelliteTracker {
    /// Create a new satellite tracker for the given query.
    /// Tries to fetch TLE data from CelesTrak, falls back to hardcoded ISS
    /// TLE if the query is `Default`.
    pub fn new(query: &SatelliteQuery) -> Result<Self> {
        let elements = match fetch_tle(query) {
            Ok(elts) => {
                eprintln!(
                    "Fetched TLE for {} (NORAD {})",
                    elts.object_name.as_deref().unwrap_or("UNKNOWN"),
                    elts.norad_id
                );
                elts
            }
            Err(e) => match query {
                SatelliteQuery::Default => {
                    eprintln!("Could not fetch TLE ({}), using ISS fallback", e);
                    fallback_tle()?
                }
                SatelliteQuery::ByName(name) => {
                    bail!("No satellite found matching '{}': {}", name, e);
                }
                SatelliteQuery::ByNoradId(id) => {
                    bail!("No satellite found with NORAD ID {}: {}", id, e);
                }
            },
        };

        let name = elements
            .object_name
            .clone()
            .unwrap_or_else(|| "UNKNOWN".to_string());
        let norad_id = elements.norad_id;

        let constants = sgp4::Constants::from_elements(&elements)
            .context("Failed to initialize SGP4 constants from TLE")?;

        let mut tracker = Self {
            constants,
            elements,
            name,
            norad_id,
            latitude: 0.0,
            longitude: 0.0,
            altitude_km: 408.0,
            speed_km_s: 7.66,
        };

        // Calculate initial position.
        tracker.update()?;
        Ok(tracker)
    }

    /// Update position by propagating TLE to the current time.
    pub fn update(&mut self) -> Result<()> {
        self.update_at(&Utc::now())
    }

    /// Propagate position to an arbitrary time (for time acceleration).
    pub fn update_at(&mut self, time: &chrono::DateTime<Utc>) -> Result<()> {
        let naive = time.naive_utc();
        let minutes_since_epoch = self
            .elements
            .datetime_to_minutes_since_epoch(&naive)
            .context("Failed to convert time to minutes since epoch")?;

        let prediction = self
            .constants
            .propagate(minutes_since_epoch)
            .context("SGP4 propagation failed")?;

        let pos = prediction.position;
        let vel = prediction.velocity;

        // Convert TEME to ECEF using GMST at the simulated time.
        let gmst = greenwich_mean_sidereal_time(time);
        let ecef_x = pos[0] * gmst.cos() + pos[1] * gmst.sin();
        let ecef_y = -pos[0] * gmst.sin() + pos[1] * gmst.cos();
        let ecef_z = pos[2];

        // ECEF to geodetic.
        let r_xy = (ecef_x * ecef_x + ecef_y * ecef_y).sqrt();
        self.latitude = ecef_z.atan2(r_xy).to_degrees();
        self.longitude = ecef_y.atan2(ecef_x).to_degrees();

        let r_total = (pos[0] * pos[0] + pos[1] * pos[1] + pos[2] * pos[2]).sqrt();
        self.altitude_km = r_total - 6371.0;

        self.speed_km_s = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt();

        Ok(())
    }

    /// Get position as a 3D vector on a unit sphere.
    pub fn position_on_sphere(&self) -> Vec3 {
        let lat_rad = self.latitude.to_radians();
        let lon_rad = self.longitude.to_radians();
        Vec3::from_lat_lon(lat_rad, lon_rad)
    }

    /// Get speed in km/h for display.
    pub fn speed_kmh(&self) -> f64 {
        self.speed_km_s * 3600.0
    }

    /// Get the orbital longitude for camera tracking.
    pub fn orbital_longitude_rad(&self) -> f64 {
        self.longitude.to_radians()
    }

    /// Returns the appropriate ASCII sprite for this satellite.
    /// ISS gets the detailed solar-panel art; everything else gets a compact icon.
    pub fn sprite(&self) -> &'static [&'static str] {
        if self.norad_id == 25544 {
            ISS_ART
        } else {
            GENERIC_SAT_ART
        }
    }

    /// Short name suitable for the HUD header (uppercase, truncated).
    pub fn display_name(&self) -> String {
        let original_name = self.name.trim().to_uppercase();

        // Generalized cleanup.
        let mut clean_name = original_name.clone();

        // Strip parenthesized content (e.g. "(Weather)", "(France)").
        if let Some(paren_pos) = clean_name.find('(') {
            clean_name = clean_name[..paren_pos].trim().to_string();
        }

        // Strip brackets if present.
        if let Some(bracket_pos) = clean_name.find('[') {
            clean_name = clean_name[..bracket_pos].trim().to_string();
        }

        // Replace hyphens with spaces (e.g. "STARLINK-1234" -> "STARLINK 1234").
        clean_name = clean_name.replace('-', " ");

        // Remove common debris/rocket body markers if desired.
        // For now, we keep them but ensure they are formatted nicely.

        // Final trim just in case.
        clean_name = clean_name.trim().to_string();

        clean_name
    }
}

/// Fetch TLE data from CelesTrak for the given query.
fn fetch_tle(query: &SatelliteQuery) -> Result<sgp4::Elements> {
    let url = match query {
        SatelliteQuery::Default | SatelliteQuery::ByNoradId(25544) => {
            "https://celestrak.org/NORAD/elements/gp.php?CATNR=25544&FORMAT=JSON".to_string()
        }
        SatelliteQuery::ByNoradId(id) => {
            format!(
                "https://celestrak.org/NORAD/elements/gp.php?CATNR={}&FORMAT=JSON",
                id
            )
        }
        SatelliteQuery::ByName(name) => {
            let clean = name.trim();
            if clean.eq_ignore_ascii_case("international space station") || clean.eq_ignore_ascii_case("iss") {
                 "https://celestrak.org/NORAD/elements/gp.php?CATNR=25544&FORMAT=JSON".to_string()
            } else {
                format!(
                    "https://celestrak.org/NORAD/elements/gp.php?NAME={}&FORMAT=JSON",
                    urlencoding(clean)
                )
            }
        }
    };

    let response = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()?
        .get(&url)
        .send()
        .context("HTTP request to CelesTrak failed")?;

    let status = response.status();
    if !status.is_success() {
        bail!("CelesTrak returned HTTP {}", status);
    }

    let body = response.text().context("Failed to read response body")?;

    // CelesTrak returns "No GP data found" as plain text when no results.
    if body.contains("No GP data found") || body.trim().is_empty() {
        // Try to fetch metadata from SatCat to start distinct error handling for decayed satellites
        if let Ok(record) = fetch_satcat_metadata(query) {
            if let Some(decay_date) = record.decay_date {
                bail!(
                    "Satellite {} ({}) decayed on {}",
                    record.object_name.unwrap_or("Unknown".to_string()),
                    record.norad_cat_id,
                    decay_date
                );
            }
        }
        bail!("No active satellite data found for query");
    }

    let elements_vec: Vec<sgp4::Elements> =
        serde_json::from_str(&body).context("Failed to parse TLE JSON from CelesTrak")?;

    elements_vec
        .into_iter()
        .next()
        .context("No TLE elements found in CelesTrak response")
}

#[derive(serde::Deserialize, Debug)]
struct SatCatRecord {
    #[serde(rename = "OBJECT_NAME")]
    object_name: Option<String>,
    #[serde(rename = "NORAD_CAT_ID")]
    norad_cat_id: u64,
    #[serde(rename = "DECAY_DATE")]
    decay_date: Option<String>,
}

fn fetch_satcat_metadata(query: &SatelliteQuery) -> Result<SatCatRecord> {
    let url = match query {
        SatelliteQuery::ByNoradId(id) => {
            format!(
                "https://celestrak.org/satcat/records.php?CATNR={}&FORMAT=JSON",
                id
            )
        }
        SatelliteQuery::ByName(name) => {
             format!(
                "https://celestrak.org/satcat/records.php?NAME={}&FORMAT=JSON",
                urlencoding(name)
            )
        }
        _ => bail!("Cannot query metadata for default"),
    };

    let response = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()?
        .get(&url)
        .send()?;

    if !response.status().is_success() {
        bail!("SatCat query failed");
    }

    let body = response.text()?;
    let records: Vec<SatCatRecord> = serde_json::from_str(&body)?;
    
    records.into_iter().next().context("No SatCat record found")
}

/// Simple URL-encoding for satellite name queries.
/// Replaces spaces with %20 and encodes special characters.
fn urlencoding(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "%20".to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}

/// Hardcoded fallback TLE for the ISS only.
fn fallback_tle() -> Result<sgp4::Elements> {
    let line1 = "1 25544U 98067A   24045.50000000  .00016717  00000-0  10270-3 0  9993";
    let line2 = "2 25544  51.6400 200.0000 0007000  90.0000 270.0000 15.50000000100008";

    let elements = sgp4::Elements::from_tle(
        Some("ISS (ZARYA)".to_string()),
        line1.as_bytes(),
        line2.as_bytes(),
    )
    .context("Failed to parse fallback TLE")?;

    Ok(elements)
}

/// Calculate Greenwich Mean Sidereal Time (GMST) for TEME-to-ECEF conversion.
fn greenwich_mean_sidereal_time(time: &chrono::DateTime<Utc>) -> f64 {
    use chrono::{Datelike, Timelike};

    let year = time.year() as f64;
    let month = time.month() as f64;
    let day = time.day() as f64;
    let hour = time.hour() as f64
        + time.minute() as f64 / 60.0
        + time.second() as f64 / 3600.0;

    let jd = 367.0 * year
        - ((7.0 * (year + ((month + 9.0) / 12.0).floor())) / 4.0).floor()
        + (275.0 * month / 9.0).floor()
        + day
        + 1721013.5
        + hour / 24.0;

    let t = (jd - 2451545.0) / 36525.0;

    let gmst_deg = 280.46061837
        + 360.98564736629 * (jd - 2451545.0)
        + 0.000387933 * t * t
        - t * t * t / 38710000.0;

    (gmst_deg % 360.0).to_radians()
}

/// ASCII ISS sprite — detailed solar panels and body.
pub const ISS_ART: &[&str] = &[
    "    |------|    ",
    "####|  ()  |####",
    "    |------|    ",
];

/// Generic satellite sprite — compact icon for non-ISS satellites.
pub const GENERIC_SAT_ART: &[&str] = &[
    "  [-o-]  ",
];
