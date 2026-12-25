# Architecture Specification — aeon A1 (Proposal for Approval)

> **Status:** Software-first architecture proposal (Roadmap Step 3). Grounded in the verified `ytm-rs` 0.5.0 codebase (`feat/embedded-ui`). No Rust implementation code or hardware lock will begin until approved.

---

## 1. Process Model: Option A vs. Option B

### Recommendation for V1: **Option A — Modular Single-Process Rust with Strict Trait Boundaries**

| Criterion | Option A: Modular Single-Process (Recommended V1) | Option B: Shell + Music Daemon IPC |
|---|---|---|
| **RAM Footprint (512 MiB–2 GiB target)** | **Optimal:** One `egui`/`eframe` GL/Wayland context, one `tokio` runtime, one `rusqlite` pool (~220 MiB baseline observed in QEMU). | **Heavy:** Second process duplicates runtime/audio/IPC overhead (+40–100 MiB) and complicates Wayland surface switching. |
| **Audio Continuity** | Already isolated: `AudioHandle` (`rodio`/CPAL) and `Backend` (`tokio`) already run on independent threads decoupled from UI rendering (`src/main.rs`). | Process-isolated, but requires custom Unix socket/D-Bus audio/queue state mirroring. |
| **Failure Isolation** | `Cargo.toml` already sets `panic = "unwind"`; untrusted EPUB/CBZ parsing runs in isolated worker tasks with `catch_unwind` + strict size/path guards. | Strongest OS-level crash isolation. |
| **Integration Velocity** | Direct reuse of `App` state, `Action`, `app.home`, `app.queue`, `app.search`, `src/login.rs` with zero protocol serialization layer. | High boilerplate before first end-to-end profiling. |

**Migration escape hatch:** All domain modules (`reader`, `manga`, `drop`, `health`, and V1.1 `recall`, `dict`) depend only on narrow Rust traits, never on `ytm-rs` internals. If Roadmap Step 5 memory/soak profiling reveals a concrete stability or OOM-eviction need for process separation, `MusicPort` can be split across a Unix socket later without rewriting the UI or domain layers.

---

## 2. Zero-Bloat Crate Reuse (Verified Against `Cargo.toml`)

Nearly every V1 requirement is already satisfied by crates locked in `Cargo.lock` — **no heavy new dependencies**:

| aeon A1 Capability | Existing Locked Crate in `Cargo.toml` | Usage |
|---|---|---|
| **UI & Rendering** | `egui` 0.37, `eframe` 0.37 | Monochromatic industrial UI, custom 5×7 dot-matrix vector painter, 1.5px geometric SVG/path icons |
| **Music Engine** | `rodio`, `symphonia`, `reqwest`, `wry`/`tao` | Unchanged `ytm-rs` streaming, local playback, lyrics, and on-demand WebKitGTK login |
| **Local Persistence** | `rusqlite` 0.44 (`bundled`) | `aeon.db` (reading positions, bookmarks, manga progress, settings; V1.1 Recall SRS & JMdict) |
| **EPUB & CBZ Archives** | `zip` 9.8 (`deflate-flate2-zlib-rs`), `roxmltree` 0.21 | EPUB OPF/NCX/XHTML parsing + CBZ archive reading with zip-slip validation |
| **Manga Image Decode** | `image` 0.25 (`jpeg`, `png`, `webp`) | Bounded decode + downscale to display dimensions before GPU texture upload |
| **iOS Web Drop Server** | `tokio` 1.53 (`net`, `io-util`, `time`) | Minimal ~200-line ephemeral HTTP/1.1 multipart upload handler (0 dependencies, 0 mW when closed) |
| **Localization** | `fluent-templates` (`tr!`) | All user-visible American English strings in `locales/en-US/` |

*Only potential tiny addition:* a minimal pure-Rust QR matrix encoder (or ~150-line inline QR Version 2/3 encoder for `http://<lan-ip>:8080`) for iOS Web Drop — zero runtime overhead.

---

## 3. Proposed Module Tree (`src/aeon/`)

Keep desktop `ytm-rs` (`src/ui/shell.rs`, `src/ui/pages.rs`, `src/ui/nowplaying.rs`) untouched as the regression baseline. Replace the prototype `src/ui/embedded.rs` with a clean modular tree:

```text
src/
├── main.rs                  # Opt-in AEON_EMBEDDED=1 / AEON_KIOSK=1 / AEON_MOCK_HEALTH
├── ui/mod.rs                # 0-Hz idle / 1-Hz active repaint gate + delegates to aeon::show()
└── aeon/
    ├── mod.rs               # AeonShell root state, active module router, cache eviction
    ├── theme.rs             # Monochromatic Industrial tokens (#0A0B0B..#E07A47)
    ├── dot_font.rs          # Custom 5×7 circle dot-matrix painter (zero external font)
    ├── icons.rs             # Minimalist 1.5px geometric vector icons
    ├── osk.rs               # Compact 4-row touch On-Screen Keyboard
    ├── input.rs             # InputAction enum, keyboard simulator, Pocket Lock filter
    ├── health.rs            # SystemHealthProvider trait (Linux sysfs + Mock) & ThermalPolicyEngine
    ├── storage.rs           # SQLite (aeon.db) migrations, WAL atomic flush, media paths
    ├── chrome.rs            # Status Bar, Quick Settings sheet, Mini-Player, Critical modal
    ├── launcher.rs          # Modular Bento Launcher (dot-matrix clock, Music hero, app grid)
    ├── music/
    │   ├── mod.rs           # 3-tab browse shell (Home · Search · Library) + Now Playing (no footer)
    │   ├── home.rs          # Mood Chips, Speed Dial 3×2, Quick Picks (Play all), Mixed for You
    │   ├── player.rs        # Full-focus Now Playing (1 Hz), Queue, Lyrics
    │   └── login.rs         # Full on-device WebKitGTK pre-flight, thermal gate, teardown guard
    ├── reader/
    │   ├── mod.rs           # Library + distraction-free Reading Canvas + tap-center HUD
    │   └── epub.rs          # Safe ZIP/roxmltree EPUB + TXT paginator (UTF-8 / CJK ready)
    ├── manga/
    │   ├── mod.rs           # Series Grid, Chapter List, RTL/LTR Page Canvas + Zoom + HUD
    │   └── archive.rs       # Safe CBZ/folder loader, bounded decode, thermal-aware 1-page prefetch
    ├── drop.rs              # On-demand iOS Web Drop HTTP server (QR + 4-digit PIN + auto-stop)
    └── settings.rs          # Unified Settings views (Power/Thermal, Network, Audio, Storage, About)
    # V1.1 slots (same trait pattern, wired into Launcher when implemented):
    # ├── recall/            # Anki .apkg SQLite importer + SM-2/FSRS scheduler + Review UI
    # └── dict/              # Offline JMdict/Kanjidic SQLite search + Capture-to-Recall
```

---

## 4. Core Architectural Contracts

### 4.1 Power-Aware Repaint & Housekeeping Gate (`src/ui/mod.rs`)
- **0 Hz Static Idle:** In embedded mode, schedule **no** periodic repaint (`request_repaint_after` omitted) on Launcher, Music Home/Search/Library, Reader, Manga, Settings, and Paused Player.
- **1 Hz Cap:** Schedule `Duration::from_secs(1)` **only** when:
  1. Display is on and `Now Playing` or `Lyrics` is active while playing/buffering, OR
  2. `iOS Drop` server is active (countdown), OR
  3. `Critical` shutdown countdown is active.
- **Screen-Off / Pocket Lock:** Drop UI repainting to **0 Hz** immediately; suspend cover/page decoding while keeping `AudioHandle` + `InputAction` active.
- **Coalesced Housekeeping:** Skip desktop-only per-frame ticks (`tick_themes`, `tick_updates`, desktop window-fit) in embedded mode.

### 4.2 Thermal & Battery Service (`src/aeon/health.rs`)
```rust
pub enum ThermalTier { Normal, Warm, Hot, Critical }

pub struct HealthSnapshot {
    pub soc_temp_c: Option<f32>,
    pub batt_temp_c: Option<f32>,
    pub batt_percent: Option<u8>,
    pub charging: bool,
    pub charge_inhibited: bool, // Hardware/JEITA cutoff surfaced from sysfs
    pub tier: ThermalTier,
}

pub trait SystemHealthProvider: Send + Sync {
    fn poll(&mut self) -> HealthSnapshot;
    fn set_brightness_cap(&mut self, max_pct: u8);
}
```
- **Linux `sysfs` implementation:** Reads `/sys/class/thermal/thermal_zone*/temp` and `/sys/class/power_supply/*/{capacity,status,health,temp}` on a 5–10s background timer (30s when screen-off). Never overrides kernel thermal governors or hardware charger IC protections.
- **Mock implementation:** Driven by `AEON_MOCK_HEALTH` env var or in-app developer toggle so `Normal` → `Warm` → `Hot` → `Critical`, `Charge Paused`, and `Low Battery` are deterministic in unit tests and QEMU.
- **Workload Shedding Flags:** `ThermalPolicyEngine` computes hysteresis transitions (5 °C / 30–60s cooldown) and exposes read-only policy flags (`allow_manga_prefetch`, `allow_bg_downloads`, `allow_heavy_modal`, `brightness_cap_pct`, `must_shutdown`) consumed by every module.

### 4.3 Input Abstraction & Pocket Lock (`src/aeon/input.rs`)
- All physical inputs normalize into `enum InputAction { RotaryCw, RotaryCcw, RotaryPress, Side1, Side2, Side3Short, Side3Long }`.
- Desktop/QEMU keyboard bindings simulate hardware controls (`[`/`]` rotary, `Enter` press, `Left`/`Right` side 1/2, `Esc` side 3 short, `L` side 3 long). Future Linux `evdev`/GPIO adapter plugs into the same channel with zero UI changes.
- When `pocket_lock` is active, pointer/touch events are dropped before reaching `egui` widgets; only `InputAction` playback controls and `Side3Long` unlock pass through.

### 4.4 Full On-Device WebKitGTK Login Lifecycle (`src/aeon/music/login.rs`)
- Reuses `src/login.rs` (`wry`/`tao`), gated by `Offline == false` and `ThermalTier < Hot`.
- Launches in a portrait-sized modal/window with OSK focus support; on cookie/token capture (or user cancel), explicitly drops the WebView/window handle and logs RSS before/after to verify memory reclamation.

### 4.5 Storage, Caching & Archive Security (`src/aeon/storage.rs`)
- **Database:** Single SQLite file (`$AEON_DATA_DIR/aeon.db`, WAL mode, schema version table with forward migrations):
  - `books(id, path, title, author, fmt, spine_idx, char_offset, total_pages, updated_at)`
  - `bookmarks(id, book_id, spine_idx, char_offset, note, created_at)`
  - `manga_progress(id, series_path, chapter_name, page_idx, total_pages, rtl, updated_at)`
  - `kv_settings(key PRIMARY KEY, value)`
  - *(V1.1 tables: `recall_decks`, `recall_cards`, `recall_revlog`; separate read-only `jmdict.db`)*
- **Atomic Flush:** `storage.flush_all()` runs on module switch, app exit, and `Critical` thermal/battery shutdown before power-off.
- **Bounded Memory Caches:**
  - Cover thumbnail LRU: max 48 decoded textures (~128×128 px).
  - Manga page cache: current page + optional 1-page lookahead (disabled when `Warm`/`Hot` or `Battery Saver`), max decoded dimension 1440 px on long edge, evicted immediately when leaving Manga.
- **Archive & Drop Safety:** Reject `..`/absolute paths (zip-slip), enforce allowlisted extensions (`.epub`, `.txt`, `.cbz`, `.mp3`, `.flac`, `.opus`, `.m4a`, `.wav`), max entry count (2,000), max single-image decompressed size (24 MiB), and atomic write-to-`.tmp`-then-rename.

---

## 5. Planned Incremental Implementation Slices (Roadmap Step 4 — Gated on Approval)

Once this architecture is approved, implementation will proceed in small, testable commits on `feat/embedded-ui` (running `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` after each slice):

1. **Slice 1 — Core Shell, Theme & Power Gate:** `src/aeon/{theme,dot_font,icons,input,health,storage,chrome,launcher}.rs` + fix `src/ui/mod.rs` 0-Hz idle / 1-Hz active repaint gating.
2. **Slice 2 — Music (`ytm-rs`) Industrial UI:** 3-tab browse (`Home` with Mood Chips/Speed Dial/Quick Picks/Mixes, `Search` + OSK, `Library`), full-focus `Now Playing` (no footer), `Queue`, `Lyrics`, and on-device WebKitGTK `Login` thermal/teardown guard.
3. **Slice 3 — Reader (EPUB / TXT):** Safe EPUB/TXT loader, SQLite persistence, Library + Reading Canvas + tap-center HUD + Typography `Aa`.
4. **Slice 4 — Manga (CBZ / Folders):** Safe CBZ/folder loader with bounded decode, Series/Chapter views, RTL/LTR Page Canvas + Zoom + thermal-aware prefetch.
5. **Slice 5 — iOS Web Drop & Settings:** Ephemeral `tokio` HTTP drop server (QR + 4-digit PIN + auto-stop + validation) + unified Settings + mock thermal/battery integration tests.
6. **Slice 6 — Roadmap Step 5 Profiling:** Measure RSS/PSS, peak memory, CPU wakeups, and soak stability across 512 MiB / 1 GiB / 2 GiB / 4 GiB before any hardware selection.

