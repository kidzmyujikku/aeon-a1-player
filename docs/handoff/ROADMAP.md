# Revised roadmap
0. ARM64 feasibility — conditional pass; original Aeri built and streamed; QEMU audio/performance unresolved.
1. Product requirements — current next step; confirm scope, priorities and use cases.
2. Full UI/UX — screen inventory, flows, design system, prototype, review.
3. Architecture — choose lifecycle, IPC, storage, rendering and hardware abstraction based on design.
4. Core implementation — shell, music, reader, manga, Recall, settings; incremental tests.
5. Resource profiling — test 512 MiB, 1, 2, 4 GiB; 8 GiB reference optional. Record RSS/PSS, peak, system available memory, swap, CPU, startup, app switching, long-running stability. Test login, music + manga, music + review, imports, dictionary if included. Use consistent builds and workloads. Choose smallest RAM with measured headroom; no predetermined 4 GB requirement.
6. Hardware selection — validate GPU/EGL client, Linux support, touch, USB/DAC, RF, power and dimensions; price locally.
7. Open-bench thermal/power profiling, thermal architecture, mechanical packaging, enclosure CAD, fabrication and enclosed validation. Gate routine pocket use on physical safety validation.
8. Optimization — real hardware audio, battery, suspend/resume, boot and reliability.

Earlier branch roadmap remains historical; reconcile rather than silently delete it. QEMU is useful for functional and approximate memory tests, not real GPU, battery, thermal or audio conclusions.
