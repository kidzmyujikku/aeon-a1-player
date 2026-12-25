# Proposed additions to AGENTS.md
- Read CONTRIBUTING.md and existing agent instructions first; preserve GPL-3.0-only and upstream attribution.
- Inspect actual repository state; never assume historical commits are current.
- Use American English UI strings via existing localization (tr!, locales/en-US).
- Keep desktop behavior intact; embedded mode opt-in until explicitly changed.
- Never commit secrets, auth cookies or personal data. Do not alter playback speed to compensate for QEMU.
- Run cargo clippy --locked --all-targets -- -D warnings, cargo test --locked, and manual smoke tests before PR; report failures or unavailable tests accurately.
- Design before implementation; seek approval for scope, architectural changes and hardware purchases. Avoid unnecessary dependencies and always measure resource impact.
- Keep a decision log and update progress with reproducible commands and evidence.
