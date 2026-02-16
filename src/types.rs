use std::ops::{Add, Mul, Sub};

/// A 3D vector used for positions, directions, and math throughout the app.
#[derive(Debug, Clone, Copy)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalize(&self) -> Self {
        let len = self.length();
        if len < 1e-10 {
            return Self::zero();
        }
        Self::new(self.x / len, self.y / len, self.z / len)
    }

    pub fn dot(&self, other: &Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(&self, other: &Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn scale(&self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    /// Rotate this vector around the Y axis by the given angle (radians).
    pub fn rotate_y(&self, angle: f64) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Self::new(
            self.x * cos_a + self.z * sin_a,
            self.y,
            -self.x * sin_a + self.z * cos_a,
        )
    }

    /// Rotate this vector around the X axis by the given angle (radians).
    pub fn rotate_x(&self, angle: f64) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Self::new(
            self.x,
            self.y * cos_a - self.z * sin_a,
            self.y * sin_a + self.z * cos_a,
        )
    }

    /// Rotate this vector around the Z axis by the given angle (radians).
    pub fn rotate_z(&self, angle: f64) -> Self {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Self::new(
            self.x * cos_a - self.y * sin_a,
            self.x * sin_a + self.y * cos_a,
            self.z,
        )
    }

    /// Convert a lat/lon (in radians) to a point on a unit sphere.
    pub fn from_lat_lon(lat: f64, lon: f64) -> Self {
        Self::new(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin())
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        self.scale(s)
    }
}

/// Terminal color codes mapped to crossterm colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermColor {
    Reset,
    DarkBlue,
    Blue,
    Green,
    DarkGreen,
    Brown,
    White,
    Cyan,
    DarkGray,
    Gray,
    Yellow,
    Red,
    // Biome colors for recognizable Earth geography:
    Sand,         // Sahara, Arabian desert — warm yellow-tan
    Jungle,       // Tropical rainforest — vivid emerald green
    DeepOcean,    // Deep open ocean — dark navy blue
    ShallowOcean, // Coastal/shallow water — lighter teal blue
    CityLight,    // Night city glow — warm amber/orange
    CityGlow,     // Night city halo — dimmer warm orange
    Tundra,       // Arctic/subarctic — blueish gray
    IceBright,    // Polar ice — bright white-blue
    // Atmospheric glow colors:
    AtmoBright,   // Bright atmospheric rim — vivid cyan
    AtmoMid,      // Mid atmospheric glow — softer blue
    AtmoDim,      // Dim atmospheric edge — subtle blue
    // Night sky colors:
    NightDeep,    // Deep night — almost black
    NightLand,    // Night land — dim dark green, continents visible
    NightOcean,   // Night ocean — very dark navy
    NightIce,     // Night ice — dim blue-white
    NightDesert,  // Night desert — dim warm gray
    StarBright,   // Bright star — warm white
    StarDim,      // Dim star — cool gray
    MilkyWay,     // Milky Way band — subtle purple-white
    ShootingStar, // Shooting star — bright white-yellow
    // Trail colors:
    TrailBright,  // Fresh trail — bright orange
    TrailMid,     // Mid trail — warm yellow
    TrailDim,     // Fading trail — dim amber
    // Aurora colors:
    AuroraBright, // Bright aurora — vivid green
    AuroraMid,    // Mid aurora — teal
    AuroraDim,    // Dim aurora — subtle purple
}

impl TermColor {
    pub fn to_crossterm_color(self) -> crossterm::style::Color {
        use crossterm::style::Color;
        match self {
            TermColor::Reset => Color::Reset,
            TermColor::DarkBlue => Color::Rgb { r: 15, g: 30, b: 100 },
            TermColor::Blue => Color::Rgb { r: 40, g: 90, b: 200 },
            TermColor::Green => Color::Rgb { r: 50, g: 170, b: 50 },
            TermColor::DarkGreen => Color::Rgb { r: 25, g: 80, b: 25 },
            TermColor::Brown => Color::Rgb { r: 150, g: 100, b: 45 },
            TermColor::White => Color::Rgb { r: 230, g: 235, b: 240 },
            TermColor::Cyan => Color::Rgb { r: 80, g: 200, b: 220 },
            TermColor::DarkGray => Color::Rgb { r: 40, g: 42, b: 48 },
            TermColor::Gray => Color::Rgb { r: 110, g: 115, b: 125 },
            TermColor::Yellow => Color::Rgb { r: 220, g: 200, b: 60 },
            TermColor::Red => Color::Rgb { r: 200, g: 50, b: 50 },
            // Biome colors — tuned for maximum contrast on dark terminals:
            TermColor::Sand => Color::Rgb { r: 230, g: 195, b: 90 },       // Bright warm sand
            TermColor::Jungle => Color::Rgb { r: 20, g: 210, b: 50 },      // Vivid emerald
            TermColor::DeepOcean => Color::Rgb { r: 15, g: 35, b: 110 },   // Deep navy
            TermColor::ShallowOcean => Color::Rgb { r: 60, g: 150, b: 210 }, // Bright teal
            TermColor::CityLight => Color::Rgb { r: 255, g: 200, b: 60 },  // Bright amber
            TermColor::CityGlow => Color::Rgb { r: 180, g: 120, b: 30 },   // Dim warm glow
            TermColor::Tundra => Color::Rgb { r: 120, g: 140, b: 160 },    // Blue-gray
            TermColor::IceBright => Color::Rgb { r: 210, g: 230, b: 255 }, // Ice white-blue
            // Atmospheric glow — gradient from bright cyan to subtle blue:
            TermColor::AtmoBright => Color::Rgb { r: 100, g: 200, b: 255 },  // Vivid cyan
            TermColor::AtmoMid => Color::Rgb { r: 60, g: 140, b: 220 },      // Softer blue
            TermColor::AtmoDim => Color::Rgb { r: 30, g: 80, b: 160 },       // Subtle blue
            // Night sky:
            TermColor::NightDeep => Color::Rgb { r: 8, g: 10, b: 18 },       // Almost black
            TermColor::NightLand => Color::Rgb { r: 30, g: 60, b: 40 },      // Visible dark green
            TermColor::NightOcean => Color::Rgb { r: 10, g: 20, b: 40 },     // Deep blue "glassy"
            TermColor::NightIce => Color::Rgb { r: 50, g: 60, b: 80 },       // Blue-white ice
            TermColor::NightDesert => Color::Rgb { r: 40, g: 35, b: 30 },    // Visible warm gray
            TermColor::StarBright => Color::Rgb { r: 255, g: 252, b: 240 }, // Warm white
            TermColor::StarDim => Color::Rgb { r: 80, g: 90, b: 110 },       // Cool gray
            TermColor::MilkyWay => Color::Rgb { r: 140, g: 130, b: 160 },    // Purple-white
            TermColor::ShootingStar => Color::Rgb { r: 255, g: 255, b: 200 },// Bright yellow-white
            // Trail gradient:
            TermColor::TrailBright => Color::Rgb { r: 255, g: 180, b: 50 }, // Bright orange
            TermColor::TrailMid => Color::Rgb { r: 220, g: 160, b: 40 },    // Warm yellow
            TermColor::TrailDim => Color::Rgb { r: 150, g: 100, b: 30 },    // Dim amber
            // Aurora:
            TermColor::AuroraBright => Color::Rgb { r: 50, g: 255, b: 100 }, // Vivid green
            TermColor::AuroraMid => Color::Rgb { r: 40, g: 200, b: 180 },    // Teal
            TermColor::AuroraDim => Color::Rgb { r: 100, g: 80, b: 180 },    // Subtle purple
        }
    }
}

/// A single cell in the terminal render buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: TermColor,
    pub bg: TermColor,
}

impl Cell {
    pub fn empty() -> Self {
        Self {
            ch: ' ',
            fg: TermColor::Reset,
            bg: TermColor::Reset,
        }
    }

    pub fn new(ch: char, fg: TermColor) -> Self {
        Self {
            ch,
            fg,
            bg: TermColor::Reset,
        }
    }
}

/// Units for display in the HUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    Metric,
    Imperial,
}

impl Units {
    pub fn convert_km(&self, km: f64) -> f64 {
        match self {
            Units::Metric => km,
            Units::Imperial => km * 0.621371,
        }
    }

    pub fn distance_label(&self) -> &'static str {
        match self {
            Units::Metric => "km",
            Units::Imperial => "mi",
        }
    }

    pub fn speed_label(&self) -> &'static str {
        match self {
            Units::Metric => "km/h",
            Units::Imperial => "mph",
        }
    }
}
