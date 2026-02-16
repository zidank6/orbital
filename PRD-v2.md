# Orbital v2 — Multi-Satellite Tracking PRD

## Overview

Extend Orbital to track **any satellite** in orbit, not just the ISS. Users can specify a satellite by NORAD Catalog ID or by name via the CLI. The default remains the ISS for a seamless out-of-the-box experience.

---

## User Interface

### CLI

```bash
orbital                           # Default: tracks the ISS (NORAD 25544)
orbital --satellite "hubble"      # Search by name (case-insensitive partial match)
orbital --id 20580                # Search by NORAD Catalog Number
```

If `--satellite` matches multiple results, the **first result** from CelesTrak is used (typically the most relevant match). An error message is shown if no match is found.

### HUD Changes

The HUD header dynamically displays the tracked satellite's name:

```
┌─ HUBBLE TRACKER ──────────────┐
│      ── Satellite Position ── │
│ LAT     28.47° N              │
│ LON     80.65° W              │
│ ALT     540 km                │
│ SPD   27,300 km/h             │
│──────────────────────────────-│
│      ── Your Location ──      │
...
```

- "ISS Position" → "Satellite Position" (generic) or keep satellite name
- "ISS TRACKER" → "{NAME} TRACKER"

### Satellite Sprite

| Satellite | Sprite |
|-----------|--------|
| ISS (25544) | Current detailed ISS art with solar panels |
| All others | Generic compact satellite icon |

```
ISS:     "    |------|    "
         "####|  ()  |####"
         "    |------|    "

Generic: "  [-o-]  "
```

---

## Technical Design

### CelesTrak API

**By NORAD ID:**
```
GET https://celestrak.org/NORAD/elements/gp.php?CATNR=25544&FORMAT=JSON
```

**By Name (partial match):**
```
GET https://celestrak.org/NORAD/elements/gp.php?NAME=hubble&FORMAT=JSON
```

Both return an array of `sgp4::Elements`-compatible JSON. We take the first element.

### Code Changes

1. **Rename `iss.rs` → `satellite.rs`**
   - `IssTracker` → `SatelliteTracker`
   - Add `name: String` and `norad_id: u64` fields
   - `fetch_tle()` → `fetch_tle(query: &SatelliteQuery)`
   - `fallback_tle()` remains ISS-only (best default)
   - `ISS_ART` → `satellite_sprite()` method that returns ISS art for NORAD 25544, generic art otherwise

2. **Update `main.rs`**
   - Add `--satellite` and `--id` CLI flags
   - Parse into `SatelliteQuery` enum: `Name(String)`, `NoradId(u64)`, or `Default` (ISS)

3. **Update `app.rs`**
   - Replace all `IssTracker` → `SatelliteTracker`
   - Replace all `iss_tracker` → `satellite`
   - Pass satellite name to HUD

4. **Update `hud.rs`**
   - Accept satellite name as parameter
   - Display `{NAME} TRACKER` in header
   - Change "ISS Position" → "Satellite Position"

---

## Popular Satellites (Reference)

| Satellite | NORAD ID | Notes |
|-----------|----------|-------|
| ISS (ZARYA) | 25544 | Default |
| Hubble Space Telescope | 20580 | |
| Tiangong (CSS) | 48274 | Chinese Space Station |
| Starlink (various) | varies | Large constellation |
| NOAA 19 | 33591 | Weather satellite |
| GOES 16 | 41866 | Geostationary weather |
| GPS IIF-12 | 41019 | Navigation |

---

## Error Handling

- **No internet + no fallback:** Show error and exit gracefully
- **Name not found:** `"No satellite found matching '{name}'. Try a NORAD ID instead."`
- **Invalid NORAD ID:** `"No satellite found with NORAD ID {id}."`
- **Multiple matches:** Use first result, log name to stderr

---

## Success Criteria

- `orbital` still works exactly as before (ISS default)
- `orbital --id 20580` tracks Hubble
- `orbital --satellite "hubble"` tracks Hubble
- HUD shows correct satellite name
- Correct orbital sprite is displayed
- TLE fallback only works for ISS; other satellites require internet
