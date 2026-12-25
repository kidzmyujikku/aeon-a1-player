# UI/UX direction — aeon / Still (proposal)
Dark matte, restrained, music-first. Canvas #121514; surface #1D221F; elevated #292F2B; sage accent #BED6A5; text #EFF2EB; secondary #93A096; border #343C35; warning #E4AD72; error #D98080. Inter and JetBrains Mono proposed, add Japanese glyph coverage and verify font licenses. 4-point spacing, 16 logical px padding, 44 px touch targets, 56 px primary controls. Avoid decorative animations; progress refresh 2–4 Hz proposed.

Existing embedded viewport 320×480 logical. Proposed design baseline 360×640, responsive portrait 4–5 inch; physical resolution not locked. Evaluate 480×800 and 720×1280. No fixed hardware dimensions in UI.

Screen inventory to design: boot/launcher; status/quick settings; music home/search/results/library/album/artist/now playing/queue/lyrics/login/downloads; reader library/import/reading/TOC/bookmarks; manga library/series/chapter/page/zoom; Recall decks/review front/back/rating/session summary/import/sync settings; dictionary search/detail/capture (optional); system settings network/audio/display/storage/about/power. Include loading, error, empty and offline states. Persistent mini player should not obscure reader content. Rotary volume and press play/pause, side prev/next proposed; context mapping and lock behavior need approval.

Deliver screen map, navigation flows, reusable components, state matrix and interactive prototype before full implementation. Physical design reference is inspiration only, not an engineering drawing.
