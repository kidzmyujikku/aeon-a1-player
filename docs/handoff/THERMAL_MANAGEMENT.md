# Thermal Management, Passive Cooling, Power Efficiency & Battery Safety — Proposal

> **Status:** Software-first design proposal. All temperature, power, and physical enclosure limits are provisional until verified against selected component datasheets and physical hardware bench tests. Never bypass kernel or hardware thermal/battery protections.

---

## 1. Design Philosophy & Ambient Reality

- **Fanless passive cooling only:** Prefer performance-per-watt and low sustained idle power over peak burst throughput.
- **Tropical commuting ambient constraint:** Typical commuting ambient temperatures in Indonesia (28–35 °C, and higher inside a bag or pocket) leave only ~7–14 °C of passive ΔT headroom below a 42 °C sustained skin-comfort target. At 40 °C ambient, a passive enclosure cannot remain at 38 °C.
- **Consequence for software:** Minimizing **sustained average watts** (screen-off audio, static reading, zero-wake idle, radio batching) is the primary thermal control lever — not just reactive throttling.

---

## 2. Provisional Thermal & Safety Targets (Subject to Datasheet Review)

| Zone | Idle (25 °C ref) | Typical Use | Sustained Max | Notes |
|---|---|---|---|---|
| **SoC Junction** | ≤ 50 °C | ≤ 65 °C | ≤ 80 °C | Kernel thermal governor remains authoritative |
| **External Surface** | ≤ 34 °C | ≤ 38 °C | ≤ 42 °C | Revise for contact duration, material, and ambient |
| **Li-Ion / LiPo Cell** | ≤ 35 °C | ≤ 40 °C | Per cell datasheet | Charge-inhibit strictly enforced by charger IC (JEITA) |

- **Hardware-first battery safety:** Over-voltage, under-voltage, over-current, short-circuit, and charge temperature cutoff (JEITA) MUST be enforced by independent hardware protection (PCM/BMS + charger IC with NTC thermistor), never by userspace software alone.
- **Passive thermal stack (concept only, not finalized CAD):**
  - Heat path: `SoC → electrically insulating thermal pad → copper/aluminum spreader → localized aluminum backplate → ambient air`.
  - **Battery isolation:** Physically separate battery cell from SoC heat path with an insulating air gap/barrier; protect cell from sharp edges, fasteners, and mechanical compression; preserve a non-metallic RF window for Wi-Fi/BT antennas.

---

## 3. Software Power Modes (V1 Foundation)

| Power Mode | Trigger | UI Repaint Rate | Background & Radio | CPU / Display Policy |
|---|---|---|---|---|
| **Active** | Touch / physical input | Event-driven (up to display vsync during scroll/drag; 1–2 Hz on Now Playing progress bar only) | Normal streaming/API calls; bounded caches | Normal brightness; balanced governor |
| **Reading / Static Idle** | No input for 3s on Reader, Manga, Launcher, or paused Player | **0 Hz** (repaint only on input, clock minute tick, or status change) | Coalesced housekeeping; Wi-Fi idle/sleep | Auto-dim after user timeout |
| **Screen-Off Audio** | Display blanked / Pocket Lock while Music plays | **0 Hz** (UI rendering completely suspended) | Audio decode/output + minimal track-end fetch only; UI timers paused | Backlight off; powersave/min-freq governor capable of glitch-free audio |
| **Battery Saver** | User toggle or Battery ≤ 20% | 0 Hz idle; 1 Hz max on Now Playing | Disable background downloads, manga 1-page prefetch, and non-essential sync | Cap brightness (e.g., ≤ 50%); prefer offline/cached tracks |
| **Thermal Throttle** | Thermal state `Warm` or `Hot` | 1 Hz max; no animations | Ordered workload shedding (see §4) | Step down brightness and CPU frequency cap |
| **Critical Shutdown** | Thermal `Critical` or Battery ≤ 3% | Modal countdown (10s) | Stop all network/disk writes → atomic flush (SQLite/positions/queue) → clean poweroff | Hardware/kernel trip remains final safety net |

### Current Code Gaps to Fix in V1 Implementation
1. [src/ui/mod.rs](../../src/ui/mod.rs) currently schedules a 250 ms (4 Hz) repaint whenever `playing || self.buffering` in embedded mode, even when Now Playing is not visible or the display is blanked. Change to **1 Hz only when Now Playing progress bar is visible and screen is on; 0 Hz otherwise**.
2. Gate desktop-only per-frame housekeeping (`tick_themes`, scrobble/server-queue/ratings polling) in embedded mode so idle wakeups drop near zero.
3. On-device WebKitGTK login spawns a heavy browser process; tear it down immediately after auth token capture and verify RSS/CPU returns to baseline.

---

## 4. Software Thermal State Machine & Workload Shedding

Hysteresis prevents oscillation (enter at upper threshold, exit only after dropping 5 °C below for ≥ 30s). Exact thresholds are configurable per board profile after hardware profiling:

| State | Provisional Entry (SoC / Battery) | Exit Hysteresis | Ordered Software Actions | UI / UX Feedback |
|---|---|---|---|---|
| **Normal** | SoC < 65 °C, Batt < 38 °C | — | Full V1 functionality | No thermal indicator (clean status bar) |
| **Warm** | SoC ≥ 65 °C or Batt ≥ 38 °C | < 60 °C / < 35 °C for 30s | 1. Disable manga lookahead pre-decode<br>2. Pause background downloads & cover prefetch<br>3. Cap UI progress refresh to 1 Hz | Subtle amber thermal icon in status bar |
| **Hot** | SoC ≥ 75 °C or Batt ≥ 42 °C | < 70 °C / < 39 °C for 60s | All `Warm` actions plus:<br>4. Cap display brightness ≤ 40%<br>5. Request conservative CPU freq ceiling (if permitted)<br>6. Pause heavy image decoding / WebKitGTK login; prioritize audio playback only if battery temp is safe | Amber banner in Quick Settings + non-blocking toast ("Device warm — background tasks paused") |
| **Critical** | SoC ≥ 85 °C or Batt ≥ 45 °C (or charger fault) | Requires cooldown | 7. Pause playback, flush all reading/queue/playback state atomically, display 10s thermal shutdown notice, initiate clean shutdown | Full-screen red safety modal + countdown |

### Battery & Charging UX States
- **Normal Charging:** Lightning badge + SoC % + estimated time if available.
- **Charge Paused (Too Hot / Too Cold):** Surfaced from Linux `power_supply` (`status=Not charging` + `health=Overheat` / `Cold`) — show clear amber status in Quick Settings ("Charging paused to protect battery") without ever attempting to override hardware cutoff.
- **Low Battery (≤ 15% / ≤ 5%):** Prompt Battery Saver at 15%; warn at 5%; atomic state flush + graceful shutdown at 3%.

---

## 5. Mockable Sensor & Power Abstraction (Software-First Testing)

Abstract all hardware telemetry behind a `SystemHealthProvider` trait before selecting any SBC:
- **Linux `sysfs` backend (real hardware):** Reads `/sys/class/thermal/thermal_zone*/temp`, `/sys/class/power_supply/*/capacity|status|health|temp`, `/sys/class/backlight/*`, and optional `cpufreq` policy. Polling interval: 5–10s while active, 30s while screen-off (or udev/netlink events where supported).
- **Mock backend (Desktop / QEMU):** Controlled via env var, CLI flag, or Dev/Simulator panel so every thermal tier (`Normal`/`Warm`/`Hot`/`Critical`), battery level, and charge-inhibit state can be tested deterministically in CI and QEMU before hardware exists.

---

## 6. Hardware Selection & Physical Validation Gates (Deferred to Roadmap Steps 6–7)

- **Hardware selection criteria:** Idle/typical/sustained power draw, performance per watt, GPU/EGL driver maturity (avoid software GL burn), suspend/resume reliability, SoC placement, battery/PMIC integration, size, and local cost. No SBC or RAM capacity is locked yet.
- **Mandatory validation sequence before routine pocket use:**
  1. **Open-bench profiling:** Measure ambient, SoC, battery, and surface temperatures, input watts, discharge rate, CPU frequencies, throttling, audio xruns, and UI latency across: idle (screen on/off), offline/streaming audio, music + manga, music + reader, charging while playing, and elevated ambient.
  2. **Enclosed bench test:** Repeat in prototype enclosure with pre-defined datasheet stop conditions.
  3. **Controlled pocket simulation:** Only after passing enclosed safety review. **Never charge or stress-test inside an actual pocket.**

