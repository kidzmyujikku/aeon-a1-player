# Historical engineering snapshot
Not freshly verified against remote repository. Inspect git before work.
- Upstream Aeri 0.5.0 baseline 562ed8d36d6ce3f2e37c573fa3880146b21547c6.
- Branch feat/embedded-ui: docs 6a87d9ca665fd163ef540b8dd0c394c11dd99234; portrait shell 9359405a3ab807b174e565d3aefed5a3d953c6a1; viewport/audio diagnostic fix 6b93f00902d959d9c9d3c4559d4101e89ae16e52.
- Existing files include src/main.rs, src/ui/embedded.rs, src/ui/mod.rs, src/ui/actions.rs, src/audio.rs, locales/en-US/player.ftl, docs/aeon/phase-1.md. Embedded mode AEON_EMBEDDED=1; optional AEON_KIOSK=1. Inspect source for exact audio diagnostic env name.
- Original ARM64 release build succeeded in 180m55s, 57 MB ELF, no missing libs reported. Embedded shell implemented Player/Search/Queue and real playback state. Reader/Recall/general launcher not implemented.
- Rust compiler ICE at opt3 and SIGSEGV at opt1 in QEMU; opt0 workaround succeeded. Do not treat workaround as production build requirement.
- Memory snapshot embedded idle RSS 222748 kB (~217.5 MiB), PSS 212001 kB; playback RSS 222592 kB, PSS 211846 kB; peak 231884 kB (~226.5 MiB). System used 392→398 MiB, swap 8 MiB; snapshots only ~35s apart, not leak/soak evidence.
- QEMU audio stutter and intermittent speed-up also reproduced with MPV local MP3; 15s file ~13.5–13.7s. SDL/DirectSound similar, VirtIO sound detected but playback stuck. Intel HDA restored. 90–100 xruns/10s reported; ALSA pointer anomaly observed. Root cause not proven. WAV/FLAC not tested. Real hardware validation deferred.
- CI/clippy/test status not verified in this handoff. Do not claim pass.
