# Decision log
## Accepted
- Music-first portable Linux companion; expand beyond audio to books, manga and Anki-style learning.
- Software design first, hardware selection later based on measured requirements.
- Keep existing Aeri work; defer QEMU audio tuning and real-device performance validation.
- DIY physical aesthetic, removable fasteners and selective transparency; avoid pretending off-the-shelf wiring looks like a custom PCB.
## Proposed / pending
- Independent shell and music service boundary, module names, Rust UI stack for all modules, SQLite, exact design tokens and display baseline.
- Optional dictionary, OCR, podcasts, notes, terminal and other utilities.
- RAM, SBC, display, DAC, battery, mechanical dimensions and materials.
- A733 PowerVR graphics support reported experimental in earlier discussion; verify current upstream/vendor support and actual client acceleration before purchase. Mali alternatives also require board-specific validation.
- Anki scheduling/import/sync semantics and offline music implementation.
- Fanless thermal architecture, power budgets, battery isolation and safety thresholds require review and physical validation.
