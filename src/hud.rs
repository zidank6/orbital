use crate::render::Renderer;
use crate::types::{TermColor, Units};

/// Heads-Up Display showing real-time satellite metrics.
/// Rendered in the top-left corner of the terminal using box-drawing characters.
pub fn render_hud(
    renderer: &mut Renderer,
    lat: f64,
    lon: f64,
    alt_km: f64,
    speed_kmh: f64,
    units: &Units,
    fps: f64,
    auto_follow: bool,
    zoom: f64,
    user_location: Option<(f64, f64)>,
    distance_to_sat: Option<f64>,
    satellite_name: &str,
    time: &chrono::DateTime<chrono::Utc>,
) {
    let x_start: u16 = 1;
    let y_start: u16 = 1;

    // ── RIGHT SIDE: Time Display ──
    let time_utc_str = time.format("%Y-%m-%d %H:%M:%S UTC").to_string();
    let time_local: chrono::DateTime<chrono::Local> = chrono::DateTime::from(*time);
    let time_local_str = time_local.format("%Y-%m-%d %H:%M:%S %Z").to_string();

    let box_w = time_utc_str.len().max(time_local_str.len()) + 6;
    // Position at top right, with more margin (4 chars) to prevent clipping
    let x_right = renderer.width.saturating_sub(box_w as u16).saturating_sub(4);
    let y_right = 1;

    // Labeled border "┌── TIME ──┐"
    let label = " TIME ";
    let dash_len = (box_w.saturating_sub(label.len() + 2)) / 2;
    let dash = "─".repeat(dash_len);
    // Adjust if odd width
    let dash_r = "─".repeat(box_w.saturating_sub(1 + dash_len + label.len() + 1));

    renderer.draw_str(x_right, y_right, &format!("┌{}{}{}┐", dash, label, dash_r), TermColor::Gray);
    renderer.draw_str(x_right, y_right + 1, &format!("│ {:^width$} │", time_utc_str, width = box_w - 4), TermColor::White);
    renderer.draw_str(x_right, y_right + 2, &format!("│ {:^width$} │", time_local_str, width = box_w - 4), TermColor::Gray);
    renderer.draw_str(x_right, y_right + 3, &format!("└{}┘", "─".repeat(box_w - 2)), TermColor::Gray);

    // ── LEFT SIDE: Satellite Info ──
    let lat_dir = if lat >= 0.0 { "N" } else { "S" };
    let lon_dir = if lon >= 0.0 { "E" } else { "W" };

    // Convert values based on selected units.
    let alt_display = units.convert_km(alt_km);
    let speed_display = units.convert_km(speed_kmh);
    let dist_label = units.distance_label();
    let speed_label = units.speed_label();

    // Camera mode indicator.
    let cam_mode = if auto_follow { "AUTO" } else { "MANUAL" };
    let zoom_str = format!("{:.0}%", zoom * 100.0);



    // Format distance to satellite.
    let dist_str = match distance_to_sat {
        Some(d) => {
            let d_display = units.convert_km(d);
            format!("{} {}", format_number(d_display), dist_label)
        }
        None => "--".to_string(),
    };

    // Fixed-width box (30 chars inner width).
    const W: usize = 32;

    // Build the HUD lines with consistent width.
    let mut lines: Vec<String> = vec![];

    // Build header with satellite name.
    let header_label = format!("{} TRACKER", satellite_name);
    let header_dashes = if header_label.len() + 4 < W + 2 {
        W + 2 - header_label.len() - 4
    } else {
        1
    };
    lines.push(format!("┌─ {} {}┐", header_label, "─".repeat(header_dashes)));

    // Position section.
    lines.push(format!("│ {:^width$} │", "── Position ──", width = W));
    lines.push(format!("│ LAT   {:>7.2}° {:<width$}│", lat.abs(), lat_dir, width = W - 14));
    lines.push(format!("│ LON   {:>7.2}° {:<width$}│", lon.abs(), lon_dir, width = W - 14));
    lines.push(format!("│ ALT   {:>7.0} {:<width$}│", alt_display, dist_label, width = W - 14));
    lines.push(format!("│ SPD {:>9} {:<width$}│", format_number(speed_display), speed_label, width = W - 13));

    // User section (if location known).
    if let Some((user_lat, user_lon)) = user_location {
        let user_lat_dir = if user_lat >= 0.0 { "N" } else { "S" };
        let user_lon_dir = if user_lon >= 0.0 { "E" } else { "W" };

        lines.push(format!("│{:─^width$}│", "", width = W + 2));
        lines.push(format!("│ {:^width$} │", "── Your Location ──", width = W));
        lines.push(format!(
            "│ YOU   {:>6.2}°{} {:>7.2}°{:<width$}│",
            user_lat.abs(), user_lat_dir,
            user_lon.abs(), user_lon_dir,
            width = W - 22
        ));

        lines.push(format!("│ DIST    {:>width$} │", dist_str, width = W - 8));
    }

    // Camera section.
    lines.push(format!("│{:─^width$}│", "", width = W + 2));
    lines.push(format!("│ CAM {:6}   ZOOM {:>5}{:width$}│", cam_mode, zoom_str, "", width = W - 22));
    lines.push(format!("│ FPS {:>4.0}{:width$}│", fps, "", width = W - 7));

    lines.push(format!("└{}┘", "─".repeat(W + 2)));

    // Draw each line of the HUD box.
    for (i, line) in lines.iter().enumerate() {
        let y = y_start + i as u16;

        // Default color is gray.
        let mut color = TermColor::Gray;



        // Highlight section headers.
        if line.contains("Position") || line.contains("Your Location") {
            color = TermColor::White;
        }

        renderer.draw_str(x_start, y, line, color);
    }

    // Draw keyboard hints at the bottom.
    render_controls_hint(renderer);
}

/// Render keyboard controls hint at the bottom of the screen.
fn render_controls_hint(renderer: &mut Renderer) {
    let y = renderer.height.saturating_sub(1);

    // Draw a subtle background bar.
    for x in 0..renderer.width {
        renderer.draw_char(x, y, ' ', TermColor::Gray);
    }

    // Build the hint with highlighted keys.
    let hint_parts = [
        ("", TermColor::Gray),
        (" ←→↑↓", TermColor::Cyan),
        (" Pan  ", TermColor::White),
        ("│", TermColor::Gray),
        (" SPACE", TermColor::Cyan),
        (" Follow  ", TermColor::White),
        ("│", TermColor::Gray),
        (" +/-", TermColor::Cyan),
        (" Zoom  ", TermColor::White),
        ("│", TermColor::Gray),
        (" R", TermColor::Cyan),
        (" Reset  ", TermColor::White),
        ("│", TermColor::Gray),
        (" Q", TermColor::Cyan),
        (" Quit ", TermColor::White),
    ];

    // Calculate total width for centering.
    let total_width: usize = hint_parts.iter().map(|(s, _)| s.chars().count()).sum();

    let start_x = if total_width < renderer.width as usize {
        (renderer.width as usize - total_width) / 2
    } else {
        0
    } as u16;

    // Draw each part with its color.
    let mut x = start_x;
    for (text, color) in hint_parts {
        renderer.draw_str(x, y, text, color);
        x += text.chars().count() as u16;
    }
}

/// Format a number with comma separators for readability (e.g. 27600 -> "27,600").
fn format_number(n: f64) -> String {
    let n = n as i64;
    let s = n.to_string();
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();

    for (i, ch) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i) % 3 == 0 {
            result.push(',');
        }
        result.push(*ch);
    }

    result
}
