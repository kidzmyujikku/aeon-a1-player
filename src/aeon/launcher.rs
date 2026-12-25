//! Modular monochromatic industrial Launcher for aeon A1.

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::health::{PolicyFlags, ThermalTier};
use super::{AeonShell, Route, chrome, dot_font, theme};
use crate::theme::{self as app_theme, icon};
use crate::ui::{App, widgets};

pub fn show(shell: &mut AeonShell, app: &mut App, ui: &mut Ui, area: Rect, policy: PolicyFlags) {
    let p = ui.painter();
    let pad = theme::PAD;
    let x = area.left() + pad;
    let w = area.width() - pad * 2.0;
    let compact = area.height() < 460.0;
    let mut y = area.top() + 12.0;

    // 1. Hero Dot-Matrix Clock + Hardware Telemetry Chip
    p.text(pos2(x, y + 6.0), Align2::LEFT_CENTER, "AEON // POCKET A1", app_theme::regular(10.0), theme::INK_SECONDARY);
    let clock = chrome::local_hhmm();
    let clock_step = if compact { 3.4 } else { 4.4 };
    dot_font::paint(p, pos2(x, y + 18.0), &clock, clock_step, theme::INK);

    let tele_r = Rect::from_min_size(pos2(x + w - 104.0, y + 4.0), vec2(104.0, 44.0));
    p.rect_filled(tele_r, theme::RADIUS_ROW, theme::SURFACE);
    p.rect_stroke(tele_r, theme::RADIUS_ROW, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    let temp = shell.health.snapshot.soc_temp_c.map_or_else(|| "--°C".to_owned(), |c| format!("{:.0}°C", c));
    let batt = shell.health.snapshot.batt_percent.map_or_else(|| "--%".to_owned(), |b| format!("{b}%"));
    let t_col = if policy.tier == ThermalTier::Normal { theme::INK_SECONDARY } else { theme::WARNING };
    p.text(pos2(tele_r.right() - 10.0, tele_r.top() + 14.0), Align2::RIGHT_CENTER, format!("{temp} · {}", policy.tier.label()), app_theme::regular(9.5), t_col);
    p.text(pos2(tele_r.right() - 10.0, tele_r.top() + 31.0), Align2::RIGHT_CENTER, format!("{batt} BATT"), app_theme::semibold(11.0), theme::INK);
    if ui.interact(tele_r, ui.scope_id().with("aeon-launch-tele"), Sense::click()).clicked() {
        shell.quick_settings = true;
        ui.ctx().request_repaint();
    }

    y += if compact { 56.0 } else { 64.0 };
    p.line_segment([pos2(x, y), pos2(x + w, y)], Stroke::new(1.0, theme::ELEVATED));
    y += 12.0;

    // 2. Primary Music Hero Module
    let track = app.aeon_playing_track().cloned();
    let playing = app.aeon_is_playing();
    let hero_h = if compact { 80.0 } else { 94.0 };
    let hero_r = Rect::from_min_size(pos2(x, y), vec2(w, hero_h));
    p.rect_filled(hero_r, theme::RADIUS_CARD, theme::SURFACE);
    p.rect_stroke(hero_r, theme::RADIUS_CARD, Stroke::new(1.0, if playing { theme::BORDER_STRONG } else { theme::BORDER }), StrokeKind::Inside);
    p.circle_filled(pos2(hero_r.left() + 18.0, hero_r.top() + 20.0), 4.0, if playing { theme::COPPER } else { theme::INK_MUTED });
    dot_font::paint(p, pos2(hero_r.left() + 28.0, hero_r.top() + 13.0), "MUSIC", 2.0, theme::INK);

    let play_btn = Rect::from_center_size(pos2(hero_r.right() - 32.0, hero_r.bottom() - 30.0), vec2(44.0, 44.0));
    let open_area = Rect::from_min_max(hero_r.min, pos2(play_btn.left() - 8.0, hero_r.bottom()));
    if ui.interact(open_area, ui.scope_id().with("aeon-launch-music"), Sense::click()).clicked() {
        shell.navigate(Route::Music);
        ui.ctx().request_repaint();
    }
    let title = track.as_ref().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let sub = track.as_ref().map_or_else(|| crate::tr!("aeon-empty-player").to_owned(), |t| t.artist_line());
    let tw = (play_btn.left() - hero_r.left() - 24.0).max(40.0);
    let _ = widgets::text_at_elided(ui, pos2(hero_r.left() + 14.0, hero_r.bottom() - 44.0), title, app_theme::semibold(13.5), theme::INK, tw);
    let _ = widgets::text_at_elided(ui, pos2(hero_r.left() + 14.0, hero_r.bottom() - 24.0), &sub, app_theme::regular(11.5), theme::INK_SECONDARY, tw);

    p.circle_filled(play_btn.center(), 21.0, theme::INK);
    widgets::icon_at(ui, play_btn.center(), if playing { icon::PAUSE } else { icon::PLAY }, 17.0, theme::CANVAS);
    if ui.interact(play_btn, ui.scope_id().with("aeon-launch-play"), Sense::click()).clicked() {
        if track.is_some() {
            app.aeon_toggle_play();
        } else {
            shell.navigate(Route::Music);
        }
        ui.ctx().request_repaint();
    }
    y += hero_h + 10.0;

    // 3. Modular 2×2 Bento Grid (Reader, Manga, Recall, Dict)
    let gap = 10.0;
    let tile_w = (w - gap) * 0.5;
    let tile_h = if compact { 76.0 } else { 96.0 };
    let modules = [
        ("aeon-mod-reader", "READER", "EPUB / TXT", "V1", Route::Reader),
        ("aeon-mod-manga", "MANGA", "CBZ / RTL", "V1", Route::Manga),
        ("aeon-mod-recall", "RECALL", "Anki SRS", "V1.1", Route::Placeholder("RECALL")),
        ("aeon-mod-dict", "DICT", "JMdict Offline", "V1.1", Route::Placeholder("DICT")),
    ];
    for (i, (id, heading, subtitle, tag, route)) in modules.into_iter().enumerate() {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let r = Rect::from_min_size(pos2(x + col * (tile_w + gap), y + row * (tile_h + gap)), vec2(tile_w, tile_h));
        p.rect_filled(r, theme::RADIUS_CARD, theme::SURFACE);
        p.rect_stroke(r, theme::RADIUS_CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        let tag_col = if tag == "V1" { theme::COPPER } else { theme::INK_MUTED };
        p.text(pos2(r.right() - 12.0, r.top() + 16.0), Align2::RIGHT_CENTER, tag, app_theme::regular(10.0), tag_col);
        dot_font::paint(p, pos2(r.left() + 12.0, r.bottom() - 40.0), heading, 1.85, theme::INK);
        p.text(pos2(r.left() + 12.0, r.bottom() - 16.0), Align2::LEFT_CENTER, subtitle, app_theme::regular(11.0), theme::INK_SECONDARY);
        if ui.interact(r, ui.scope_id().with(id), Sense::click()).clicked() {
            shell.navigate(route);
            ui.ctx().request_repaint();
        }
    }
    y += tile_h * 2.0 + gap + 10.0;

    // 4. Bottom Utility Row (iOS Drop + Settings)
    let util_h = 44.0;
    if y + util_h <= area.bottom() - 4.0 {
        let utils = [
            ("aeon-mod-drop", crate::tr!("aeon-ios-drop"), "QR", Route::Drop),
            ("aeon-mod-settings", crate::tr!("aeon-settings"), "SYS", Route::Settings),
        ];
        for (i, (id, label, badge, route)) in utils.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(x + i as f32 * (tile_w + gap), y), vec2(tile_w, util_h));
            p.rect_filled(r, theme::RADIUS_CARD, theme::SURFACE);
            p.rect_stroke(r, theme::RADIUS_CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
            p.text(pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, label, app_theme::semibold(12.0), theme::INK);
            p.text(pos2(r.right() - 12.0, r.center().y), Align2::RIGHT_CENTER, badge, app_theme::regular(10.0), if i == 0 { theme::COPPER } else { theme::INK_SECONDARY });
            if ui.interact(r, ui.scope_id().with(id), Sense::click()).clicked() {
                shell.navigate(route);
                ui.ctx().request_repaint();
            }
        }
    }
}
