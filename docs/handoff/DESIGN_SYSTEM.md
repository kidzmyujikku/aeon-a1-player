# Design System — aeon A1 (Monochromatic Industrial)

> **Visual Identity:** Original monochromatic industrial aesthetic inspired by minimalist hardware-first interfaces (such as Nothing OS) without copying its brand, typography, or layout verbatim. Built around matte obsidian surfaces, hairline modular grids, custom 5×7 dot-matrix display headings, geometric 1.5px stroke iconography, generous negative space, and a single restrained **Signal Copper** accent tied to aeon A1's physical knurled rotary encoder.
>
> **Rendering Mandate:** Zero blur shaders, zero glassmorphism, zero glow shadows, zero continuous animations. Static screens repaint at **0 Hz**.

---

## 1. Color Tokens (Monochrome + Signal Copper)

| Token | Hex | Role | Contrast Check |
|---|---|---|---|
| `canvas` | `#0A0B0B` | Root matte obsidian background | Base |
| `surface` | `#131515` | Modular cards, nav bars, list containers | Clean step above `canvas` |
| `elevated` | `#1C1F1E` | Interactive buttons, active rows, sheets, inputs | Clear tactile state |
| `border` | `#2A2E2D` | 1px industrial hairlines, module dividers | Crisp structural grid |
| `border-strong` | `#3D4341` | Focused outline, active module frame | High visibility |
| `ink-primary` | `#F2F4F2` | Dot-matrix headings, primary titles, body text | 18.1:1 on `canvas` (AAA) |
| `ink-secondary` | `#9BA3A0` | Metadata, subtitles, secondary labels | 7.4:1 on `canvas`, 5.8:1 on `elevated` (AA+) |
| `ink-muted` | `#6A726F` | Disabled states, subtle dividers (non-body) | Decorative / inactive only |
| `invert-bg` | `#F2F4F2` | High-contrast monochrome primary pill / active tab fill | 18.1:1 with `#0A0B0B` |
| `invert-fg` | `#0A0B0B` | Text/icon on inverted monochrome pills | 18.1:1 (AAA) |
| `accent` | `#E07A47` | **Signal Copper** — restrained accent for active playback, progress bar, rotary focus, live recording/transfer dot | 6.5:1 on `canvas` (AA) |
| `warning` | `#E5A95C` | Thermal `Warm`/`Hot`, Charge Paused (JEITA), Low Battery | 9.8:1 on `canvas` (AAA) |
| `error` | `#E05A5A` | Thermal `Critical`, unsafe archive rejection, `Again` rating | 5.2:1 on `canvas` (AA) |
| `reader-warm-bg` | `#141311` | Optional warm matte reading surface for long sessions | 15.6:1 with `#EAE5D9` |

*Accent discipline:* At most 5–8% of any screen uses `accent` (`#E07A47`). Structure and hierarchy come from monochrome contrast, typography scale, and negative space.

---

## 2. Typography System

- **Display / Headings (Dot-Matrix):** Custom **5×7 geometric dot-matrix** glyph renderer (bitmap/circle-dot primitives in `egui`, zero heavy font runtime cost) used selectively for:
  - App wordmark (`AEON A1`), module titles (`MUSIC`, `READER`, `MANGA`, `RECALL`, `DICT`, `DROP`, `SETTINGS`), launcher clock (`10:15`), and key numeric readouts (`78%`, `48°C`).
  - Never used for long paragraphs, track lists, or reading copy.
- **UI Sans:** `Inter` (Regular 400, Medium 500, SemiBold 600) for scannable lists, buttons, and controls.
- **Technical Mono:** `JetBrains Mono` (tabular numerals) for timestamps, durations, page counts, card intervals, frequencies, and telemetry.
- **Japanese / CJK:** `Noto Sans CJK JP` (Regular weight subsetted for RAM efficiency) for song titles, EPUB reading, Recall cards, and Dictionary entries.
- **Minimum readable size:** `12 px` logical (never smaller for interactive or body metadata).

---

## 3. Iconography & Modular Grid

- **Minimalist Geometric Icons:** Custom 1.5px stroke monochrome vector icons (`16–20 px` optical box, sharp or 2px geometric joins, no filled clipart or emoji).
- **Responsive Portrait Grid:**
  - Baseline: `360 × 640` logical px (`16 px` outer margin, `10 px` module gutter, `4 px` spacing scale).
  - Compact adaptation (`320 × 480`): tightens cover art (`164 px`), reduces module card heights, and keeps all touch targets **≥ 44 × 44 logical px** (`56 × 56` for primary Play/Pause).
  - High-DPI (`480 × 800`, `720 × 1280`): scales cleanly via logical points with no letterbox canvas stretching.
- **Modular Cards:** `14 px` outer radius for primary modules, `8 px` for inner chips/rows, `999 px` for monochrome status pills and filter chips. Subtle `1px` hairline borders (`#2A2E2D`) define spatial rhythm without drop shadows.

---

## 4. Power-Aware Rendering Rules (ARM64 Passive Cooling)

- **0 Hz Static Idle:** Launcher, Music Browse/Search/Library, Reader, Manga, Recall, Dictionary, and Settings issue **0 repaints/sec** when idle.
- **1 Hz Cap:** Only active Now Playing progress bar, active Web Drop countdown, or Critical safety countdown ticks at 1 Hz (only when display is on).
- **Screen-Off Audio:** 0 Hz UI rendering; audio pipeline + physical controls remain active.
- **Bounded Caches:** Downscale cover art and manga pages on decode; disable lookahead pre-decode in `Warm`/`Hot` thermal tiers or Battery Saver.

For the complete screen inventory, navigation flows, and state matrix across all modules, see [UI_UX_SPEC.md](UI_UX_SPEC.md).


