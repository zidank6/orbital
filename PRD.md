# Orbital (ISS Tracker) - Product Requirements Document

## Project Overview

A real-time 3D ASCII ISS tracker for the terminal. Renders Earth as a rotating sphere with realistic continents, tracking the International Space Station as it orbits in real-time. Features smooth animations, chase cam perspective, and a minimal aesthetic.

**Target Platform:** Terminal (cross-platform via Rust)  
**Execution:** Single command: `orbital`

---

## Vision & Aesthetic

**Core Experience:**
- Ambient, meditative space documentary feel
- Continuous smooth motion - never static
- ISS stays centered while Earth rotates beneath
- Real orbital data driving all movement
- Minimal UI, maximum visual impact

**Visual Style:**
- Limited color palette (use color sparingly for emphasis)
- Smooth ASCII gradients over hard edges
- Realistic Earth geography with elevation detail
- Clean, understated HUD

---

## Core Features

### 1. 3D Earth Rendering
- Realistic continent shapes and coastlines
- Elevation data (mountains, terrain height)
- Ocean vs land differentiation via ASCII characters
- Day/night terminator with brightness/color variation
- Smooth rotation (independent of ISS orbit)

### 2. ISS Orbital Tracking
- Real-time position from API (Open Notify or Space-Track.org)
- Mathematical orbital prediction using TLE data
- 90-minute orbital period accurately represented
- Smooth interpolation between API updates

### 3. Chase Camera System
- Camera follows ISS at same orbital speed
- Offset position: 45-60° behind and slightly above
- ISS appears relatively stationary (center or center-right)
- Earth rotates beneath both camera and ISS
- Creates sense of constant forward motion

### 4. Background Elements
- Starfield with subtle twinkling animation
- Occasional shooting stars (rare, not distracting)
- Stars pan slowly opposite to orbital motion for depth

---

## Visual Components

### Earth Sphere

**Geometry:**
- 3D sphere using rotation matrix projection
- Z-buffer for proper depth rendering
- Smooth curvature visible

**Texturing:**
- Continents: Realistic coastline data
- Oceans: `~` or similar water characters
- Land: `▓` or terrain-appropriate characters
- Mountains/Elevation: `^` or height-based shading
- Use character density for shading (`.:-=+*#%@`)

**Day/Night:**
- Sun position calculated based on real time
- Day side: brighter characters/colors
- Night side: darker characters/colors
- Smooth gradient at terminator line
- No clouds initially (may interfere with Earth detail)

**Colors:**
- Ocean: Deep blue tones
- Land: Earth tones (greens, browns)
- Ice caps: White/cyan
- Use sparingly - readability over realism

### ISS Model

**Design:**
- Detailed ASCII art representation
- Recognizable solar panels and main module
- Example scale: 5-10 characters wide
- Reference actual ISS structure

**Animation:**
- Subtle rotation/bobbing for "alive" feeling
- Solar panels could have slight angle changes
- No aggressive movement - stays mostly static relative to camera

**Orbital Trail:**
- Fading dots behind ISS
- Dithered appearance (density decreases with distance)
- Shows previous ~30-60 seconds of path
- Subtle, doesn't clutter view

**Effects:**
- No glow/halo (keep it clean)
- High contrast against space background

### HUD (Heads-Up Display)

**Location:** Top-left corner

**Metrics Display:**
- Latitude / Longitude (real-time)
- Altitude (in km or miles)
- Speed (km/h or mph)
- Distance from user's location (km or miles)
- Orbital period remaining (optional)
- Current timezone (UTC)

**Design:**
- Minimal, clean layout
- Small footprint (doesn't obstruct view)
- Monospace font aligned properly
- Subtle separators/boxes
- Not toggleable (always visible)

**Example Layout:**
```
┌─ ISS TRACKER ─────────────┐
│ LAT: 28.5° N              │
│ LON: 80.6° W              │
│ ALT: 408 km               │
│ SPD: 27,600 km/h          │
│ DIST: 1,847 km            │
└───────────────────────────┘
```

### Background Starfield

**Behavior:**
- Static star positions (for performance)
- Subtle twinkling: random brightness variations
- Shooting stars: 1-2 per minute, diagonal streak
- Stars pan slowly opposite orbital direction

**Density:**
- Sparse enough not to clutter
- Denser when ISS is on night side of Earth

---

## Technical Specifications

### Performance
- **Target FPS:** 60 (adjust to 30 if hardware struggles)
- **Render resolution:** Full terminal size (responsive)
- **Update rate:** Smooth interpolation between frames

### Data Sources
- **ISS Position:** Open Notify API (`http://api.open-notify.org/iss-now.json`)
- **TLE Data:** Space-Track.org or Celestrak for orbital calculations
- **Geography:** Built-in coastline/elevation dataset
- **User Location:** IP geolocation or manual entry via CLI flag

### Orbital Mechanics
- Use TLE (Two-Line Element) data for accurate predictions
- Calculate position every frame using SGP4 algorithm
- API updates every 5-10 seconds to correct drift
- Math handles orbital period (~90 minutes)

### Rendering Pipeline
1. Calculate ISS 3D position from orbital data
2. Position camera relative to ISS (chase cam offset)
3. Render Earth sphere with rotation
4. Project continents onto sphere surface
5. Apply day/night shading based on sun position
6. Render ISS model at calculated position
7. Render orbital trail (fading dots)
8. Render background stars
9. Overlay HUD

### Libraries (Rust)
- **Terminal:** `crossterm` or `ratatui` for rendering
- **HTTP:** `reqwest` for API calls
- **JSON:** `serde_json` for parsing
- **Math:** `nalgebra` for 3D transformations
- **Orbital:** `sgp4` crate for satellite position calculations
- **Time:** `chrono` for timezone handling

---

## User Interface

### Launch
```bash
cli-iss
```

**Optional flags:**
```bash
cli-iss --fps 30              # Set frame rate
cli-iss --location "40.7,-74" # Manual lat/lon
cli-iss --metric              # Use metric units
cli-iss --imperial            # Use imperial units
```

### Controls
- **q** or **Ctrl+C**: Quit
- **Arrow keys**: (Future) Manual camera control
- **Space**: (Future) Toggle auto-tracking

### Configuration
- No config file required
- All settings via CLI arguments
- Sensible defaults (auto-location, 60 FPS, metric)

---

## Implementation Phases

### Phase 1: Core Rendering
- 3D sphere projection working
- Basic Earth with continents
- Static camera view

### Phase 2: ISS Integration
- API integration for real position
- ISS model rendering at correct location
- Orbital path calculation

### Phase 3: Animation & Camera
- Chase cam implementation
- Smooth Earth rotation
- Continuous orbital motion

### Phase 4: Polish
- Day/night shading
- Starfield with twinkling
- Orbital trail effects
- HUD with live metrics

### Phase 5: Optimization
- 60 FPS target achieved
- Efficient rendering pipeline
- Responsive terminal resizing

---

## Technical Challenges

### 1. 3D Projection
- **Challenge:** Mapping sphere to 2D ASCII grid
- **Solution:** Orthographic projection with rotation matrices

### 2. Smooth Animation
- **Challenge:** 60 FPS in terminal
- **Solution:** Efficient character buffer updates, only redraw changed regions

### 3. Orbital Calculations
- **Challenge:** Accurate ISS position prediction
- **Solution:** SGP4 algorithm via existing Rust crate

### 4. Terminal Compatibility
- **Challenge:** Different terminal sizes/capabilities
- **Solution:** Dynamic scaling, graceful degradation

### 5. Data Refresh
- **Challenge:** Balancing API calls vs prediction accuracy
- **Solution:** Mathematical prediction with periodic corrections

---

## Future Enhancements (Post-MVP)

- Multiple satellite tracking (Starlink, Hubble)
- Historical ISS path replay
- Screenshot/recording capability
- Night mode optimizations
- Constellation overlays
- Docking/spacewalk event notifications
- Real astronaut count display
- Custom camera angles/zoom

---

## Success Metrics

**Technical:**
- Maintains 60 FPS on modern hardware
- Accurate ISS position (<1km error)
- Smooth animations (no jitter)

**Visual:**
- Recognizable Earth geography
- Clear ISS visibility
- Aesthetic appeal (portfolio-worthy)

**UX:**
- Launches in <2 seconds
- Zero configuration required
- Intuitive, meditative experience

---

**Last Updated:** February 12, 2026  
**Status:** PRD Complete - Ready for Implementation
