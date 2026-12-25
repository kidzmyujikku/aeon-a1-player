//! Full-focus Now Playing, Queue, and Lyrics screens (no bottom tab footer).

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{MusicState, MusicView, track_row};
use crate::aeon::{dot_font, theme};
use crate::theme::{self as app_theme, icon};
use crate::ui::{App, fmt_time, widgets};

struct NowPlayingLayout {
    side_pad: f32,
    top_y: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    top_bar_bottom: f32,
    art_r: Rect,
    title_y: f32,
    artist_y: f32,
    title_size: f32,
    artist_size: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    meta_h: f32,
    text_w: f32,
    seek_top: f32,
    play_r: Rect,
    prev_r: Rect,
    next_r: Rect,
    lyr_r: Rect,
    q_r: Rect,
}

fn compute_now_playing_layout(area: Rect) -> NowPlayingLayout {
    let compact = area.height() < 500.0;
    let wide = area.width() >= 500.0;
    let side_pad = if wide { 24.0 } else { theme::PAD };

    // Top bar: 36×36 circular buttons.
    let top_y = area.top() + if compact { 24.0 } else { 26.0 };
    let top_bar_bottom = top_y + 18.0;

    // Bottom transport row anchored to area.bottom().
    let play_sz = if compact { 52.0 } else if wide { 64.0 } else { 56.0 };
    let skip_sz = if compact { 44.0 } else if wide { 52.0 } else { 46.0 };
    let aux_sz = if compact { 40.0 } else if wide { 46.0 } else { 42.0 };
    let bottom_inset = if compact { 14.0 } else { 20.0 };
    let row_y = area.bottom() - bottom_inset - play_sz * 0.5;
    let cx = area.center().x;
    let span = ((area.width() - side_pad * 2.0 - aux_sz) * 0.5).min(if wide { 196.0 } else { 136.0 });

    let play_r = Rect::from_center_size(pos2(cx, row_y), vec2(play_sz, play_sz));
    let prev_r = Rect::from_center_size(pos2(cx - span * 0.56, row_y), vec2(skip_sz, skip_sz));
    let next_r = Rect::from_center_size(pos2(cx + span * 0.56, row_y), vec2(skip_sz, skip_sz));
    let lyr_r = Rect::from_center_size(pos2(cx - span, row_y), vec2(aux_sz, aux_sz));
    let q_r = Rect::from_center_size(pos2(cx + span, row_y), vec2(aux_sz, aux_sz));

    // Seek bar (34 px hit rect; 4 px bar + timestamps ≈ 38 px tall).
    let gap_seek_transport = if compact { 12.0 } else { 18.0 };
    let seek_top = (row_y - play_sz * 0.5) - gap_seek_transport - 38.0;

    // Metadata block sizes.
    let title_size = if compact { 16.5 } else if wide { 20.0 } else { 18.0 };
    let artist_size = if compact { 12.5 } else if wide { 14.5 } else { 13.0 };
    let title_line_gap = if wide { 28.0 } else { 24.0 };
    let meta_h = title_line_gap + artist_size + 4.0;

    // Dynamic square cover art with balanced vertical slack distribution.
    let avail_h = (seek_top - top_bar_bottom).max(0.0);
    let min_top_gap = if compact { 10.0 } else { 16.0 };
    let gap_art_meta = if compact { 12.0 } else { 20.0 };
    let gap_meta_seek = if compact { 10.0 } else { 18.0 };
    let max_art_w = (area.width() - side_pad * 2.0).max(72.0);
    let max_art_h = (avail_h - min_top_gap - gap_art_meta - meta_h - gap_meta_seek).max(72.0);
    let art_sz = max_art_w.min(max_art_h);
    let leftover_v = (avail_h - min_top_gap - art_sz - gap_art_meta - meta_h - gap_meta_seek).max(0.0);
    let extra_mid = (leftover_v * 0.22).min(32.0);
    let extra_bot = (leftover_v * 0.22).min(36.0);
    let extra_top = (leftover_v - extra_mid - extra_bot).max(0.0);

    let art_top = top_bar_bottom + min_top_gap + extra_top;
    let art_r = Rect::from_center_size(pos2(cx, art_top + art_sz * 0.5), vec2(art_sz, art_sz));
    let title_y = art_r.bottom() + gap_art_meta + extra_mid;
    let artist_y = title_y + title_line_gap;
    let text_w = (area.width() - side_pad * 2.0).max(40.0);

    NowPlayingLayout {
        side_pad,
        top_y,
        top_bar_bottom,
        art_r,
        title_y,
        artist_y,
        title_size,
        artist_size,
        meta_h,
        text_w,
        seek_top,
        play_r,
        prev_r,
        next_r,
        lyr_r,
        q_r,
    }
}

/// Full-focus Now Playing (1 Hz progress bar when playing; zero bottom nav footer).
pub fn show_now_playing(music: &mut MusicState, app: &mut App, ui: &mut Ui, area: Rect) {
    let p = ui.painter();
    let l = compute_now_playing_layout(area);

    // Top bar: [←]  [3.5MM]  [Queue]
    let back_r = Rect::from_center_size(pos2(area.left() + l.side_pad + 18.0, l.top_y), vec2(36.0, 36.0));
    circle_btn(ui, back_r, "aeon-np-back", None, Some("←"), false);
    if ui.interact(back_r, ui.scope_id().with("aeon-np-back-hit"), Sense::click()).clicked() {
        music.view = MusicView::Home;
        ui.ctx().request_repaint();
        return;
    }

    let badge_r = Rect::from_center_size(pos2(area.center().x, l.top_y), vec2(92.0, 26.0));
    p.rect_filled(badge_r, 13.0, theme::SURFACE);
    p.rect_stroke(badge_r, 13.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(badge_r.center(), Align2::CENTER_CENTER, "ALSA · 3.5MM", app_theme::regular(10.0), theme::INK_SECONDARY);

    let q_top_r = Rect::from_center_size(pos2(area.right() - l.side_pad - 18.0, l.top_y), vec2(36.0, 36.0));
    circle_btn(ui, q_top_r, "aeon-np-qtop", Some(icon::LIST_MUSIC), None, false);
    if ui.interact(q_top_r, ui.scope_id().with("aeon-np-qtop-hit"), Sense::click()).clicked() {
        music.view = MusicView::Queue;
        ui.ctx().request_repaint();
        return;
    }

    let track = app.aeon_playing_track().cloned();
    let playing = app.aeon_is_playing();
    let art_r = l.art_r;

    p.rect_filled(art_r, 18.0, theme::SURFACE);
    p.rect_stroke(art_r, 18.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    if let Some(t) = &track {
        widgets::paint_song_cover(ui, art_r.shrink(2.0), t, 16.0);
    } else {
        // Monochrome geometric disc motif with Signal Copper center spindle.
        let c = art_r.center();
        let art_sz = art_r.width();
        p.circle_stroke(c, art_sz * 0.30, Stroke::new(1.0, theme::BORDER_STRONG));
        p.circle_stroke(c, art_sz * 0.17, Stroke::new(1.0, theme::BORDER));
        p.circle_filled(c, (art_sz * 0.036).clamp(7.0, 14.0), theme::COPPER);
    }

    // Track metadata
    let title = track.as_ref().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let artist = track.as_ref().map_or_else(|| crate::tr!("aeon-empty-player").to_owned(), |t| t.artist_line());
    let _ = widgets::text_at_elided(ui, pos2(area.left() + l.side_pad, l.title_y), title, app_theme::semibold(l.title_size), theme::INK, l.text_w);
    let _ = widgets::text_at_elided(ui, pos2(area.left() + l.side_pad, l.artist_y), &artist, app_theme::regular(l.artist_size), theme::INK_SECONDARY, l.text_w);

    // Seek bar (34 px tall hit area, 4 px visual Signal Copper track)
    let (elapsed, total) = app.aeon_elapsed_total();
    let progress = if total > 0.0 { (elapsed / total).clamp(0.0, 1.0) } else { 0.0 };
    let hit = Rect::from_min_size(pos2(area.left() + l.side_pad, l.seek_top), vec2(l.text_w, 34.0));
    let bar = Rect::from_min_size(pos2(hit.left(), hit.center().y - 2.0), vec2(hit.width(), 4.0));
    p.rect_filled(bar, 2.0, theme::BORDER);
    if progress > 0.0 {
        p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * progress, 4.0)), 2.0, theme::COPPER);
    }
    let seek = ui.interact(hit, ui.scope_id().with("aeon-np-seek"), if total > 0.0 { Sense::click_and_drag() } else { Sense::hover() });
    if total > 0.0 && (seek.clicked() || seek.dragged())
        && let Some(pos) = seek.interact_pointer_pos()
    {
        let frac = ((pos.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
        app.aeon_seek(total * frac);
        ui.ctx().request_repaint();
    }
    p.text(pos2(bar.left(), bar.bottom() + 12.0), Align2::LEFT_CENTER, fmt_time(elapsed as u32), app_theme::regular(11.0), theme::INK_SECONDARY);
    p.text(pos2(bar.right(), bar.bottom() + 12.0), Align2::RIGHT_CENTER, fmt_time(total as u32), app_theme::regular(11.0), theme::INK_SECONDARY);

    // Transport Row: [Lyrics] [Prev] [PLAY/PAUSE] [Next] [Queue]
    circle_btn(ui, l.lyr_r, "aeon-np-lyr", None, Some("TXT"), false);
    if ui.interact(l.lyr_r, ui.scope_id().with("aeon-np-lyr-hit"), Sense::click()).clicked() {
        music.view = MusicView::Lyrics;
        ui.ctx().request_repaint();
    }

    circle_btn(ui, l.prev_r, "aeon-np-prev", Some(icon::SKIP_BACK), None, false);
    if ui.interact(l.prev_r, ui.scope_id().with("aeon-np-prev-hit"), Sense::click()).clicked() && track.is_some() {
        app.aeon_prev();
        ui.ctx().request_repaint();
    }

    circle_btn(ui, l.play_r, "aeon-np-play", Some(if playing { icon::PAUSE } else { icon::PLAY }), None, true);
    if ui.interact(l.play_r, ui.scope_id().with("aeon-np-play-hit"), Sense::click()).clicked() && track.is_some() {
        app.aeon_toggle_play();
        ui.ctx().request_repaint();
    }

    circle_btn(ui, l.next_r, "aeon-np-next", Some(icon::SKIP_FORWARD), None, false);
    if ui.interact(l.next_r, ui.scope_id().with("aeon-np-next-hit"), Sense::click()).clicked() && track.is_some() {
        app.aeon_next();
        ui.ctx().request_repaint();
    }

    circle_btn(ui, l.q_r, "aeon-np-q", Some(icon::LIST_MUSIC), None, false);
    if ui.interact(l.q_r, ui.scope_id().with("aeon-np-q-hit"), Sense::click()).clicked() {
        music.view = MusicView::Queue;
        ui.ctx().request_repaint();
    }
}

/// Full-focus Queue screen (no bottom nav footer).
pub fn show_queue(music: &mut MusicState, app: &mut App, ui: &mut Ui, area: Rect) {
    let pad = theme::PAD;
    let p = ui.painter();
    let top_y = area.top() + 26.0;
    let back_r = Rect::from_center_size(pos2(area.left() + pad + 18.0, top_y), vec2(36.0, 36.0));
    circle_btn(ui, back_r, "aeon-q-back", None, Some("←"), false);
    if ui.interact(back_r, ui.scope_id().with("aeon-q-back-hit"), Sense::click()).clicked() {
        music.view = MusicView::NowPlaying;
        ui.ctx().request_repaint();
        return;
    }

    let sz = dot_font::measure("QUEUE", 2.1);
    dot_font::paint(p, pos2(area.center().x - sz.x * 0.5, top_y - sz.y * 0.5), "QUEUE", 2.1, theme::INK);

    let (tracks, active_idx) = app.aeon_queue_tracks();
    p.text(pos2(area.right() - pad, top_y), Align2::RIGHT_CENTER, tracks.len().to_string(), app_theme::regular(11.5), theme::INK_SECONDARY);

    let body_r = Rect::from_min_max(pos2(area.left() + pad, area.top() + 52.0), pos2(area.right() - pad, area.bottom() - 8.0));
    if tracks.is_empty() {
        p.text(body_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-empty-queue"), app_theme::regular(12.5), theme::INK_SECONDARY);
        return;
    }

    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("aeon-queue-scroll").max_rect(body_r));
    child.set_clip_rect(body_r.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.y = 6.0;
    let mut jump = None;
    egui::ScrollArea::vertical()
        .id_salt("aeon-queue-v")
        .auto_shrink(false)
        .max_height(body_r.height())
        .show_rows(&mut child, 56.0, tracks.len(), |ui, range| {
            for i in range {
                if track_row(ui, ("aeon-qrow", i), &tracks[i], active_idx == Some(i), Some(i + 1)) {
                    jump = Some(i);
                }
            }
        });
    if let Some(idx) = jump {
        app.aeon_queue_jump(idx);
        music.view = MusicView::NowPlaying;
        ui.ctx().request_repaint();
    }
}

/// Full-focus Lyrics screen (no bottom nav footer).
pub fn show_lyrics(music: &mut MusicState, app: &App, ui: &mut Ui, area: Rect) {
    let pad = theme::PAD;
    let p = ui.painter();
    let top_y = area.top() + 26.0;
    let back_r = Rect::from_center_size(pos2(area.left() + pad + 18.0, top_y), vec2(36.0, 36.0));
    circle_btn(ui, back_r, "aeon-l-back", None, Some("←"), false);
    if ui.interact(back_r, ui.scope_id().with("aeon-l-back-hit"), Sense::click()).clicked() {
        music.view = MusicView::NowPlaying;
        ui.ctx().request_repaint();
        return;
    }

    let title = app.aeon_playing_track().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let _ = widgets::text_at_elided(ui, pos2(back_r.right() + 10.0, top_y - 7.0), title, app_theme::regular(12.0), theme::INK_SECONDARY, (area.width() - 120.0).max(40.0));

    let body_r = Rect::from_min_max(pos2(area.left() + pad, area.top() + 54.0), pos2(area.right() - pad, area.bottom() - 12.0));
    let Some((lines, synced)) = app.aeon_lyrics_lines() else {
        p.text(body_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-no-lyrics"), app_theme::regular(12.5), theme::INK_SECONDARY);
        return;
    };
    if lines.is_empty() {
        p.text(body_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-no-lyrics"), app_theme::regular(12.5), theme::INK_SECONDARY);
        return;
    }

    p.text(pos2(area.right() - pad, top_y), Align2::RIGHT_CENTER, if synced { "SYNC" } else { "TXT" }, app_theme::semibold(10.0), theme::COPPER);

    let (elapsed, _) = app.aeon_elapsed_total();
    let now_ms = (elapsed * 1000.0) as i32;
    let active_idx = if synced {
        lines.iter().rposition(|(start, _)| *start <= now_ms)
    } else {
        None
    };

    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("aeon-lyrics-scroll").max_rect(body_r));
    child.set_clip_rect(body_r.intersect(ui.clip_rect()));
    egui::ScrollArea::vertical()
        .id_salt("aeon-lyrics-v")
        .auto_shrink(false)
        .max_height(body_r.height())
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 14.0;
            for (i, (_, text)) in lines.iter().enumerate() {
                let is_active = active_idx == Some(i) || !synced;
                let col = if is_active { theme::INK } else { theme::INK_MUTED };
                let font = if active_idx == Some(i) { app_theme::semibold(15.5) } else { app_theme::regular(14.0) };
                ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(col)).wrap());
            }
        });
}

fn circle_btn(ui: &Ui, rect: Rect, _id: &str, glyph: Option<char>, label: Option<&str>, primary: bool) {
    let p = ui.painter();
    let r = rect.width().min(rect.height()) * 0.5;
    let fill = if primary { theme::INK } else { theme::SURFACE };
    let fg = if primary { theme::CANVAS } else { theme::INK };
    p.circle_filled(rect.center(), r, fill);
    if !primary {
        p.circle_stroke(rect.center(), r, Stroke::new(1.0, theme::BORDER));
    }
    if let Some(g) = glyph {
        let icon_sz = (rect.width().min(rect.height()) * if primary { 0.38 } else { 0.37 }).round();
        widgets::icon_at(ui, rect.center(), g, icon_sz, fg);
    } else if let Some(text) = label {
        p.text(rect.center(), Align2::CENTER_CENTER, text, app_theme::semibold(11.0), fg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area_of(w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(0.0, 28.0), vec2(w, h))
    }

    #[test]
    fn now_playing_layout_stays_within_bounds_and_non_overlapping() {
        for (w, h) in [
            (320.0, 452.0),
            (360.0, 612.0),
            (480.0, 772.0),
            (640.0, 802.0),
            (720.0, 1252.0),
        ] {
            let area = area_of(w, h);
            let l = compute_now_playing_layout(area);

            for r in [l.art_r, l.lyr_r, l.prev_r, l.play_r, l.next_r, l.q_r] {
                assert!(
                    r.left() >= area.left() && r.right() <= area.right() && r.top() >= area.top() && r.bottom() <= area.bottom(),
                    "{w}x{h}: rect {r:?} escapes area {area:?}"
                );
            }

            assert!(l.top_bar_bottom < l.art_r.top(), "{w}x{h}: art overlaps top bar");
            assert!(l.art_r.bottom() < l.title_y, "{w}x{h}: title overlaps art");
            assert!(l.title_y + l.meta_h < l.seek_top, "{w}x{h}: seek overlaps metadata");
            assert!(l.seek_top + 38.0 < l.play_r.top(), "{w}x{h}: transport overlaps seek");

            assert!(l.lyr_r.right() < l.prev_r.left(), "{w}x{h}: lyr/prev overlap");
            assert!(l.prev_r.right() < l.play_r.left(), "{w}x{h}: prev/play overlap");
            assert!(l.play_r.right() < l.next_r.left(), "{w}x{h}: play/next overlap");
            assert!(l.next_r.right() < l.q_r.left(), "{w}x{h}: next/q overlap");
        }
    }

    #[test]
    fn now_playing_cover_art_scales_with_viewport_and_keeps_tight_gap() {
        let l640 = compute_now_playing_layout(area_of(640.0, 802.0));
        assert!(l640.art_r.width() >= 480.0, "640x802 art_w={}", l640.art_r.width());
        assert!(l640.seek_top - (l640.title_y + l640.meta_h) <= 32.0, "640x802 meta-seek gap too large");

        let l360 = compute_now_playing_layout(area_of(360.0, 612.0));
        assert!(l360.art_r.width() >= 320.0, "360x612 art_w={}", l360.art_r.width());
        assert!(l360.seek_top - (l360.title_y + l360.meta_h) <= 32.0, "360x612 meta-seek gap too large");

        let l720 = compute_now_playing_layout(area_of(720.0, 1252.0));
        assert!(l720.art_r.width() >= 640.0, "720x1252 art_w={}", l720.art_r.width());
        assert!(l720.seek_top - (l720.title_y + l720.meta_h) <= 60.0, "720x1252 meta-seek gap too large");
    }
}
