# Notes for coding agents

Read [CONTRIBUTING.md](CONTRIBUTING.md) before you change anything or open a pull request. In short:

- At most two open pull requests per person at a time. Wait until one is merged or closed before you open another.
- Text people see is American English ("color", "center"), through `tr!` and `locales/en-US/`.
- One pull request, one change. Fill in the [pull request template](.github/pull_request_template.md).
- Before you open it, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` must pass. Then run the app and say what you tried. A build alone is not a check.

## aeon A1 fork (embedded pocket companion)

- Read [docs/handoff/README.md](docs/handoff/README.md) and all specifications in `docs/handoff/` (`REQUIREMENTS.md`, `DESIGN_SYSTEM.md`, `UI_UX_SPEC.md`, `THERMAL_MANAGEMENT.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `ROADMAP.md`, `PROGRESS.md`). [docs/aeon/phase-1.md](docs/aeon/phase-1.md) is preserved as the historical Phase 1 music-only baseline.
- Inspect actual repository state, branch, and working tree before making changes; never assume historical snapshots are current.
- Maintain the software-first, hardware-second workflow: design and validate requirements and UI/UX before finalizing architecture, implementation, or hardware purchases. Seek approval for scope, architectural changes, and hardware procurement.
- Keep desktop behavior intact as the regression baseline; keep embedded mode opt-in (`AEON_EMBEDDED=1`) until explicitly changed.
- Design for responsive portrait layouts (`360 × 640` logical baseline, adapting cleanly to `320 × 480`, `480 × 800`, and `720 × 1280`) with touch-first targets and physical control abstraction (rotary encoder + 3 side buttons).
- Keep existing backend, audio, authentication, queue, local-file support, and media-control behavior intact; do not replace the working playback engine without evidence.
- Prioritize passive cooling, battery safety, and energy efficiency: static matte surfaces, event-driven/zero-wake idle repainting, bounded caches, and never bypass kernel or hardware safety protections.
- Avoid unnecessary dependencies and always measure resource impact. Keep [docs/handoff/DECISIONS.md](docs/handoff/DECISIONS.md) and [docs/handoff/PROGRESS.md](docs/handoff/PROGRESS.md) updated with reproducible commands and evidence.
- Never commit credentials, auth cookies, session data, account identifiers, test media, logs containing secrets, or build artifacts. Preserve GPL-3.0-only licensing, notices, and upstream attribution. Respect content access restrictions.
- Use focused commits and avoid resetting unrelated changes. Before opening a PR, run `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and manual smoke tests; report failures or unavailable checks accurately and never claim tests ran if they did not.
- The ARM64 QEMU guest proved application compatibility, not physical SBC performance, GPU acceleration, battery life, or thermal behavior. Do not alter playback speed to compensate for emulated audio timing, and do not treat a QEMU timing defect as proof of a native hardware defect.
