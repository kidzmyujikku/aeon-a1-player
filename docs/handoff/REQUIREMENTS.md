# Product Requirements — aeon A1 (Draft for Approval)

## 1. Release Phasing

| Module / Capability | V1 (Core — Current Focus) | V1.1 (Planned Next) | Deferred / Optional |
|---|---|---|---|
| **Shell** | Launcher, status bar, Quick Settings, persistent mini-player, app switching, Pocket Lock, OSK | Recall launcher slot activation | Custom themes / plugins |
| **Music (`ytm-rs`)** | Full on-device YouTube Music login, Home/Browse, Search, Library, Now Playing, Queue, Lyrics, Local files & lawful offline downloads | Audio EQ presets, Bluetooth device manager | Podcasts, audiobooks, Listen Together / Cast |
| **Reader** | EPUB + TXT library, import, reading view, TOC, bookmarks, font/spacing/margin settings, auto-resume | Japanese vertical text (`tategaki`) & `furigana` refinement, PDF (if memory/CPU budget allows) | Dictionary lookup (JMdict/Kanjidic), notes |
| **Manga** | CBZ + image folder library, series/chapter list, RTL/LTR page reader, fit-width/fit-height/zoom, auto-resume | CBR (RAR) evaluation (licensing & memory check) | Panel-guided reading, OCR |
| **Recall (Anki)** | *Reserved slot in architecture & launcher (inactive in V1)* | `.apkg` import, local SM-2/FSRS review, offline rating persistence | AnkiWeb cloud sync, flashcard capture from lyrics/reader |
| **Settings & Power** | Network/Offline toggle, Audio output & volume, Display brightness, Storage/cache limits, Battery & Thermal status, Input mapping, About | Hardware calibration (real DAC/GPIO/display) | Terminal/SSH utility, focus timer |

Explicit non-goals: social media feeds, web browser, messaging, or smartphone replacement. Local AI and OCR are never hardware sizing requirements.

---

## 2. V1 Functional Requirements

### 2.1 Shell & Lifecycle
- **Cold boot to Launcher:** Boot directly into the aeon Shell launcher with immediate access to Music, Reader, Manga, and Settings (plus a clearly marked "Coming in V1.1" or hidden slot for Recall).
- **Persistent Music playback:** Audio playback must continue uninterrupted across foreground app switches (e.g., Music → Manga → Reader → Settings) and during screen-off / Pocket Lock (hardware validation pending).
- **Status bar & Quick Settings:** Persistent compact top status bar showing time, Wi-Fi/Offline state, battery percentage + charging/inhibit indicator, thermal warning badge (only when `Warm` or above), and Pocket Lock state. Pull-down or tap-top opens Quick Settings (Brightness, Volume, Offline/Airplane toggle, Battery Saver, Pocket Lock, Thermal/Power readout).
- **On-Screen Keyboard (OSK):** Touch-first compact portrait OSK for Search, Wi-Fi passphrase, and on-device Login. Supports Latin + basic symbol layers in V1; Japanese IME/Kana input is evaluated for V1.1.

### 2.2 Music (`ytm-rs` Foundation)
- **Full on-device authentication:** Users must be able to sign in to YouTube Music directly on the device via an on-demand embedded WebKitGTK login view with touch/OSK support.
  - **Lifecycle constraint:** The WebKitGTK login view must be spawned strictly on demand and torn down immediately after session/cookie capture so it does not hold RAM or burn idle CPU/heat during normal playback.
  - **Recovery:** Handle expired sessions, captive portals, and offline launch gracefully (never trap the user on a blocking login wall when local/downloaded music is available).
- **Core views:** Home/Quick Picks, Search (songs, albums, artists, playlists), Library (saved playlists, liked songs, albums, **Local Files / Downloads**), Now Playing (artwork, title/artist, tap-to-seek, transport, like/shuffle/repeat, lyrics toggle, audio output badge), Queue (reorder/jump/clear), and Lyrics (synced/plain with low-frequency update).
- **Offline & local playback:** Preserve existing `ytm-rs` local-source and cache/download capabilities; verify lawful offline sources and clearly distinguish cached/local tracks from stream-only tracks when offline.

### 2.3 Reader (Books)
- **Formats (V1):** EPUB 2/3 (reflowable XHTML/CSS) and plain UTF-8 TXT. PDF is deferred to V1.1 pending memory/CPU profiling on 512 MiB–2 GiB targets.
- **Library & import:** Scan local books directory (and USB/SD mount when available); display cover/title/author/progress bar; filter by Recent / Unread / Finished.
- **Reading experience:** Paginated tap/button navigation (no continuous janky scroll), chapter TOC drawer, bookmarks, adjustable font size, line height, margins, and warm/matte dark reading presets.
- **Japanese text readiness:** Render UTF-8 Japanese cleanly with readable CJK fallback glyphs; design pagination state so vertical writing (`tategaki`) and ruby (`furigana`) can be enabled cleanly without breaking saved positions.
- **Persistence:** Atomically save reading position (spine index + character/CFI offset) on page turn (debounced) and on app switch/shutdown.

### 2.4 Manga
- **Formats (V1):** CBZ (ZIP of PNG/JPEG/WebP) and local image folders. CBR (RAR) is deferred pending licensing and memory evaluation.
- **Library & hierarchy:** Series grid/list → Chapter list with read/unread indicators and resume badge.
- **Reading experience:** Default **RTL (right-to-left)** page direction with per-series LTR toggle; Fit-to-Screen, Fit-Width, and double-tap/pinch zoom with pan; optional 1-page lookahead pre-decode (automatically disabled under low memory or `Warm`/`Hot` thermal states).
- **Archive & image safety bounds:** Reject zip-slip (`..`/absolute) archive paths, enforce max entry count, max decompressed single-image byte size, and max decoded pixel dimensions (downscale on decode to display-appropriate bounds) to prevent OOM crashes.

### 2.5 Physical Controls & Pocket Lock (Proposed Default Mapping)

| Input | Music (Now Playing) | Music (Lists) | Reader / Manga | Screen-Off / Pocket Lock |
|---|---|---|---|---|
| **Rotary Turn** | Volume +/- (1 step) | Scroll list / highlight | Page prev/next (or Volume when held/toggled) | Volume +/- (disabled if full lock) |
| **Rotary Press** | Play / Pause | Select / Play item | Toggle HUD / Play-Pause (long press) | Play / Pause |
| **Side Btn 1 (Top)** | Previous track | Back | Previous page / chapter (long press) | Previous track |
| **Side Btn 2 (Mid)** | Next track | Next / Context | Next page / chapter (long press) | Next track |
| **Side Btn 3 (Bot)** | Short: Home/Launcher · Long: Pocket Lock | Short: Back · Long: Pocket Lock | Short: Back · Long: Pocket Lock | Long press: Unlock / Wake |

*Note: All hardware inputs go through an abstract `InputAction` enum simulated via keyboard on desktop/QEMU; no GPIO code in UI.*

---

## 3. Quality, Security, Thermal & Power Requirements

- **Thermal, Passive Cooling & Battery Safety:** Fanless passive operation, tropical-ambient awareness, 0-Hz idle/screen-off UI repainting, workload shedding, and hardware-backed battery safety are first-class V1 requirements. See [THERMAL_MANAGEMENT.md](THERMAL_MANAGEMENT.md).
- **Offline-first & low-wake:** Zero unnecessary background daemons; coalesce periodic network syncs; explicit Offline Mode toggle to cut Wi-Fi radio power and heat during commutes.
- **Security & persistence:** Isolate auth credentials (never log tokens/cookies; never store unrelated/banking credentials); atomic write-then-rename for SQLite/JSON progress; bounded disk and texture caches; graceful recovery from interrupted downloads or power loss.
- **Accessibility & localization:** American English strings through `tr!` and `locales/en-US/`; minimum 44 × 44 logical px touch targets (56 × 56 for primary playback); WCAG AA contrast (≥ 4.5:1 for normal text).

---

## 4. V1 Acceptance Scenarios

1. **Cold boot → Launcher:** Boots to Launcher with status bar and zero crash; works with no network.
2. **Full on-device Music flow:** Sign in on-device → WebKitGTK tears down cleanly → search, play, pause, seek, queue, view lyrics, and play local/cached tracks offline.
3. **Multitasking:** Start Music → switch to Manga (RTL page turn + zoom) → switch to Reader (EPUB resume + bookmark) without audio interruption or memory leak.
4. **Network loss & recovery:** Drop Wi-Fi mid-session → offline banner appears, local/cached playback and reading continue uninterrupted, reconnect recovers cleanly.
5. **Pocket Lock & physical controls:** Engage Pocket Lock → touch ignored, physical play/pause/next/prev work, screen-off drops UI repaint to 0 Hz.
6. **Thermal & low-battery simulation:** Mocked `Warm` → `Hot` → `Critical` thermal events and low-battery events trigger UI indicators, shed manga prefetch/downloads, flush reading/playback state atomically, and execute controlled shutdown.
7. **Soak & low-memory eviction:** Multi-hour playback + repeated app switching without unbounded RSS/PSS growth; low-memory evicts foreground reader/manga caches without stopping audio.

