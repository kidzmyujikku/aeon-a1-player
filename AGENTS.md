# Notes for coding agents

Read [CONTRIBUTING.md](CONTRIBUTING.md) before you change anything or open a pull request. In short:

- At most two open pull requests per person at a time. Wait until one is merged or closed before you open another.
- Text people see is American English ("color", "center"), through `tr!` and `locales/en-US/`.
- One pull request, one change. Fill in the [pull request template](.github/pull_request_template.md).
- Before you open it, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` must pass. Then run the app and say what you tried. A build alone is not a check.

## aeon A1 fork (embedded player)

- Read [docs/aeon/phase-1.md](docs/aeon/phase-1.md) for the product scope, architecture, and acceptance criteria.
- The embedded viewport is a portrait 320 × 480 pixel design target. Account for logical-point scaling and touch input. The desktop UI remains the regression baseline.
- Keep existing backend, audio, authentication, queue, local-file support, and media-control behavior intact. Add the embedded UI as a separate opt-in mode first; do not rewrite the music engine.
- Keep the initial UI lightweight: static backgrounds, restrained repainting, large touch targets, and no unnecessary desktop effects. Prefer existing egui widgets and dependencies.
- Never commit credentials, session data, account identifiers, test media, logs containing secrets, or build artifacts. Preserve the GPL license, notices, and upstream attribution. Respect content access restrictions.
- Use focused commits. Before changing source, confirm the checkout and working tree, and avoid resetting unrelated changes. Do not claim tests ran if they did not.
- The ARM64 QEMU guest proved application compatibility, not physical SBC performance. Do not fix playback by changing its speed to compensate for emulated audio timing. Do not treat a QEMU timing defect as proof of a native hardware defect.
