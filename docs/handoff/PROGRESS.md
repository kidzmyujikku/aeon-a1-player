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

## Current milestone (Roadmap Step 4 — Slices 1 & 2 Complete)
- **Specs & Prototype:** Reconciled `AGENTS.md`, `docs/aeon/phase-1.md`, `REQUIREMENTS.md`, `THERMAL_MANAGEMENT.md`, `DESIGN_SYSTEM.md`, `UI_UX_SPEC.md`, `ARCHITECTURE.md` (Option A modular single-process), and approved the monochromatic industrial HTML prototype.
- **Slice 1 Implemented (`src/aeon/`):** `theme.rs`, `dot_font.rs`, `health.rs`, `input.rs`, `storage.rs`, `chrome.rs`, `launcher.rs`, `mod.rs`, and 0-Hz idle / 1-Hz active repaint gate in `src/ui/mod.rs`.
- **Slice 2 Implemented (`src/aeon/osk.rs`, `src/aeon/music/`):**
  - Replaced legacy `src/ui/embedded.rs` with the Monochromatic Industrial Music module.
  - 3-tab browse bar (`Home · Search · Library`, no `Now` footer) + Persistent Mini-Player.
  - `music/home.rs` — Real `ytm-rs` `app.home` Mood Chips, 3×2 Speed Dial, Quick Picks (`PLAY ALL`), and horizontal Card carousels + Offline banner.
  - `osk.rs` & `music/mod.rs` — Compact 4-row touch OSK for Search + virtualized song results + 3-segment Library (`Local`, `Liked`, `Account`).
  - `music/player.rs` — Full-focus Now Playing (no footer, 1 Hz Signal Copper seek bar, 56 px inverted Play/Pause), Queue, and synced/plain Lyrics.
  - `music/login.rs` — Full on-device WebKitGTK sign-in with Offline & Thermal (`Hot`) gates and automatic WebView teardown.
  - Tightened repaint gate: Music `Home`, `Search`, and `Library` now stay at **0 Hz static idle**; 1 Hz runs only on `NowPlaying`/`Lyrics` while playing.
- **Verified checks (x86_64 Ubuntu 24.04 VM, `rustc 1.100.0`):**
  - `cargo clippy --locked --all-targets -- -D warnings` — **PASS** (0 warnings).
  - `cargo test --locked` — **PASS** (`2003 passed` before removing unused `aeon-player`, then `14/14 i18n::tests` + `6/6 aeon::*` passed cleanly after fix).
- **Verified QEMU ARM64 runtime snapshot (`ad42026`, 4 GiB VM, Weston pixman + `LIBGL_ALWAYS_SOFTWARE=1`, elapsed 04:11):**
  - `ytm-rs` (PID 1029): **RSS 231,624 kB (~226.2 MiB)**, **PSS 146,503 kB (~143.1 MiB)**, **Peak `VmHWM` 233,216 kB (~227.7 MiB)**, **SwapPss 0 kB**, **23 threads**, **15.6% lifetime avg CPU** (under QEMU TCG software GL).
  - System: `841 MiB` used / `3,066 MiB` available (`0 MiB` swap). RSS stayed within 1.5 MiB of peak over 4m11s.
- **Next:** Slice 3 — EPUB / TXT Reader (`src/aeon/reader/`).
