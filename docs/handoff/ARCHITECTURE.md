# Architecture — proposal, not implemented
Linux ARM64 → Wayland compositor → aeon Shell → foreground modules. Music playback must survive foreground app lifecycle. Shared services: input, audio, storage, network, power, settings. Aeri is the existing music module foundation, not necessarily the parent of every app.

Evaluate two designs before committing: (A) modular Rust single process with background playback and explicit resource release; (B) shell plus independent music service and lazily launched apps with local IPC (Unix socket or D-Bus). A is simpler but has shared failure domain; B offers isolation but increases integration and memory overhead. Prototype and measure. Do not mandate a new framework or IPC prematurely.

Use existing egui/eframe where practical; compare text layout, Japanese fonts, touch gestures, reader rendering and accessibility before finalizing. Local SQLite is a candidate for metadata/progress; keep media files separate, define migrations and crash recovery. Separate domain logic from UI and hardware adapters. Simulate encoder/buttons on desktop. Network and storage interfaces should be testable without hardware. No custom OS distribution required yet.

Security: isolate authentication, avoid logging tokens, validate archive paths and sizes for manga imports, constrain untrusted documents, use least privilege for system settings. Background audio ownership and device switching must be explicit. Abstract thermal sensors and power policies; never bypass kernel or hardware safety protections.
