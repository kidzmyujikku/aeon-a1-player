//! Full-focus Now Playing, Queue, and Lyrics screens (no bottom tab footer).

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{MusicState, MusicView, track_row};
use crate::aeon::{dot_font, theme};
use crate::theme::{self as app_theme, icon};
use crate::ui::{App, fmt_time, widgets};

/// Full-focus Now Playing (1 Hz progress bar when playing; zero bottom nav footer).
pub fn show_now_playing(music: &mut MusicState, app: &mut App, ui: &mut Ui, area: Rect) {
    let p = ui.painter();
    let pad = theme::PAD;
    let compact = area.height() < 500.0;

    // Top bar: [←]  [3.5MM]  [Queue]
    let top_y = area.top() + 26.0;
    let back_r = Rect::from_center_size(pos2(area.left() + pad + 18.0, top_y), vec2(36.0, 36.0));
    circle_btn(ui, back_r, "aeon-np-back", None, Some("←"), false);
    if ui.interact(back_r, ui.scope_id().with("aeon-np-back-hit"), Sense::click()).clicked() {
        music.view = MusicView::Home;
        ui.ctx().request_repaint();
        return;
    }

    let badge_r = Rect::from_center_size(pos2(area.center().x, top_y), vec2(92.0, 26.0));
    p.rect_filled(badge_r, 13.0, theme::SURFACE);
    p.rect_stroke(badge_r, 13.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(badge_r.center(), Align2::CENTER_CENTER, "ALSA · 3.5MM", app_theme::regular(10.0), theme::INK_SECONDARY);

    let q_top_r = Rect::from_center_size(pos2(area.right() - pad - 18.0, top_y), vec2(36.0, 36.0));
    circle_btn(ui, q_top_r, "aeon-np-qtop", Some(icon::LIST_MUSIC), None, false);
    if ui.interact(q_top_r, ui.scope_id().with("aeon-np-qtop-hit"), Sense::click()).clicked() {
        music.view = MusicView::Queue;
        ui.ctx().request_repaint();
        return;
    }

    let track = app.aeon_playing_track().cloned();
    let playing = app.aeon_is_playing();
    let art_sz = (if compact { 164.0_f32 } else { 228.0_f32 }).min(area.width() - pad * 4.0);
    let art_top = area.top() + if compact { 54.0 } else { 66.0 };
    let art_r = Rect::from_center_size(pos2(area.center().x, art_top + art_sz * 0.5), vec2(art_sz, art_sz));

    p.rect_filled(art_r, 18.0, theme::SURFACE);
    p.rect_stroke(art_r, 18.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    if let Some(t) = &track {
        widgets::paint_song_cover(ui, art_r.shrink(2.0), t, 16.0);
    } else {
        // Monochrome geometric disc motif with Signal Copper center spindle.
        let c = art_r.center();
        p.circle_stroke(c, art_sz * 0.30, Stroke::new(1.0, theme::BORDER_STRONG));
        p.circle_stroke(c, art_sz * 0.17, Stroke::new(1.0, theme::BORDER));
        p.circle_filled(c, 9.0, theme::COPPER);
    }

    // Track metadata
    let title = track.as_ref().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let artist = track.as_ref().map_or_else(|| crate::tr!("aeon-empty-player").to_owned(), |t| t.artist_line());
    let text_w = (area.width() - pad * 2.0).max(40.0);
    let title_y = art_r.bottom() + if compact { 12.0 } else { 18.0 };
    let _ = widgets::text_at_elided(ui, pos2(area.left() + pad, title_y), title, app_theme::semibold(18.0), theme::INK, text_w);
    let _ = widgets::text_at_elided(ui, pos2(area.left() + pad, title_y + 24.0), &artist, app_theme::regular(13.0), theme::INK_SECONDARY, text_w);

    // Seek bar (44 px tall hit area, 4 px visual Signal Copper track)
    let (elapsed, total) = app.aeon_elapsed_total();
    let progress = if total > 0.0 { (elapsed / total).clamp(0.0, 1.0) } else { 0.0 };
    let seek_top = area.bottom() - if compact { 114.0 } else { 128.0 };
    let hit = Rect::from_min_size(pos2(area.left() + pad, seek_top), vec2(text_w, 34.0));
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

    // Transport Row: [Lyrics] [Prev] [PLAY/PAUSE 56px] [Next] [Queue]
    let row_y = area.bottom() - 44.0;
    let cx = area.center().x;
    let span = ((area.width() - pad * 2.0) * 0.42).min(132.0);
    let play_r = Rect::from_center_size(pos2(cx, row_y), vec2(56.0, 56.0));
    let prev_r = Rect::from_center_size(pos2(cx - span * 0.56, row_y), vec2(46.0, 46.0));
    let next_r = Rect::from_center_size(pos2(cx + span * 0.56, row_y), vec2(46.0, 46.0));
    let lyr_r = Rect::from_center_size(pos2(cx - span, row_y), vec2(42.0, 42.0));
    let q_r = Rect::from_center_size(pos2(cx + span, row_y), vec2(42.0, 42.0));

    circle_btn(ui, lyr_r, "aeon-np-lyr", None, Some("TXT"), false);
    if ui.interact(lyr_r, ui.scope_id().with("aeon-np-lyr-hit"), Sense::click()).clicked() {
        music.view = MusicView::Lyrics;
        ui.ctx().request_repaint();
    }

    circle_btn(ui, prev_r, "aeon-np-prev", Some(icon::SKIP_BACK), None, false);
    if ui.interact(prev_r, ui.scope_id().with("aeon-np-prev-hit"), Sense::click()).clicked() && track.is_some() {
        app.aeon_prev();
        ui.ctx().request_repaint();
    }

    circle_btn(ui, play_r, "aeon-np-play", Some(if playing { icon::PAUSE } else { icon::PLAY }), None, true);
    if ui.interact(play_r, ui.scope_id().with("aeon-np-play-hit"), Sense::click()).clicked() && track.is_some() {
        app.aeon_toggle_play();
        ui.ctx().request_repaint();
    }

    circle_btn(ui, next_r, "aeon-np-next", Some(icon::SKIP_FORWARD), None, false);
    if ui.interact(next_r, ui.scope_id().with("aeon-np-next-hit"), Sense::click()).clicked() && track.is_some() {
        app.aeon_next();
        ui.ctx().request_repaint();
    }

    circle_btn(ui, q_r, "aeon-np-q", Some(icon::LIST_MUSIC), None, false);
    if ui.interact(q_r, ui.scope_id().with("aeon-np-q-hit"), Sense::click()).clicked() {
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
        widgets::icon_at(ui, rect.center(), g, if primary { 21.0 } else { 17.0 }, fg);
    } else if let Some(text) = label {
        p.text(rect.center(), Align2::CENTER_CENTER, text, app_theme::semibold(11.0), fg);
    }
}
