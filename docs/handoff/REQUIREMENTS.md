# Requirements — draft for approval
## Core scope
- Shell: launcher, app navigation, persistent playback access, status, lifecycle.
- Music: preserve YouTube Music streaming/authentication, queue, search, library; design offline playback and lyrics. Verify lawful offline sources and actual upstream capabilities.
- Reader: EPUB/TXT/PDF, bookmarks, reading position; Manga: CBZ/CBR/image folders, zoom, page navigation, resume.
- Recall: Anki-compatible import/review, spaced repetition, offline progress; decide scheduling and sync compatibility before promising AnkiWeb integration.
- Settings: network, audio, display, storage, power, input; actual hardware controls deferred.
## Proposed extensions (not committed)
Japanese dictionary (JMdict/Kanjidic), word lookup and flashcard capture from reading/lyrics, OCR, podcasts, audiobooks, notes, focus timer, terminal/SSH. No social feeds or smartphone clone. OCR and local AI are optional, not hardware requirements.
## Quality requirements
Offline-first where practical; music continues during foreground app changes and screen-off (hardware test pending). Touch-first portrait UI with physical control abstraction. Responsive layouts, legible Japanese text, accessible contrast and touch targets. No unnecessary background processes. Secure credential storage, explicit sync behavior, recovery from failed downloads, atomic persistence and bounded caches. Never store workplace banking credentials by default. Passive cooling, battery safety and energy efficiency are design requirements; see THERMAL_MANAGEMENT.md.
## Acceptance scenarios
Cold boot to launcher; login/search/play/pause/seek/queue; switch to manga while playing; resume reader position; review flashcards offline and persist ratings; network loss/recovery; low memory app eviction without stopping music; repeated navigation and multi-hour soak. Design loading, empty, error, offline and permission states. All targets subject to approval and real measurements.
