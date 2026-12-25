# aeon A1 — Phase 1: Embedded UI (Historical Baseline)

> **Status: historical baseline (superseded by `docs/handoff/`).** Preserved for provenance and Phase 0/1.2 context. Active product requirements, UI/UX design, thermal/power policies, and the revised roadmap live in [docs/handoff/README.md](../handoff/README.md).

## Product

aeon A1 is a DIY Linux-based pocket companion with music as the primary function. The initial target is an ARM64 SBC with 2 GB RAM, a 4-inch portrait display (320 × 480 pixels, provisional until the display is selected), capacitive touch, physical playback controls, and a rotary encoder. Local audio and an ebook/manga reader are intended later. The initial player is based on the GPL-3.0-only Aeri (ytm-rs) fork; retain the upstream license and attribution.

## Phase 0 evidence and boundaries

The user validated a Debian 13 ARM64 guest in QEMU TCG with an emulated four-core Cortex-A53 and 2 GB RAM. Aeri 0.5.0 compiled, launched, loaded its interface, and the user reported streaming playback working with stuttering. Reported release build: 57 MB binary, about three hours in the emulated environment. Total guest memory in one playback sample: about 329 MiB, no active swap usage. The desktop software-rendering path consumed substantial CPU.

Rendering isolation reduced Aeri CPU substantially, yet audio stutter persisted. Local MP3 playback in MPV showed timing anomalies even without Aeri; both DirectSound and SDL configurations exhibited this behavior. VirtIO Sound stalled in the tested configuration. This supports, but does not prove, a simulation/audio-subsystem contribution. Native SBC CPU/GPU performance, touchscreen/display drivers, power, thermal behavior, DAC support, and playback quality are unvalidated. Phase 0 is a conditional functional pass only. The exact local checkout SHA should be recorded before comparing results with this fork.

## Phase 1 milestones

| ID | Deliverable | Exit criteria | Status |
|---|---|---|---|
| 1.1 | Repository and architecture audit | Pin baseline; map backend, audio, UI and app lifecycle | In progress |
| 1.2 | Embedded mode | Opt-in viewport and separate shell; desktop continues to launch | Implemented; build and runtime validation pending |
| 1.3 | Design system and navigation | Portrait layouts, consistent touch targets, static palette, navigation without desktop sidebar | Planned |
| 1.4 | Now Playing | Existing state drives track metadata, artwork, elapsed time, play/pause, seek, previous/next; handle empty and error states | Planned |
| 1.5 | Browse and search | Search input, results, library, queue, loading, empty and failure states; use existing application commands | Planned |
| 1.6 | Input abstraction | Touch, keyboard simulator, and button/rotary action mapping without board-specific GPIO in the UI | Planned |
| 1.7 | Branding and packaging | aeon name, original assets, isolated profile/app ID as appropriate; retain attribution; prevent upstream update from replacing the fork | Planned |
| 1.8 | Optimization and regression | Record resource usage and responsiveness; validate idle and playback-visible UI; run automated and manual checks | Planned |

Out of scope for Phase 1: redesigning streaming or decoding, integrating a real DAC or GPIO board, manufacturing the enclosure, implementing an ebook/manga reader, and treating QEMU playback timing as a native-device acceptance test.

## Architecture

```text
Embedded UI (proposed src/ui/embedded/)
       | UI actions / state snapshots
Existing App state + logic lifecycle (src/ui/mod.rs)
       |                       |
Backend Req / Resp             AudioHandle / AudioCmd / AudioStatus
(src/backend.rs)               (src/audio.rs)
       |                       |
Existing client modules        Rodio -> CPAL -> ALSA on Linux
```

The actual code already constructs independent audio and backend handles in src/main.rs, then passes handles/channels to ui::App::new. The backend accepts typed requests and returns responses; the audio engine owns the output device and exposes commands/status. Keep these contracts, including ordering and generation guards. The existing App's logic callback performs housekeeping and event processing; an embedded paint path must not unintentionally skip it.

- src/main.rs: select opt-in embedded viewport (proposed AEON_EMBEDDED=1), preserve desktop behavior by default.
- src/ui/mod.rs: integrate embedded rendering without duplicating backend requests, queue state, or playback logic.
- src/ui/embedded/: proposed module for layout, navigation, components, and input action mapping.
- src/ui/shell.rs, src/ui/pages.rs, src/ui/nowplaying.rs: desktop UI and sources of reusable widgets; avoid editing desktop paths unless a shared change is necessary.
- src/ui/playback.rs and src/ui/queue.rs: reuse existing application actions.
- src/backend.rs, src/audio.rs, src/ytm.rs, src/ytmapi.rs: retain existing interfaces in initial milestones.

The desktop defaults in the fork baseline are 1200 × 780 points with a 760 × 480 minimum. A new portrait mode must explicitly handle sizing and scale rather than merely shrinking the desktop UI. Start with windowed preview at 320 × 480 logical points when scale is 1; validate true physical resolution on hardware later. Use a separate development profile where needed (the upstream YTM_DATA_DIR hook exists); do not expose or migrate personal account data without deliberate handling.

## Design direction

Original, minimal device-oriented design: dark matte surfaces, legible type, restrained accent, no glass or animated background by default. Primary navigation: Music, Library, Reader (future / clearly unavailable until implemented), Settings. Prioritize a touch-friendly Now Playing screen with square album art, transport controls, and a readable progress bar. Ensure no clipping at target size. Use a minimum 44 logical-point touch target when scale is 1 and adapt for actual touchscreen density. Avoid unnecessary animation and decorative copy. Never copy a proprietary player UI pixel-for-pixel.

## Development and verification

1. Record local HEAD and git status, then work on feat/embedded-ui; preserve main as the upstream baseline.
2. For incremental changes, use cargo check --locked first. Keep existing Cargo target cache instead of deleting it; QEMU builds are expensive.
3. Before opening a PR, follow CONTRIBUTING.md: cargo clippy --locked --all-targets -- -D warnings and cargo test --locked; run the app and record what was checked. A build is not a functional test.
4. Test both desktop and embedded launch. Preview portrait layout at scale 1, touch-equivalent pointer interaction, empty/error states, keyboard focus, and controls with mock or user-authorized local media. Do not fetch test recordings from unapproved sources or commit private account info.
5. Record idle/active memory and CPU separately; distinguish QEMU artifact from native performance. The native acceptance phase must validate reliable playback, display/touch, thermal/power behavior, physical input and DAC support.

## First implementation task (1.2)

Add opt-in embedded mode and a lightweight portrait shell in a focused change. Keep desktop startup and backend intact. Validate geometry, navigation, and empty player state first. Do not claim playback wiring or hardware integration until implemented and tested.

## Embedded mode preview

The first implementation is intentionally opt-in. Launch the existing binary without AEON_EMBEDDED for desktop sign-in and settings. Close it before starting the portrait mode (the app retains its existing single-instance handling). Launch with `AEON_EMBEDDED=1` to preview the 320 × 480 logical-point canvas. The shell scales down to fit a smaller available area; confirm true pixels and touch density on the device.

The first shell has a near-black matte palette, muted sage accent, and three working-intent views: Now Playing, song search, and queue. It reuses application actions and the existing artwork loader. It exposes tap-to-seek and transport buttons. Search uses a normal text field (a physical keyboard is usable for preview; the embedded on-screen input is not yet implemented), and currently shows song results only. Account setup and advanced settings still use desktop mode. Reader and Library are future milestones, not inert buttons in this build. The embedded paint path does not render the desktop shell, animated background, or glass. List rendering is limited to visible rows. It suppresses the desktop window fit behavior and upstream updater tick in embedded mode. Desktop mode remains the regression baseline.

ARM64 preview of commit 9359405 was reported running on Debian in QEMU using a final-crate opt-level=0 workaround for an internal compiler crash. The screenshot confirmed the embedded player renders; the desktop mini-player's minimum-window policy expanded the window to 760 × 480, and the Weston desktop panel clipped the bottom. Severe ALSA output glitches were logged. Native hardware playback is not validated. The optimized build, complete navigation, empty states, and performance validation remain pending.

The follow-up disables the desktop mini-player resize lifecycle in embedded mode and adds an optional `AEON_KIOSK=1` fullscreen preview. Leave it unset for an ordinary portrait window on a larger monitor. On a 640 × 480 virtual output, kiosk mode removes the desktop panel and centers the portrait canvas. For an audio diagnostic only, `AEON_AUDIO_BUFFER_FRAMES=16384` in embedded mode requests a larger CPAL buffer (about 372 ms at 44.1 kHz); the output device can reject it or fall back, so inspect the selected buffer in the log. Omit it to restore normal audio negotiation. Buffering trades responsiveness for tolerance of scheduling delays, and does not fix incorrect virtual audio clocks or establish hardware performance. Follow-up build/runtime verification remains pending.
