# UI/UX Specification — aeon A1 (Complete Unified System)

> **Design Language:** Monochromatic industrial + dot-matrix display headings + Signal Copper (`#E07A47`) accent. All modules share one unified grid, header bar, iconography, and 0-Hz idle rendering model.
>
> **Implementation Sequencing (Software-First):** V1 implements **Shell + Music (`ytm-rs`) + Reader + Manga + Receive Files + Power/Thermal foundation** first; **Recall (Anki)** and **Dictionary** are designed here in full so navigation, data boundaries, and visual language stay seamless when implemented in V1.1+.

---

## 1. Unified Navigation Flow

```text
[Status Bar (28px)] ──tap──▶ [Quick Settings Sheet: Thermal/Batt Telemetry, Brightness, Volume, Offline, Eco, Pocket Lock, Screen-Off]
        │
        ▼
[Launcher — Modular Industrial Home]
   ├──▶ [MUSIC] (3-tab bottom nav: Home · Search · Library; Mini-Player opens full-focus Now Playing)
   │       ├── Home (Mood Chips · Speed Dial 3×2 · Quick Picks + Play All · Mixed for You)
   │       ├── Search (+ Compact OSK)
   │       ├── Library (Local/Offline · Liked · Account → Full On-Device WebKitGTK Login)
   │       └── Now Playing (full-focus, no footer) ──▶ [Queue] · [Lyrics]
   │
   ├──▶ [READER] (EPUB / TXT)
   │       ├── Library (+ Receive button, progress bars)
   │       └── Reading Canvas (0 Hz idle, tap-center HUD: Back · Bookmark · TOC · Aa · Dict Lookup · Mini-Player)
   │
   ├──▶ [MANGA] (CBZ / Image Folders)
   │       ├── Series Grid (+ Receive button) ──▶ Chapter List (RTL/LTR toggle, Resume CTA)
   │       └── Page Canvas (0 Hz idle, RTL default, Zoom, tap-center HUD + Mini-Player)
   │
   ├──▶ [RECALL] (Anki-Compatible Flashcards — V1.1 implementation)
   │       ├── Deck List (New / Learning / Due counters + Import .apkg)
   │       └── Review Card (Front → Reveal Back → Again / Hard / Good / Easy intervals → Session Summary)
   │
   ├──▶ [DICT] (Offline JMdict / Kanjidic — V1.1 implementation)
   │       ├── Search + OSK (Kanji / Kana / Romaji / English)
   │       └── Entry Detail (Reading, JLPT/Frequency badge, Meanings, Example, "Capture to Recall" CTA)
   │
   ├──▶ [DROP] (On-Demand iOS / Phone Web Drop)
   │       └── Ephemeral QR + LAN URL + One-Time 4-Digit PIN + Auto-Stop Timer (auto-routes to /books, /manga, /music, /decks)
   │
   └──▶ [SETTINGS] (Receive Files · Power & Thermal · Network/Offline · Audio · Display · Storage · Controls · About)
```

### Persistent Mini-Player & Canvas Rules
- **Docked** at the bottom on Launcher, Music Browse/Search/Library, Reader Library, Manga Library/Series, Recall Decks, Dictionary, Receive Files, and Settings.
- **Hidden** inside active **Reader Canvas**, **Manga Page Canvas**, and **Recall Active Review** (revealed via tap-center HUD or controlled directly via physical rotary + side buttons).

---

## 2. Module-by-Module Screen Layouts

1. **Launcher:** Top dot-matrix clock (`10:15`) + compact telemetry strip (`48°C · 78%`), full-width live **Music Module** (now playing status + 1-tap play/pause), modular 2-column Bento grid (**Reader**, **Manga**, **Recall**, **Dictionary**), and bottom utility row (**Receive Drop**, **Settings**).
2. **Music (`ytm-rs`):**
   - **Home:** Dot-matrix `MUSIC` header + `YTM` status chip, horizontally scrollable Mood Chips (`All, Commute, Focus, Relax, Energize, Sleep`), `3×2` Speed Dial grid, Quick Picks with `Play all` pill, and horizontal `Mixed for you` shelf.
   - **Search:** Monochrome input + compact 4-row OSK + virtualized rows.
   - **Library:** Segmented monochrome pills (`Local`, `Liked`, `Account`) + **Full On-Device WebKitGTK Login** modal (tears down WebView immediately on auth; blocked if Thermal ≥ `Hot`).
   - **Now Playing (no footer):** Square matte cover with geometric vinyl/dot motif, Signal Copper progress bar (1 Hz), 56 px inverted Play/Pause primary button, Lyrics & Queue buttons.
3. **Reader (EPUB/TXT):** Modular book cards with hairline progress bars → distraction-free reading canvas (Matte Obsidian `#0A0B0B` or Warm Matte `#141311`), tap left/right to turn page, tap center for HUD (`← Books`, `★`, `TOC`, `Aa`, `Dict`, Mini-Player).
4. **Manga (CBZ/Folders):** 2-column monochrome cover grid → Chapter list with RTL/LTR toggle → full-bleed Page Canvas (default RTL, 1.5× zoom toggle, thermal prefetch indicator, tap-center HUD + Mini-Player).
5. **Recall (Anki-Compatible):** Dot-matrix `RECALL` header + daily streak/due counter → Deck cards (`New · Learn · Due`) → Full-focus Review Card (Front prompt → 1-tap `Show Answer` → Back with reading/meaning + 4-column interval rating bar: `Again`, `Hard`, `Good`, `Easy`) → Session Complete summary.
6. **Dictionary (JMdict / Kanjidic):** Dot-matrix `DICT` header + offline badge + search bar + OSK → Word list → Entry Detail card (Large headword, Kana reading, JLPT/Common pill, numbered glosses, example sentence, and 1-tap **`+ Save to Recall`** button).
7. **Receive Files (iOS / Phone Web Drop):** On-demand ephemeral HTTP server with crisp QR code, `http://aeon.local:8080`, one-time 4-digit PIN, 10-minute auto-stop countdown, file allowlist & zip-slip validation, and automatic teardown on exit or `Hot`/Offline state.
8. **Settings, Quick Settings & Safety Overlays:** Live thermal/battery telemetry card, brightness slider (capped ≤ 40% in `Hot`), rotary-synced volume slider, 2×2 toggles (`Offline`, `Eco`, `Pocket Lock`, `Screen-Off Audio`), Pocket Lock minimal dot-matrix clock screen, and Critical Temperature/Battery 10s shutdown modal.

---

## 3. State Matrix

| Module | Loading | Empty | Error | Offline | Thermal `Warm`/`Hot` |
|---|---|---|---|---|---|
| **Music** | Static label (no shimmer) | Matte disc + Search CTA | Inline error + `Retry` | Hides online shelves; Local/Cached ready | Prefetch paused (`Warm`); Login blocked (`Hot`); 1 Hz max |
| **Reader** | Static "Opening…" | "No books — use Receive Drop" | Corrupt/unsupported notice | 100% offline | 0 Hz unaffected |
| **Manga** | Static "Decoding…" | "No manga — use Receive Drop" | Unsafe path / oversize rejected | 100% offline | 1-page lookahead disabled |
| **Recall** | Static "Loading deck…" | "Import .apkg via Receive Drop" | Corrupt `.apkg` notice | 100% offline | 0 Hz unaffected; atomic flush on `Critical` |
| **Dictionary** | Instant local SQLite | "Type kana, kanji, or English" | "No matches" | 100% offline | 0 Hz unaffected |
| **Receive Drop** | — | "Scan QR with iPhone Camera" | Rejected file logged in red | Blocked with 1-tap Wi-Fi enable | Blocked in `Hot`/`Critical` |

