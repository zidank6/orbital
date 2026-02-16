mod app;
mod camera;
mod earth;
mod geography;
mod hud;
mod satellite;
mod render;
mod stars;
mod sun;
mod types;

use std::io;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use clap::Parser;
use crossterm::{
    cursor, event, execute,
    terminal::{self, ClearType},
};

use crate::app::App;
use crate::satellite::SatelliteQuery;
use crate::types::Units;

/// Orbital — Real-time ISS tracker for the terminal.
/// Renders Earth as a 3D ASCII sphere and tracks the ISS using
/// SGP4 orbital mechanics from live TLE data.
#[derive(Parser, Debug)]
#[command(name = "orbital", version, about)]
struct Args {
    /// Target frames per second (default: 60)
    #[arg(long, default_value_t = 60)]
    fps: u32,

    /// Use metric units (km, km/h) — this is the default
    #[arg(long)]
    metric: bool,

    /// Use imperial units (miles, mph)
    #[arg(long)]
    imperial: bool,

    /// Manual location as "lat,lon" (e.g. "40.7,-74.0")
    #[arg(long)]
    location: Option<String>,

    /// Satellite name to track (e.g. "hubble", "tiangong")
    #[arg(long)]
    satellite: Option<String>,

    /// NORAD Catalog Number to track (e.g. 20580 for Hubble)
    #[arg(long)]
    id: Option<u64>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Determine units — imperial flag overrides, default is metric.
    let units = if args.imperial {
        Units::Imperial
    } else {
        Units::Metric
    };

    // Validate FPS range.
    let target_fps = args.fps.clamp(10, 120);
    let frame_duration = Duration::from_secs_f64(1.0 / target_fps as f64);

    // Parse manual location if provided.
    let manual_location = args.location.as_ref().and_then(|loc| {
        let parts: Vec<&str> = loc.split(',').collect();
        if parts.len() == 2 {
            let lat = parts[0].trim().parse::<f64>().ok()?;
            let lon = parts[1].trim().parse::<f64>().ok()?;
            Some((lat, lon))
        } else {
            None
        }
    });

    // Get terminal size.
    let (width, height) = terminal::size().context("Failed to get terminal size")?;

    // Determine which satellite to track.
    let sat_query = if let Some(id) = args.id {
        SatelliteQuery::ByNoradId(id)
    } else if let Some(name) = args.satellite {
        SatelliteQuery::ByName(name)
    } else {
        SatelliteQuery::Default
    };

    // Initialize the app (this fetches TLE data and sets up SGP4).
    let mut app = App::new(width, height, units, manual_location, &sat_query)?;

    // Set up the terminal for raw rendering.
    setup_terminal()?;

    // Main render loop.
    let result = run_loop(&mut app, frame_duration);

    // Always clean up the terminal, even if the loop errored.
    cleanup_terminal()?;

    result
}

/// Set terminal to raw mode and prepare for rendering.
fn setup_terminal() -> Result<()> {
    terminal::enable_raw_mode().context("Failed to enable raw mode")?;
    execute!(
        io::stdout(),
        terminal::EnterAlternateScreen,
        cursor::Hide,
        terminal::Clear(ClearType::All),
    )
    .context("Failed to set up terminal")?;
    Ok(())
}

/// Restore the terminal to its original state.
fn cleanup_terminal() -> Result<()> {
    execute!(
        io::stdout(),
        cursor::Show,
        terminal::LeaveAlternateScreen,
    )
    .context("Failed to restore terminal")?;
    terminal::disable_raw_mode().context("Failed to disable raw mode")?;
    Ok(())
}

/// Main rendering loop. Runs until the user quits or an error occurs.
fn run_loop(app: &mut App, frame_duration: Duration) -> Result<()> {
    let mut last_frame = Instant::now();

    loop {
        let frame_start = Instant::now();
        let dt = frame_start.duration_since(last_frame).as_secs_f64();
        last_frame = frame_start;

        // Handle input events (non-blocking).
        // We poll with zero timeout so we never block the render loop.
        while event::poll(Duration::ZERO).context("Failed to poll events")? {
            match event::read().context("Failed to read event")? {
                event::Event::Key(key_event) => {
                    match key_event.code {
                        event::KeyCode::Char('q') => app.should_quit = true,
                        event::KeyCode::Char('c')
                            if key_event
                                .modifiers
                                .contains(event::KeyModifiers::CONTROL) =>
                        {
                            app.should_quit = true;
                        }
                        // Camera controls:
                        event::KeyCode::Left => app.camera.pan(-1.0, 0.0),
                        event::KeyCode::Right => app.camera.pan(1.0, 0.0),
                        event::KeyCode::Up => app.camera.pan(0.0, 1.0),
                        event::KeyCode::Down => app.camera.pan(0.0, -1.0),
                        event::KeyCode::Char(' ') => app.camera.toggle_auto_follow(),
                        event::KeyCode::Char('+') | event::KeyCode::Char('=') => {
                            app.camera.zoom_by(1.1);
                        }
                        event::KeyCode::Char('-') | event::KeyCode::Char('_') => {
                            app.camera.zoom_by(0.9);
                        }
                        event::KeyCode::Char('r') | event::KeyCode::Char('R') => {
                            app.camera.reset();
                        }
                        _ => {}
                    }
                }
                event::Event::Resize(w, h) => {
                    app.resize(w, h);
                }
                _ => {}
            }
        }

        if app.should_quit {
            break;
        }

        // Update state with delta time for smooth animation.
        app.update(dt)?;

        // Render the frame.
        app.render()?;

        // Sleep for the remainder of the frame to hit our target FPS.
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
    }

    Ok(())
}

