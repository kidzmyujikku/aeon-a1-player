# Decision log

## Accepted
- **Product direction:** Music-first portable Linux pocket companion; V1 focuses on **Shell + Music (`ytm-rs`) + Reader/Manga + Power/Thermal foundation**. Recall (Anki-style spaced repetition) and optional extensions (dictionary, OCR, podcasts, notes, terminal) are staged for V1.1+ while keeping architectural slots open.
- **Software-first workflow:** Complete product requirements, thermal/power policies, and full UI/UX design before finalizing architecture, writing new implementation code, or selecting/purchasing hardware. Hardware RAM/SBC sizing will follow measured profiling.
- **Preserve Aeri foundation:** Keep existing `ytm-rs` playback engine, backend, and desktop regression baseline; defer QEMU audio tuning and real-device performance validation.
- **Full on-device Music sign-in (V1):** YouTube Music authentication must work directly on-device (no desktop-only sign-in fallback), using an on-demand WebKitGTK flow that tears down immediately after token capture to reclaim RAM and thermal headroom.
- **UI/UX prototype & visual identity:** Original monochromatic industrial aesthetic (matte obsidian `#0A0B0B`, hairline modular grids, custom 5×7 dot-matrix display headings, geometric 1.5px stroke icons, restrained Signal Copper `#E07A47` accent) inspired by hardware-first minimalism without copying any existing brand. Review and approve the unified clickable standalone HTML prototype covering all modules before modifying Rust UI code.
- **Architecture (V1):** Option A — modular single-process Rust (`src/aeon/`) with strict trait boundaries (`SystemHealthProvider`, `InputAction`, SQLite `aeon.db`), zero heavy new crates (reusing locked `rusqlite`, `zip`, `roxmltree`, `image`, `tokio`, `wry`), explicit cache eviction on module switch, and 0-Hz static idle / 1-Hz active repaint gating.
- **Physical identity:** Visibly DIY aesthetic with removable fasteners and selective transparency; avoid pretending off-the-shelf wiring looks like a custom PCB.

## Proposed / pending
- **Reader/Manga V1 format bounds:** EPUB + TXT + CBZ/image folders as V1 baseline; PDF and CBR (RAR) evaluation/deferral based on memory/CPU/licensing footprint.
- **Physical control mapping & pocket lock:** Default rotary encoder + press and 3 side button context mappings across Music, Reader, Manga, and Screen-Off states (proposed in `REQUIREMENTS.md` and `UI_UX_SPEC.md`, awaiting review).
- **Thermal & power policy thresholds:** Proposed software thermal tiers (`Normal`/`Warm`/`Hot`/`Critical`), workload-shedding order, and 0-Hz idle repaint rules (proposed in `THERMAL_MANAGEMENT.md`, awaiting review; physical limits require hardware validation).
- **UI design tokens & CJK font strategy:** Contrast-verified palette adjustments and Japanese font subsetting/fallback strategy (proposed in `DESIGN_SYSTEM.md`, awaiting review).
- **V1.1+ Recall & extensions:** Anki scheduling/import/sync semantics, offline music lawful sources, Japanese dictionary, OCR, and utilities.
- **Hardware (paused until profiling):** RAM, SBC, display resolution/panel, DAC, battery cell/charger, fanless thermal stack, mechanical dimensions, and local sourcing. PowerVR (A733) and Mali GPU Linux/EGL client acceleration remain unverified.
