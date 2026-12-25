# Engineering progress & verified state

## Verified repository snapshot (2026-12-25)
- **Branch:** `feat/embedded-ui` (clean working tree reconciled from `origin/feat/embedded-ui` at `59f599d`).
- **Upstream baseline:** Aeri 0.5.0 (`562ed8d36d6ce3f2e37c573fa3880146b21547c6`).
- **Embedded commits verified in source:**
  - `6a87d9c` — initial `docs/aeon/phase-1.md` and `AGENTS.md` fork notes.
  - `9359405` — portrait embedded shell (`src/ui/embedded.rs`, `src/main.rs`, `src/ui/mod.rs`, `locales/en-US/player.ftl`).
  - `6b93f00` — disabled desktop mini-player resize in embedded mode, added `AEON_KIOSK=1`, added `AEON_AUDIO_BUFFER_FRAMES` (`1024..=65536`) diagnostic in `src/audio.rs`.
  - `c1b10c8..59f599d` — handoff documentation suite under `docs/handoff/`.
- **Code audit findings:**
  - `src/ui/embedded.rs` currently uses a fixed `320 × 480` letterboxed `Canvas::fit` with 3 views (`Now`, `Search`, `Queue`) and 7 localized strings.
  - `src/ui/mod.rs` caps embedded playback repainting at 250 ms (4 Hz) whenever `playing || self.buffering` (needs screen-off / non-NowPlaying 0-Hz gating in V1).
  - Desktop regression baseline remains intact; Reader, Manga, Launcher, Quick Settings, on-device Login, Library, Downloads, Lyrics, and Thermal/Power services are not yet implemented.
- **CI / tests:** `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` have **not** been run in this phase (docs/design-only phase; no Rust code modified).

## Historical QEMU measurements (from Phase 0 / 1.2)
- Original ARM64 release build in QEMU TCG succeeded in 180m55s (57 MB ELF, no missing shared libs).
- Rust compiler ICE at `opt-level=3` and SIGSEGV at `opt-level=1` in QEMU; `opt-level=0` workaround succeeded (not a production build requirement).
- Embedded memory snapshot (approx. 35s window, not soak evidence): idle RSS 222,748 kB (~217.5 MiB), PSS 212,001 kB; playback RSS 222,592 kB, PSS 211,846 kB; peak 231,884 kB (~226.5 MiB); system used 392 → 398 MiB, swap 8 MiB.
- QEMU audio stutter and intermittent speed-up (~13.5–13.7s for 15s MP3) also reproduced in MPV local MP3; VirtIO sound stalled; Intel HDA had 90–100 xruns/10s. Root cause unproven; real hardware audio validation deferred.

## Current milestone (Roadmap Step 4 — Slice 1 Complete)
- **Specs & Prototype:** Reconciled `AGENTS.md`, `docs/aeon/phase-1.md`, `REQUIREMENTS.md`, `THERMAL_MANAGEMENT.md`, `DESIGN_SYSTEM.md`, `UI_UX_SPEC.md`, `ARCHITECTURE.md` (Option A modular single-process), and approved the monochromatic industrial HTML prototype.
- **Slice 1 Implemented (`src/aeon/`):**
  - `src/aeon/theme.rs` — Monochromatic Industrial tokens (`#0A0B0B`..`#E07A47` Signal Copper) and `360 × 640` baseline (`320 × 480` min).
  - `src/aeon/dot_font.rs` — Lightweight 5×7 circular dot-matrix heading painter.
  - `src/aeon/health.rs` — `SystemHealthProvider` (`SysfsHealthProvider` on Linux + `MockHealthProvider` via `AEON_MOCK_HEALTH`) and hysteresis `ThermalPolicyEngine`.
  - `src/aeon/input.rs` — `InputAction` rotary/side-button abstraction, keyboard simulator, and Pocket Lock filter.
  - `src/aeon/storage.rs` — Bundled SQLite `aeon.db` (WAL mode, migrations, atomic `flush()` on module switch, exit, and critical shutdown).
  - `src/aeon/{chrome,launcher,mod}.rs` — Status Bar, Quick Settings sheet, Persistent Mini-Player, Modular Bento Launcher, Pocket Lock / Screen-Off overlay, Critical thermal/battery safety modal, and 0-Hz static idle / 1-Hz active repaint gate in `src/ui/mod.rs`.
- **Verified checks (x86_64 Ubuntu 24.04 VM, `rustc 1.100.0`):**
  - `cargo clippy --locked --all-targets -- -D warnings` — **PASS** (0 warnings).
  - `cargo test --locked -- --test-threads=4` — **PASS** (`2006 passed; 0 failed; 53 ignored`, including all new `aeon::*` unit tests).
  - Interactive GUI smoke test — **pending** (this VM is headless; verify visually on Wayland/X11 or QEMU Weston).
- **Next:** Slice 2 — Music (`ytm-rs`) industrial UI (3-tab browse with YTM Home shelves, Search + OSK, Library, full-focus Now Playing without footer, Queue, Lyrics, and on-device WebKitGTK Login thermal/teardown guard).
