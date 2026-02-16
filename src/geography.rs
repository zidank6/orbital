/// Embedded simplified coastline data for Earth rendering.
/// Each continent is represented as a set of polygon segments defined by
/// (latitude, longitude) pairs in degrees. This is intentionally simplified
/// to keep the binary small while still producing recognizable continents.
///
/// Data is derived from Natural Earth simplified coastline datasets,
/// reduced to key vertices that capture the shape of each landmass.

/// Check if a given (lat, lon) in degrees falls on land.
/// Uses a point-in-polygon ray casting algorithm against all continent polygons.
pub fn is_land(lat: f64, lon: f64) -> bool {
    for polygon in COASTLINE_DATA.iter() {
        if point_in_polygon(lat, lon, polygon) {
            return true;
        }
    }
    false
}

/// Returns a rough elevation value for land areas (0.0 to 1.0).
/// Uses latitude-based heuristics to approximate mountain ranges.
pub fn elevation(lat: f64, lon: f64) -> f64 {
    if !is_land(lat, lon) {
        return 0.0;
    }

    // Rough elevation heuristics based on known mountain ranges:
    // Himalayas (~27-35°N, 75-100°E)
    if lat > 27.0 && lat < 35.0 && lon > 75.0 && lon < 100.0 {
        return 0.9;
    }
    // Andes (~-55 to 10°N, -80 to -65°W)
    if lat > -55.0 && lat < 10.0 && lon > -80.0 && lon < -65.0 {
        return 0.7;
    }
    // Rockies (~30-60°N, -120 to -105°W)
    if lat > 30.0 && lat < 60.0 && lon > -120.0 && lon < -105.0 {
        return 0.6;
    }
    // Alps (~44-48°N, 5-16°E)
    if lat > 44.0 && lat < 48.0 && lon > 5.0 && lon < 16.0 {
        return 0.5;
    }

    // Default land elevation — slight variation based on latitude
    0.2 + (lat.abs() / 90.0) * 0.1
}

/// Check if a point on Earth's surface is near the poles (ice caps).
pub fn is_ice(lat: f64) -> bool {
    lat.abs() > 70.0
}

/// Classify the biome at a given land location.
/// Returns a biome type that maps to colors.
pub fn biome(lat: f64, lon: f64) -> Biome {
    if lat.abs() > 65.0 {
        return Biome::Tundra;
    }

    // Check known desert regions.
    if is_desert(lat, lon) {
        return Biome::Desert;
    }

    // Tropical zone: within 23.5° of equator.
    if lat.abs() < 23.5 {
        return Biome::Tropical;
    }

    // Temperate zone:
    if lat.abs() < 55.0 {
        return Biome::Temperate;
    }

    Biome::Boreal
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Biome {
    Tropical,   // Rainforest — vivid green
    Desert,     // Sandy yellow/brown
    Temperate,  // Medium green
    Boreal,     // Dark green / gray-green
    Tundra,     // Blue-gray
}

/// Check if a lat/lon falls in a known desert region.
fn is_desert(lat: f64, lon: f64) -> bool {
    // Sahara Desert (North Africa)
    if lat > 15.0 && lat < 35.0 && lon > -17.0 && lon < 35.0 { return true; }
    // Arabian Desert
    if lat > 15.0 && lat < 32.0 && lon > 35.0 && lon < 60.0 { return true; }
    // Australian Outback
    if lat > -35.0 && lat < -18.0 && lon > 120.0 && lon < 150.0 { return true; }
    // Gobi Desert
    if lat > 37.0 && lat < 50.0 && lon > 90.0 && lon < 115.0 { return true; }
    // Great Basin / Mojave (Western US)
    if lat > 32.0 && lat < 42.0 && lon > -120.0 && lon < -105.0 { return true; }
    // Atacama (Chile/Peru coast)
    if lat > -30.0 && lat < -18.0 && lon > -72.0 && lon < -68.0 { return true; }
    // Kalahari / Namib
    if lat > -28.0 && lat < -18.0 && lon > 14.0 && lon < 26.0 { return true; }
    // Thar (India/Pakistan)
    if lat > 24.0 && lat < 30.0 && lon > 68.0 && lon < 76.0 { return true; }
    false
}

/// Check if a point in the ocean is near a coastline.
/// Optimized: only 2 neighbor checks (diagonal) instead of 4.
/// Uses 5° offset for wider, more visible coastal bands.
pub fn is_coastal(lat: f64, lon: f64) -> bool {
    // Don't check if already on land.
    if is_land(lat, lon) {
        return false;
    }
    // Check two diagonal neighbors — catches most coastlines.
    is_land(lat + 5.0, lon + 5.0) || is_land(lat - 5.0, lon - 5.0)
}

/// City light data with brightness levels.
/// (lat, lon, brightness) — brightness 1.0 = megacity, 0.5 = major city, 0.3 = smaller city
pub struct CityLight {
    pub lat: f64,
    pub lon: f64,
    pub brightness: f64,
}

/// Get all city lights including megacity clusters and regional lighting.
pub fn get_city_lights() -> Vec<CityLight> {
    let mut cities = Vec::new();

    // ═══════════════════════════════════════════════════════════════════
    // MEGACITY CLUSTERS — bright central core with surrounding glow
    // ═══════════════════════════════════════════════════════════════════

    // Tokyo-Yokohama metropolitan area (38 million)
    add_megacity_cluster(&mut cities, 35.7, 139.7, 1.0, 8);

    // Shanghai metro (28 million)
    add_megacity_cluster(&mut cities, 31.2, 121.5, 1.0, 7);

    // Beijing metro (21 million)
    add_megacity_cluster(&mut cities, 39.9, 116.4, 0.95, 6);

    // Delhi NCR (32 million)
    add_megacity_cluster(&mut cities, 28.6, 77.2, 1.0, 7);

    // Mumbai metro (25 million)
    add_megacity_cluster(&mut cities, 19.1, 72.9, 0.95, 6);

    // New York metro (20 million)
    add_megacity_cluster(&mut cities, 40.7, -74.0, 1.0, 6);

    // São Paulo metro (22 million)
    add_megacity_cluster(&mut cities, -23.5, -46.6, 0.95, 6);

    // Mexico City (21 million)
    add_megacity_cluster(&mut cities, 19.4, -99.1, 0.9, 5);

    // Cairo (21 million)
    add_megacity_cluster(&mut cities, 30.0, 31.2, 0.85, 5);

    // Seoul metro (26 million)
    add_megacity_cluster(&mut cities, 37.6, 127.0, 0.95, 6);

    // Lagos (16 million)
    add_megacity_cluster(&mut cities, 6.5, 3.4, 0.85, 5);

    // Dhaka (22 million)
    add_megacity_cluster(&mut cities, 23.8, 90.4, 0.9, 5);

    // Kolkata (15 million)
    add_megacity_cluster(&mut cities, 22.6, 88.4, 0.85, 5);

    // Istanbul (16 million)
    add_megacity_cluster(&mut cities, 41.0, 29.0, 0.85, 5);

    // Moscow (13 million)
    add_megacity_cluster(&mut cities, 55.8, 37.6, 0.85, 5);

    // Los Angeles (13 million)
    add_megacity_cluster(&mut cities, 34.1, -118.2, 0.9, 6);

    // Jakarta (11 million)
    add_megacity_cluster(&mut cities, -6.2, 106.8, 0.85, 5);

    // London (9 million)
    add_megacity_cluster(&mut cities, 51.5, -0.1, 0.9, 5);

    // Karachi (16 million)
    add_megacity_cluster(&mut cities, 24.9, 67.0, 0.85, 5);

    // Buenos Aires (15 million)
    add_megacity_cluster(&mut cities, -34.6, -58.4, 0.85, 5);

    // ═══════════════════════════════════════════════════════════════════
    // REGIONAL CORRIDORS — connected urban areas
    // ═══════════════════════════════════════════════════════════════════

    // US East Coast corridor (Boston → NYC → Philly → DC)
    add_corridor(&mut cities, &[
        (42.4, -71.1, 0.7),   // Boston
        (41.8, -72.7, 0.4),   // Hartford
        (41.3, -73.0, 0.5),   // Stamford
        (40.7, -74.0, 1.0),   // NYC
        (40.2, -74.8, 0.4),   // Trenton
        (39.9, -75.2, 0.7),   // Philadelphia
        (39.3, -76.6, 0.6),   // Baltimore
        (38.9, -77.0, 0.7),   // Washington DC
        (37.5, -77.4, 0.4),   // Richmond
    ]);

    // US West Coast
    add_corridor(&mut cities, &[
        (47.6, -122.3, 0.5),  // Seattle
        (45.5, -122.7, 0.5),  // Portland
        (37.8, -122.4, 0.6),  // San Francisco
        (37.3, -121.9, 0.6),  // San Jose
        (34.1, -118.2, 0.9),  // Los Angeles
        (32.7, -117.2, 0.5),  // San Diego
    ]);

    // US South/Central
    add_corridor(&mut cities, &[
        (29.8, -95.4, 0.6),   // Houston
        (32.8, -96.8, 0.6),   // Dallas
        (30.3, -97.7, 0.5),   // Austin
        (29.4, -98.5, 0.5),   // San Antonio
    ]);

    // European Blue Banana (London → Paris → Rhine → Milan)
    add_corridor(&mut cities, &[
        (51.5, -0.1, 0.9),    // London
        (50.9, 1.9, 0.4),     // Calais
        (50.4, 4.4, 0.5),     // Brussels
        (51.2, 4.4, 0.5),     // Antwerp
        (51.9, 4.5, 0.6),     // Rotterdam
        (52.4, 4.9, 0.6),     // Amsterdam
        (50.9, 6.9, 0.5),     // Cologne
        (50.1, 8.7, 0.6),     // Frankfurt
        (48.1, 11.6, 0.5),    // Munich
        (47.4, 8.5, 0.5),     // Zurich
        (45.5, 9.2, 0.6),     // Milan
        (48.9, 2.3, 0.9),     // Paris
    ]);

    // Pearl River Delta (Guangzhou-Shenzhen-Hong Kong)
    add_corridor(&mut cities, &[
        (23.1, 113.3, 0.9),   // Guangzhou
        (22.8, 113.1, 0.5),   // Foshan
        (22.5, 114.1, 0.9),   // Shenzhen
        (22.3, 114.2, 0.9),   // Hong Kong
        (22.2, 113.5, 0.6),   // Macau/Zhuhai
        (23.0, 113.8, 0.5),   // Dongguan
    ]);

    // Yangtze River Delta (Shanghai-Nanjing-Hangzhou)
    add_corridor(&mut cities, &[
        (31.2, 121.5, 1.0),   // Shanghai
        (31.3, 120.6, 0.6),   // Suzhou
        (31.6, 120.3, 0.5),   // Wuxi
        (32.1, 118.8, 0.7),   // Nanjing
        (30.3, 120.2, 0.7),   // Hangzhou
        (30.0, 121.5, 0.5),   // Ningbo
    ]);

    // Japanese Pacific Belt (Tokyo-Nagoya-Osaka)
    add_corridor(&mut cities, &[
        (35.7, 139.7, 1.0),   // Tokyo
        (35.5, 139.5, 0.6),   // Yokohama
        (35.1, 137.0, 0.6),   // Nagoya
        (35.0, 135.8, 0.8),   // Osaka/Kyoto
        (34.7, 135.5, 0.7),   // Kobe
        (33.6, 130.4, 0.5),   // Fukuoka
    ]);

    // India Golden Quadrilateral
    add_corridor(&mut cities, &[
        (28.6, 77.2, 1.0),    // Delhi
        (26.9, 75.8, 0.5),    // Jaipur
        (23.0, 72.6, 0.6),    // Ahmedabad
        (19.1, 72.9, 0.95),   // Mumbai
        (18.5, 73.9, 0.6),    // Pune
        (15.4, 74.0, 0.3),    // Goa
        (12.9, 77.6, 0.7),    // Bangalore
        (13.1, 80.3, 0.7),    // Chennai
        (17.4, 78.5, 0.7),    // Hyderabad
        (22.6, 88.4, 0.85),   // Kolkata
        (26.5, 80.3, 0.4),    // Kanpur
        (25.3, 83.0, 0.4),    // Varanasi
    ]);

    // Nile Valley corridor
    add_corridor(&mut cities, &[
        (30.0, 31.2, 0.85),   // Cairo
        (31.2, 29.9, 0.6),    // Alexandria
        (27.2, 31.2, 0.3),    // Asyut
        (25.7, 32.6, 0.4),    // Luxor
        (24.1, 32.9, 0.3),    // Aswan
        (15.6, 32.5, 0.5),    // Khartoum
    ]);

    // West African coast
    add_corridor(&mut cities, &[
        (5.6, -0.2, 0.5),     // Accra
        (6.5, 3.4, 0.8),      // Lagos
        (6.3, 5.6, 0.4),      // Benin City
        (9.1, 7.5, 0.5),      // Abuja
        (12.0, 8.5, 0.5),     // Kano
    ]);

    // South Korea
    add_corridor(&mut cities, &[
        (37.6, 127.0, 0.95),  // Seoul
        (37.5, 126.6, 0.5),   // Incheon
        (35.2, 129.1, 0.6),   // Busan
        (35.9, 128.6, 0.5),   // Daegu
    ]);

    // ═══════════════════════════════════════════════════════════════════
    // MAJOR CITIES (single points)
    // ═══════════════════════════════════════════════════════════════════

    // North America
    cities.push(CityLight { lat: 41.9, lon: -87.6, brightness: 0.7 });  // Chicago
    cities.push(CityLight { lat: 33.5, lon: -112.0, brightness: 0.5 }); // Phoenix
    cities.push(CityLight { lat: 25.8, lon: -80.2, brightness: 0.6 });  // Miami
    cities.push(CityLight { lat: 33.8, lon: -84.4, brightness: 0.6 });  // Atlanta
    cities.push(CityLight { lat: 43.7, lon: -79.4, brightness: 0.6 });  // Toronto
    cities.push(CityLight { lat: 45.5, lon: -73.6, brightness: 0.5 });  // Montreal
    cities.push(CityLight { lat: 49.3, lon: -123.1, brightness: 0.4 }); // Vancouver
    cities.push(CityLight { lat: 39.1, lon: -94.6, brightness: 0.4 });  // Kansas City
    cities.push(CityLight { lat: 44.9, lon: -93.3, brightness: 0.4 });  // Minneapolis
    cities.push(CityLight { lat: 42.3, lon: -83.0, brightness: 0.5 });  // Detroit
    cities.push(CityLight { lat: 35.2, lon: -80.8, brightness: 0.4 });  // Charlotte
    cities.push(CityLight { lat: 36.2, lon: -115.1, brightness: 0.5 }); // Las Vegas
    cities.push(CityLight { lat: 39.7, lon: -105.0, brightness: 0.5 }); // Denver
    cities.push(CityLight { lat: 28.5, lon: -81.4, brightness: 0.5 });  // Orlando
    cities.push(CityLight { lat: 27.0, lon: -82.5, brightness: 0.4 });  // Tampa
    cities.push(CityLight { lat: 30.3, lon: -81.7, brightness: 0.4 });  // Jacksonville
    cities.push(CityLight { lat: 51.0, lon: -114.1, brightness: 0.4 }); // Calgary
    cities.push(CityLight { lat: 53.5, lon: -113.5, brightness: 0.4 }); // Edmonton
    cities.push(CityLight { lat: 45.4, lon: -75.7, brightness: 0.4 });  // Ottawa
    cities.push(CityLight { lat: 23.1, lon: -82.4, brightness: 0.5 });  // Havana

    // Central America & Caribbean
    cities.push(CityLight { lat: 14.6, lon: -90.5, brightness: 0.4 });  // Guatemala City
    cities.push(CityLight { lat: 9.9, lon: -84.1, brightness: 0.3 });   // San Jose CR
    cities.push(CityLight { lat: 9.0, lon: -79.5, brightness: 0.4 });   // Panama City
    cities.push(CityLight { lat: 18.5, lon: -69.9, brightness: 0.4 });  // Santo Domingo
    cities.push(CityLight { lat: 18.5, lon: -72.3, brightness: 0.3 });  // Port-au-Prince

    // Europe expanded
    cities.push(CityLight { lat: 52.5, lon: 13.4, brightness: 0.7 });   // Berlin
    cities.push(CityLight { lat: 41.9, lon: 12.5, brightness: 0.6 });   // Rome
    cities.push(CityLight { lat: 40.4, lon: -3.7, brightness: 0.7 });   // Madrid
    cities.push(CityLight { lat: 41.4, lon: 2.2, brightness: 0.6 });    // Barcelona
    cities.push(CityLight { lat: 59.3, lon: 18.1, brightness: 0.5 });   // Stockholm
    cities.push(CityLight { lat: 48.2, lon: 16.4, brightness: 0.5 });   // Vienna
    cities.push(CityLight { lat: 50.1, lon: 14.4, brightness: 0.4 });   // Prague
    cities.push(CityLight { lat: 52.2, lon: 21.0, brightness: 0.5 });   // Warsaw
    cities.push(CityLight { lat: 59.9, lon: 10.8, brightness: 0.4 });   // Oslo
    cities.push(CityLight { lat: 55.7, lon: 12.6, brightness: 0.4 });   // Copenhagen
    cities.push(CityLight { lat: 60.2, lon: 24.9, brightness: 0.4 });   // Helsinki
    cities.push(CityLight { lat: 38.7, lon: -9.1, brightness: 0.5 });   // Lisbon
    cities.push(CityLight { lat: 40.9, lon: 14.3, brightness: 0.5 });   // Naples
    cities.push(CityLight { lat: 43.3, lon: 11.3, brightness: 0.4 });   // Florence
    cities.push(CityLight { lat: 45.4, lon: 12.3, brightness: 0.4 });   // Venice
    cities.push(CityLight { lat: 47.5, lon: 19.0, brightness: 0.5 });   // Budapest
    cities.push(CityLight { lat: 44.4, lon: 26.1, brightness: 0.4 });   // Bucharest
    cities.push(CityLight { lat: 42.7, lon: 23.3, brightness: 0.4 });   // Sofia
    cities.push(CityLight { lat: 37.9, lon: 23.7, brightness: 0.5 });   // Athens
    cities.push(CityLight { lat: 53.3, lon: -6.3, brightness: 0.4 });   // Dublin
    cities.push(CityLight { lat: 53.5, lon: -2.2, brightness: 0.5 });   // Manchester
    cities.push(CityLight { lat: 55.9, lon: -3.2, brightness: 0.4 });   // Edinburgh
    cities.push(CityLight { lat: 59.9, lon: 30.3, brightness: 0.5 });   // St Petersburg
    cities.push(CityLight { lat: 50.4, lon: 30.5, brightness: 0.6 });   // Kyiv

    // Russia & Central Asia
    cities.push(CityLight { lat: 54.7, lon: 20.5, brightness: 0.3 });   // Kaliningrad
    cities.push(CityLight { lat: 56.8, lon: 60.6, brightness: 0.4 });   // Yekaterinburg
    cities.push(CityLight { lat: 55.0, lon: 73.4, brightness: 0.3 });   // Omsk
    cities.push(CityLight { lat: 55.0, lon: 82.9, brightness: 0.5 });   // Novosibirsk
    cities.push(CityLight { lat: 56.0, lon: 93.0, brightness: 0.3 });   // Krasnoyarsk
    cities.push(CityLight { lat: 43.2, lon: 76.9, brightness: 0.4 });   // Almaty
    cities.push(CityLight { lat: 51.2, lon: 71.4, brightness: 0.3 });   // Astana
    cities.push(CityLight { lat: 41.3, lon: 69.3, brightness: 0.4 });   // Tashkent
    cities.push(CityLight { lat: 43.3, lon: 131.9, brightness: 0.3 });  // Vladivostok

    // Asia
    cities.push(CityLight { lat: 1.3, lon: 103.9, brightness: 0.7 });   // Singapore
    cities.push(CityLight { lat: 13.8, lon: 100.5, brightness: 0.6 });  // Bangkok
    cities.push(CityLight { lat: 14.6, lon: 121.0, brightness: 0.6 });  // Manila
    cities.push(CityLight { lat: 3.1, lon: 101.7, brightness: 0.5 });   // Kuala Lumpur
    cities.push(CityLight { lat: 21.0, lon: 105.9, brightness: 0.5 });  // Hanoi
    cities.push(CityLight { lat: 10.8, lon: 106.7, brightness: 0.6 });  // Ho Chi Minh City
    cities.push(CityLight { lat: 25.0, lon: 121.5, brightness: 0.6 });  // Taipei
    cities.push(CityLight { lat: 34.7, lon: 113.6, brightness: 0.6 });  // Zhengzhou
    cities.push(CityLight { lat: 30.6, lon: 104.1, brightness: 0.6 });  // Chengdu
    cities.push(CityLight { lat: 29.6, lon: 106.5, brightness: 0.6 });  // Chongqing
    cities.push(CityLight { lat: 36.1, lon: 120.4, brightness: 0.5 });  // Qingdao
    cities.push(CityLight { lat: 38.0, lon: 114.5, brightness: 0.5 });  // Shijiazhuang
    cities.push(CityLight { lat: 36.7, lon: 117.0, brightness: 0.5 });  // Jinan
    cities.push(CityLight { lat: 30.3, lon: 114.4, brightness: 0.6 });  // Wuhan
    cities.push(CityLight { lat: 28.2, lon: 113.0, brightness: 0.5 });  // Changsha
    cities.push(CityLight { lat: 26.1, lon: 119.3, brightness: 0.5 });  // Fuzhou
    cities.push(CityLight { lat: 24.5, lon: 118.1, brightness: 0.4 });  // Xiamen
    cities.push(CityLight { lat: 45.8, lon: 126.7, brightness: 0.5 });  // Harbin
    cities.push(CityLight { lat: 43.9, lon: 125.3, brightness: 0.4 });  // Changchun
    cities.push(CityLight { lat: 41.8, lon: 123.4, brightness: 0.6 });  // Shenyang
    cities.push(CityLight { lat: 38.9, lon: 121.6, brightness: 0.5 });  // Dalian
    cities.push(CityLight { lat: 39.1, lon: 117.2, brightness: 0.6 });  // Tianjin
    cities.push(CityLight { lat: 16.8, lon: 96.2, brightness: 0.5 });   // Yangon
    cities.push(CityLight { lat: 11.6, lon: 104.9, brightness: 0.4 });  // Phnom Penh
    cities.push(CityLight { lat: 18.0, lon: 102.6, brightness: 0.3 });  // Vientiane

    // Middle East expanded
    cities.push(CityLight { lat: 25.2, lon: 55.3, brightness: 0.6 });   // Dubai
    cities.push(CityLight { lat: 24.5, lon: 54.7, brightness: 0.5 });   // Abu Dhabi
    cities.push(CityLight { lat: 24.7, lon: 46.7, brightness: 0.5 });   // Riyadh
    cities.push(CityLight { lat: 21.4, lon: 39.8, brightness: 0.5 });   // Jeddah
    cities.push(CityLight { lat: 32.1, lon: 34.8, brightness: 0.6 });   // Tel Aviv
    cities.push(CityLight { lat: 35.7, lon: 51.4, brightness: 0.6 });   // Tehran
    cities.push(CityLight { lat: 33.3, lon: 44.4, brightness: 0.5 });   // Baghdad
    cities.push(CityLight { lat: 29.4, lon: 48.0, brightness: 0.4 });   // Kuwait City
    cities.push(CityLight { lat: 26.2, lon: 50.6, brightness: 0.4 });   // Manama/Bahrain
    cities.push(CityLight { lat: 25.3, lon: 51.5, brightness: 0.4 });   // Doha
    cities.push(CityLight { lat: 33.5, lon: 36.3, brightness: 0.4 });   // Damascus
    cities.push(CityLight { lat: 33.9, lon: 35.5, brightness: 0.4 });   // Beirut
    cities.push(CityLight { lat: 31.8, lon: 35.2, brightness: 0.4 });   // Jerusalem
    cities.push(CityLight { lat: 40.2, lon: 44.5, brightness: 0.3 });   // Yerevan
    cities.push(CityLight { lat: 41.7, lon: 44.8, brightness: 0.3 });   // Tbilisi
    cities.push(CityLight { lat: 40.4, lon: 49.9, brightness: 0.4 });   // Baku

    // Africa expanded
    cities.push(CityLight { lat: -1.3, lon: 36.8, brightness: 0.4 });   // Nairobi
    cities.push(CityLight { lat: -33.9, lon: 18.4, brightness: 0.5 });  // Cape Town
    cities.push(CityLight { lat: -26.2, lon: 28.0, brightness: 0.5 });  // Johannesburg
    cities.push(CityLight { lat: 33.6, lon: -7.6, brightness: 0.4 });   // Casablanca
    cities.push(CityLight { lat: -4.3, lon: 15.3, brightness: 0.4 });   // Kinshasa
    cities.push(CityLight { lat: -6.8, lon: 39.3, brightness: 0.4 });   // Dar es Salaam
    cities.push(CityLight { lat: 9.0, lon: 38.7, brightness: 0.4 });    // Addis Ababa
    cities.push(CityLight { lat: 36.8, lon: 10.2, brightness: 0.4 });   // Tunis
    cities.push(CityLight { lat: 36.7, lon: 3.1, brightness: 0.4 });    // Algiers
    cities.push(CityLight { lat: 14.7, lon: -17.4, brightness: 0.3 });  // Dakar
    cities.push(CityLight { lat: -15.4, lon: 28.3, brightness: 0.3 });  // Lusaka
    cities.push(CityLight { lat: -25.7, lon: 28.2, brightness: 0.4 });  // Pretoria
    cities.push(CityLight { lat: -29.9, lon: 31.0, brightness: 0.4 });  // Durban
    cities.push(CityLight { lat: 0.3, lon: 32.6, brightness: 0.3 });    // Kampala
    cities.push(CityLight { lat: -1.9, lon: 30.1, brightness: 0.2 });   // Kigali
    cities.push(CityLight { lat: 12.0, lon: -1.5, brightness: 0.3 });   // Ouagadougou
    cities.push(CityLight { lat: 5.3, lon: -4.0, brightness: 0.4 });    // Abidjan
    cities.push(CityLight { lat: 4.0, lon: 9.7, brightness: 0.4 });     // Douala
    cities.push(CityLight { lat: -8.8, lon: 13.2, brightness: 0.4 });   // Luanda
    cities.push(CityLight { lat: -17.8, lon: 31.0, brightness: 0.3 });  // Harare
    cities.push(CityLight { lat: -25.0, lon: 32.6, brightness: 0.2 });  // Maputo

    // South America expanded
    cities.push(CityLight { lat: 4.7, lon: -74.1, brightness: 0.5 });   // Bogotá
    cities.push(CityLight { lat: -12.0, lon: -77.0, brightness: 0.5 }); // Lima
    cities.push(CityLight { lat: -33.5, lon: -70.7, brightness: 0.5 }); // Santiago
    cities.push(CityLight { lat: -22.9, lon: -43.2, brightness: 0.6 }); // Rio de Janeiro
    cities.push(CityLight { lat: 10.5, lon: -66.9, brightness: 0.5 });  // Caracas
    cities.push(CityLight { lat: -0.2, lon: -78.5, brightness: 0.4 });  // Quito
    cities.push(CityLight { lat: -2.2, lon: -79.9, brightness: 0.3 });  // Guayaquil
    cities.push(CityLight { lat: -16.5, lon: -68.2, brightness: 0.4 }); // La Paz
    cities.push(CityLight { lat: -25.3, lon: -57.6, brightness: 0.3 }); // Asunción
    cities.push(CityLight { lat: -34.9, lon: -56.2, brightness: 0.3 }); // Montevideo
    cities.push(CityLight { lat: -3.1, lon: -60.0, brightness: 0.4 });  // Manaus
    cities.push(CityLight { lat: -8.1, lon: -35.0, brightness: 0.4 });  // Recife
    cities.push(CityLight { lat: -12.9, lon: -38.5, brightness: 0.5 }); // Salvador
    cities.push(CityLight { lat: -19.9, lon: -43.9, brightness: 0.5 }); // Belo Horizonte
    cities.push(CityLight { lat: -15.8, lon: -47.9, brightness: 0.5 }); // Brasília
    cities.push(CityLight { lat: -25.4, lon: -49.3, brightness: 0.5 }); // Curitiba
    cities.push(CityLight { lat: -30.0, lon: -51.2, brightness: 0.4 }); // Porto Alegre
    cities.push(CityLight { lat: -3.7, lon: -38.5, brightness: 0.4 });  // Fortaleza

    // Oceania
    cities.push(CityLight { lat: -33.9, lon: 151.2, brightness: 0.6 }); // Sydney
    cities.push(CityLight { lat: -37.8, lon: 145.0, brightness: 0.5 }); // Melbourne
    cities.push(CityLight { lat: -36.8, lon: 174.8, brightness: 0.4 }); // Auckland
    cities.push(CityLight { lat: -27.5, lon: 153.0, brightness: 0.4 }); // Brisbane
    cities.push(CityLight { lat: -31.9, lon: 115.9, brightness: 0.4 }); // Perth
    cities.push(CityLight { lat: -34.9, lon: 138.6, brightness: 0.3 }); // Adelaide
    cities.push(CityLight { lat: -41.3, lon: 174.8, brightness: 0.3 }); // Wellington
    cities.push(CityLight { lat: -43.5, lon: 172.6, brightness: 0.2 }); // Christchurch

    cities
}

/// Add a megacity cluster with central bright point and surrounding glow.
fn add_megacity_cluster(cities: &mut Vec<CityLight>, lat: f64, lon: f64, brightness: f64, spread: usize) {
    // Central bright core
    cities.push(CityLight { lat, lon, brightness });

    // Surrounding glow points
    let offsets = [
        (0.3, 0.0), (-0.3, 0.0), (0.0, 0.3), (0.0, -0.3),
        (0.2, 0.2), (-0.2, 0.2), (0.2, -0.2), (-0.2, -0.2),
        (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5),
    ];

    for (i, (dlat, dlon)) in offsets.iter().enumerate() {
        if i >= spread {
            break;
        }
        cities.push(CityLight {
            lat: lat + dlat,
            lon: lon + dlon,
            brightness: brightness * 0.6,
        });
    }
}

/// Add a corridor of connected cities.
fn add_corridor(cities: &mut Vec<CityLight>, points: &[(f64, f64, f64)]) {
    for (lat, lon, brightness) in points {
        cities.push(CityLight {
            lat: *lat,
            lon: *lon,
            brightness: *brightness,
        });
    }
}


/// Ray-casting point-in-polygon test.
/// Casts a horizontal ray from the test point and counts how many polygon
/// edges it crosses. An odd count means the point is inside.
fn point_in_polygon(lat: f64, lon: f64, polygon: &[(f64, f64)]) -> bool {
    let n = polygon.len();
    if n < 3 {
        return false;
    }

    let mut inside = false;
    let mut j = n - 1;

    for i in 0..n {
        let (yi, xi) = polygon[i];
        let (yj, xj) = polygon[j];

        // Check if the ray crosses this edge.
        if ((yi > lat) != (yj > lat))
            && (lon < (xj - xi) * (lat - yi) / (yj - yi) + xi)
        {
            inside = !inside;
        }
        j = i;
    }

    inside
}

/// Simplified coastline polygons: (latitude, longitude) in degrees.
/// Each sub-array is a closed polygon representing a landmass or island.
/// Vertices are listed counter-clockwise.
///
/// These are heavily simplified from ~100k+ point datasets down to
/// the minimum vertices needed to be recognizable at terminal resolution.
static COASTLINE_DATA: &[&[(f64, f64)]] = &[
    // North America
    &[
        (49.0, -125.0), (55.0, -130.0), (60.0, -140.0), (65.0, -168.0),
        (72.0, -157.0), (71.0, -155.0), (70.0, -140.0), (69.0, -105.0),
        (65.0, -88.0),  (60.0, -80.0),  (55.0, -60.0),  (47.0, -53.0),
        (45.0, -62.0),  (43.0, -66.0),  (41.0, -70.0),  (38.0, -75.0),
        (35.0, -75.0),  (30.0, -81.0),  (25.0, -80.0),  (25.0, -82.0),
        (30.0, -85.0),  (29.0, -89.0),  (26.0, -97.0),  (22.0, -98.0),
        (18.0, -105.0), (20.0, -106.0), (23.0, -110.0), (28.0, -112.0),
        (32.0, -117.0), (34.0, -120.0), (38.0, -123.0), (42.0, -124.0),
        (46.0, -124.0), (49.0, -125.0),
    ],
    // South America
    &[
        (10.0, -72.0),  (12.0, -70.0),  (11.0, -62.0),   (7.0, -58.0),
        (5.0, -52.0),   (0.0, -50.0),   (-5.0, -35.0),  (-10.0, -37.0),
        (-15.0, -39.0), (-20.0, -40.0), (-23.0, -43.0), (-30.0, -50.0),
        (-35.0, -57.0), (-42.0, -63.0), (-46.0, -66.0), (-52.0, -70.0),
        (-55.0, -68.0), (-55.0, -72.0), (-48.0, -76.0), (-40.0, -74.0),
        (-30.0, -72.0), (-20.0, -70.0), (-15.0, -76.0), (-10.0, -78.0),
        (-5.0, -81.0),  (0.0, -80.0),   (5.0, -77.0),   (10.0, -72.0),
    ],
    // Europe (mainland)
    &[
        (36.0, -9.0),  (37.0, -2.0),   (38.0, 0.0),    (43.0, 3.0),
        (44.0, 8.0),   (46.0, 13.0),   (45.0, 14.0),   (42.0, 19.0),
        (40.0, 20.0),  (38.0, 24.0),   (41.0, 29.0),   (43.0, 28.0),
        (45.0, 30.0),  (47.0, 32.0),   (50.0, 30.0),   (55.0, 20.0),
        (57.0, 12.0),  (55.0, 8.0),    (54.0, 9.0),    (53.0, 7.0),
        (52.0, 4.0),   (49.0, -1.0),   (48.0, -5.0),   (44.0, -2.0),
        (43.0, -9.0),  (42.0, -9.0),   (36.0, -9.0),
    ],
    // Scandinavia
    &[
        (56.0, 12.0),  (58.0, 7.0),   (62.0, 5.0),    (65.0, 12.0),
        (68.0, 15.0),  (70.0, 20.0),  (71.0, 28.0),   (69.0, 30.0),
        (65.0, 26.0),  (62.0, 24.0),  (60.0, 22.0),   (60.0, 27.0),
        (56.0, 18.0),  (56.0, 12.0),
    ],
    // Africa
    &[
        (37.0, -2.0),  (35.0, -1.0),   (32.0, -8.0),   (28.0, -13.0),
        (22.0, -17.0), (15.0, -17.0),  (12.0, -16.0),  (5.0, -5.0),
        (4.0, 2.0),    (4.0, 9.0),     (2.0, 10.0),    (-5.0, 12.0),
        (-12.0, 14.0), (-17.0, 12.0),  (-22.0, 14.0),  (-29.0, 17.0),
        (-34.0, 18.0), (-35.0, 21.0),  (-32.0, 28.0),  (-26.0, 33.0),
        (-15.0, 40.0), (-10.0, 40.0),  (-1.0, 42.0),   (5.0, 48.0),
        (12.0, 51.0),  (12.0, 44.0),   (15.0, 42.0),   (20.0, 37.0),
        (25.0, 35.0),  (30.0, 33.0),   (32.0, 32.0),   (35.0, 12.0),
        (37.0, 10.0),  (37.0, -2.0),
    ],
    // Asia (mainland — simplified)
    &[
        (42.0, 28.0),  (45.0, 37.0),   (43.0, 40.0),   (42.0, 45.0),
        (40.0, 50.0),  (37.0, 55.0),   (30.0, 48.0),   (25.0, 56.0),
        (22.0, 60.0),  (25.0, 62.0),   (25.0, 68.0),   (25.0, 72.0),
        (22.0, 78.0),  (18.0, 78.0),   (15.0, 80.0),   (8.0, 77.0),
        (8.0, 80.0),   (15.0, 82.0),   (20.0, 88.0),   (22.0, 92.0),
        (28.0, 97.0),  (22.0, 100.0),  (20.0, 107.0),  (22.0, 108.0),
        (30.0, 121.0), (35.0, 119.0),  (39.0, 122.0),  (41.0, 124.0),
        (43.0, 130.0), (48.0, 135.0),  (53.0, 141.0),  (55.0, 137.0),
        (60.0, 130.0), (63.0, 140.0),  (65.0, 170.0),  (67.0, 180.0),
        (70.0, 180.0), (72.0, 135.0),  (73.0, 80.0),   (70.0, 60.0),
        (68.0, 50.0),  (55.0, 30.0),   (50.0, 30.0),   (47.0, 32.0),
        (45.0, 30.0),  (42.0, 28.0),
    ],
    // Australia
    &[
        (-12.0, 130.0), (-13.0, 136.0), (-15.0, 141.0), (-18.0, 146.0),
        (-24.0, 152.0), (-28.0, 153.0), (-33.0, 152.0), (-37.0, 150.0),
        (-39.0, 146.0), (-38.0, 141.0), (-35.0, 137.0), (-34.0, 136.0),
        (-32.0, 133.0), (-32.0, 127.0), (-34.0, 122.0), (-34.0, 115.0),
        (-30.0, 115.0), (-24.0, 114.0), (-22.0, 114.0), (-18.0, 122.0),
        (-14.0, 126.0), (-12.0, 130.0),
    ],
    // UK / Ireland (simplified)
    &[
        (50.0, -5.0),  (51.0, 1.0),   (53.0, 0.0),    (54.0, -1.0),
        (55.0, -2.0),  (58.0, -3.0),  (58.0, -5.0),   (57.0, -7.0),
        (56.0, -6.0),  (55.0, -5.0),  (54.0, -6.0),   (52.0, -6.0),
        (51.0, -10.0), (52.0, -10.0), (54.0, -10.0),  (55.0, -8.0),
        (50.0, -5.0),
    ],
    // Japan (simplified)
    &[
        (31.0, 131.0), (33.0, 132.0),  (34.0, 135.0),  (35.0, 137.0),
        (37.0, 137.0), (38.0, 139.0),  (40.0, 140.0),  (41.0, 141.0),
        (43.0, 145.0), (44.0, 145.0),  (45.0, 142.0),  (43.0, 140.0),
        (42.0, 140.0), (40.0, 139.0),  (38.0, 138.0),  (36.0, 136.0),
        (34.0, 134.0), (33.0, 131.0),  (31.0, 131.0),
    ],
    // Greenland
    &[
        (60.0, -45.0), (63.0, -42.0),  (65.0, -38.0),  (70.0, -22.0),
        (76.0, -18.0), (80.0, -20.0),  (83.0, -30.0),  (83.0, -45.0),
        (80.0, -65.0), (75.0, -58.0),  (70.0, -55.0),  (65.0, -53.0),
        (60.0, -45.0),
    ],
    // Madagascar
    &[
        (-12.0, 49.0), (-16.0, 50.0),  (-20.0, 48.0),  (-24.0, 47.0),
        (-26.0, 45.0), (-24.0, 44.0),  (-20.0, 44.0),  (-16.0, 44.0),
        (-12.0, 49.0),
    ],
    // New Zealand (North Island approx.)
    &[
        (-35.0, 173.0), (-37.0, 175.0), (-39.0, 177.0), (-41.0, 175.0),
        (-39.0, 173.0), (-37.0, 174.0), (-35.0, 173.0),
    ],
    // New Zealand (South Island approx.)
    &[
        (-41.0, 172.0), (-44.0, 169.0), (-46.0, 167.0), (-47.0, 168.0),
        (-44.0, 172.0), (-42.0, 174.0), (-41.0, 172.0),
    ],
    // Indonesia / Borneo (simplified)
    &[
        (4.0, 108.0),  (7.0, 117.0),   (5.0, 119.0),  (2.0, 118.0),
        (0.0, 110.0),  (1.0, 109.0),   (4.0, 108.0),
    ],
    // Central America bridge
    &[
        (18.0, -88.0), (16.0, -86.0),  (14.0, -84.0),  (12.0, -82.0),
        (9.0, -79.0),  (8.0, -77.0),   (9.0, -78.0),   (10.0, -84.0),
        (15.0, -88.0), (18.0, -88.0),
    ],
    // Italy (boot shape)
    &[
        (44.0, 8.0),   (45.0, 11.0),   (46.0, 13.0),   (45.0, 14.0),
        (44.0, 15.0),  (42.0, 16.0),   (40.0, 18.0),   (38.0, 16.0),
        (38.0, 13.0),  (39.0, 9.0),    (41.0, 9.0),    (44.0, 8.0),
    ],
    // Cuba
    &[
        (22.0, -84.0), (22.0, -82.0),  (21.0, -78.0),  (20.0, -75.0),
        (20.0, -77.0), (21.0, -82.0),  (22.0, -84.0),
    ],
    // Indian subcontinent
    &[
        (35.0, 73.0),  (32.0, 75.0),   (28.0, 73.0),   (24.0, 72.0),
        (23.0, 69.0),  (20.0, 73.0),   (15.0, 74.0),   (12.0, 75.0),
        (8.0, 77.0),   (10.0, 80.0),   (13.0, 80.0),   (15.0, 80.0),
        (18.0, 84.0),  (20.0, 87.0),   (22.0, 89.0),   (24.0, 89.0),
        (26.0, 89.0),  (28.0, 88.0),   (28.0, 84.0),   (30.0, 81.0),
        (32.0, 79.0),  (35.0, 77.0),   (35.0, 73.0),
    ],
    // Arabian Peninsula
    &[
        (30.0, 35.0),  (28.0, 36.0),   (25.0, 37.0),   (22.0, 39.0),
        (18.0, 42.0),  (15.0, 43.0),   (12.0, 44.0),   (13.0, 48.0),
        (16.0, 52.0),  (22.0, 55.0),   (24.0, 55.0),   (26.0, 56.0),
        (25.0, 52.0),  (27.0, 50.0),   (29.0, 48.0),   (30.0, 47.0),
        (30.0, 40.0),  (30.0, 35.0),
    ],
    // Philippines (simplified)
    &[
        (18.0, 121.0), (16.0, 122.0),  (14.0, 121.0),  (12.0, 124.0),
        (10.0, 124.0), (8.0, 126.0),   (7.0, 126.0),   (9.0, 123.0),
        (11.0, 120.0), (14.0, 119.0),  (16.0, 120.0),  (18.0, 121.0),
    ],
    // Sri Lanka
    &[
        (10.0, 80.0),  (9.0, 80.0),    (7.0, 80.0),    (6.0, 81.0),
        (7.0, 82.0),   (9.0, 81.0),    (10.0, 80.0),
    ],
    // Korean Peninsula
    &[
        (38.0, 126.0), (36.0, 127.0),  (35.0, 129.0),  (34.0, 127.0),
        (33.0, 126.0), (34.0, 126.0),  (36.0, 126.0),  (38.0, 125.0),
        (39.0, 125.0), (40.0, 124.0),  (39.0, 127.0),  (38.0, 128.0),
        (38.0, 126.0),
    ],
    // Taiwan
    &[
        (25.0, 121.0), (24.0, 121.0),  (22.0, 121.0),  (22.0, 120.0),
        (23.0, 120.0), (25.0, 121.0),
    ],
    // Sumatra
    &[
        (5.0, 95.0),   (3.0, 99.0),    (0.0, 102.0),   (-2.0, 104.0),
        (-5.0, 105.0), (-6.0, 104.0),  (-3.0, 100.0),  (0.0, 98.0),
        (2.0, 96.0),   (5.0, 95.0),
    ],
    // Papua New Guinea
    &[
        (-3.0, 141.0), (-4.0, 143.0),  (-5.0, 146.0),  (-6.0, 148.0),
        (-8.0, 148.0), (-10.0, 150.0), (-10.0, 147.0), (-8.0, 143.0),
        (-6.0, 141.0), (-3.0, 141.0),
    ],
];
