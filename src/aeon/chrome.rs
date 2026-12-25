//! Persistent industrial shell chrome: Status Bar, Quick Settings sheet,
//! Persistent Mini-Player, Pocket Lock / Screen-Off overlay, and Critical safety modal.

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::health::{HealthSnapshot, PolicyFlags, ThermalTier};
use super::{AeonShell, Route, dot_font, theme};
use crate::theme::{self as app_theme, icon};
use crate::ui::{App, widgets};

/// Paint the persistent 28 px top status bar. Clicking anywhere toggles Quick Settings.
pub fn status_bar(shell: &mut AeonShell, ui: &mut Ui, rect: Rect, policy: PolicyFlags) {
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::CANVAS);
    p.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, theme::ELEVATED));

    let resp = ui.interact(rect, ui.scope_id().with("aeon-status-bar"), Sense::click());
    if resp.clicked() && !shell.locked() && !policy.must_shutdown {
        shell.quick_settings = !shell.quick_settings;
        ui.ctx().request_repaint();
    }

    let snap = shell.health.snapshot;
    let left_x = rect.left() + 12.0;
    let cy = rect.center().y;
    let time_str = local_hhmm();
    p.text(pos2(left_x, cy), Align2::LEFT_CENTER, &time_str, app_theme::semibold(11.0), theme::INK);

    if shell.health.battery_saver {
        let badge = Rect::from_min_size(pos2(left_x + 42.0, cy - 7.0), vec2(28.0, 14.0));
        p.rect_stroke(badge, 3.0, Stroke::new(1.0, theme::INK_SECONDARY), StrokeKind::Inside);
        p.text(badge.center(), Align2::CENTER_CENTER, "ECO", app_theme::regular(9.0), theme::INK);
    }

    // Right-aligned telemetry: [Thermal] [Net] [Battery]
    let mut rx = rect.right() - 12.0;
    let batt_str = match snap.batt_percent {
        Some(pct) if snap.charge_inhibited => format!("|| {pct}%"),
        Some(pct) if snap.charging => format!("+ {pct}%"),
        Some(pct) => format!("{pct}%"),
        None => "--%".to_owned(),
    };
    let batt_col = if snap.batt_percent.is_some_and(|b| b <= 15) {
        theme::ERROR
    } else if snap.charge_inhibited {
        theme::WARNING
    } else {
        theme::INK
    };
    let batt_galley = p.layout_no_wrap(batt_str, app_theme::regular(11.0), batt_col);
    rx -= batt_galley.size().x;
    p.galley(pos2(rx, cy - batt_galley.size().y * 0.5), batt_galley, batt_col);

    rx -= 10.0;
    let (net_str, net_col) = if shell.health.offline_mode {
        ("OFFLINE", theme::WARNING)
    } else {
        ("WIFI", theme::INK_SECONDARY)
    };
    let net_galley = p.layout_no_wrap(net_str.to_owned(), app_theme::regular(10.5), net_col);
    rx -= net_galley.size().x;
    p.galley(pos2(rx, cy - net_galley.size().y * 0.5), net_galley, net_col);

    if policy.tier != ThermalTier::Normal {
        rx -= 8.0;
        let t_str = snap.soc_temp_c.map_or_else(|| policy.tier.label().to_owned(), |c| format!("{:.0}°C", c));
        let bg = if policy.tier == ThermalTier::Critical { theme::ERROR } else { theme::WARNING };
        let g = p.layout_no_wrap(t_str, app_theme::semibold(10.0), theme::CANVAS);
        let w = g.size().x + 10.0;
        rx -= w;
        let pill = Rect::from_min_size(pos2(rx, cy - 7.5), vec2(w, 15.0));
        p.rect_filled(pill, 7.5, bg);
        p.galley(pos2(pill.center().x - g.size().x * 0.5, pill.center().y - g.size().y * 0.5), g, theme::CANVAS);
    }
}

/// Paint the persistent Mini-Player docked at the bottom of Launcher / Library / Settings.
pub fn mini_player(shell: &mut AeonShell, app: &mut App, ui: &mut Ui, rect: Rect) {
    if paint_mini_player(app, ui, rect, "aeon-mini") {
        shell.music.view = super::music::MusicView::NowPlaying;
        shell.navigate(Route::Music);
        ui.ctx().request_repaint();
    }
}

/// Paint the persistent Mini-Player inside Music browse tabs (opens full-focus Now Playing).
pub fn mini_player_for_music(music: &mut super::music::MusicState, app: &mut App, ui: &mut Ui, rect: Rect) {
    if paint_mini_player(app, ui, rect, "aeon-m-mini") {
        music.view = super::music::MusicView::NowPlaying;
        ui.ctx().request_repaint();
    }
}

fn paint_mini_player(app: &mut App, ui: &mut Ui, rect: Rect, salt: &str) -> bool {
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::SURFACE);
    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, theme::BORDER));

    let track = app.aeon_playing_track().cloned();
    let playing = app.aeon_is_playing();
    let progress = app.aeon_progress();
    let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 2.0));
    p.rect_filled(bar, 0.0, theme::ELEVATED);
    if progress > 0.0 {
        p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * progress, 2.0)), 0.0, theme::COPPER);
    }

    let btn_r = Rect::from_center_size(pos2(rect.right() - 30.0, rect.center().y + 1.0), vec2(38.0, 38.0));
    let info_r = Rect::from_min_max(pos2(rect.left() + 12.0, rect.top() + 4.0), pos2(btn_r.left() - 8.0, rect.bottom() - 2.0));
    let opened = ui.interact(info_r, ui.scope_id().with((salt, "open")), Sense::click()).clicked();

    let art_r = Rect::from_center_size(pos2(info_r.left() + 18.0, info_r.center().y), vec2(34.0, 34.0));
    p.rect_filled(art_r, 7.0, theme::CANVAS);
    p.rect_stroke(art_r, 7.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    if let Some(t) = &track {
        widgets::paint_song_cover(ui, art_r.shrink(1.0), t, 6.0);
    } else {
        widgets::icon_at(ui, art_r.center(), icon::MUSIC, 16.0, theme::INK_SECONDARY);
    }

    let title = track.as_ref().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let sub = track.as_ref().map_or_else(|| crate::tr!("aeon-empty-player").to_owned(), |t| t.artist_line());
    let text_x = art_r.right() + 10.0;
    let text_w = (info_r.right() - text_x).max(20.0);
    let _ = widgets::text_at_elided(ui, pos2(text_x, rect.top() + 10.0), title, app_theme::semibold(12.5), theme::INK, text_w);
    let _ = widgets::text_at_elided(ui, pos2(text_x, rect.top() + 28.0), &sub, app_theme::regular(11.0), theme::INK_SECONDARY, text_w);

    let play_resp = ui.interact(btn_r, ui.scope_id().with((salt, "play")), Sense::click());
    p.circle_filled(btn_r.center(), 19.0, theme::INK);
    widgets::icon_at(ui, btn_r.center(), if playing { icon::PAUSE } else { icon::PLAY }, 16.0, theme::CANVAS);
    if play_resp.clicked() && track.is_some() {
        app.aeon_toggle_play();
        ui.ctx().request_repaint();
    }
    opened
}

/// Quick Settings overlay sheet (Brightness, Volume, Offline, Eco, Pocket Lock, Screen-Off, Thermal readout).
pub fn quick_settings_overlay(shell: &mut AeonShell, app: &mut App, ui: &mut Ui, area: Rect, policy: PolicyFlags) {
    let p = ui.painter();
    p.rect_filled(area, 0.0, Color32::from_rgba_unmultiplied(10, 11, 11, 232));

    let sheet_h = (area.height() * 0.72).min(380.0);
    let sheet = Rect::from_min_size(area.min, vec2(area.width(), sheet_h));
    let backdrop = Rect::from_min_max(pos2(area.left(), sheet.bottom()), area.max);
    if ui.interact(backdrop, ui.scope_id().with("aeon-qs-backdrop"), Sense::click()).clicked() {
        shell.quick_settings = false;
        return;
    }

    p.rect_filled(sheet, 0.0, theme::SURFACE);
    p.line_segment([sheet.left_bottom(), sheet.right_bottom()], Stroke::new(1.0, theme::BORDER));

    let x = sheet.left() + theme::PAD;
    let w = sheet.width() - theme::PAD * 2.0;
    let mut y = sheet.top() + 14.0;

    dot_font::paint(p, pos2(x, y), "SYSTEM", 2.1, theme::INK);
    let close_r = Rect::from_min_size(pos2(sheet.right() - theme::PAD - 34.0, y - 6.0), vec2(34.0, 28.0));
    p.rect_filled(close_r, 14.0, theme::CANVAS);
    p.rect_stroke(close_r, 14.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    widgets::icon_at(ui, close_r.center(), icon::X, 14.0, theme::INK);
    if ui.interact(close_r, ui.scope_id().with("aeon-qs-close"), Sense::click()).clicked() {
        shell.quick_settings = false;
        return;
    }
    y += 28.0;

    // Live Thermal & Battery Telemetry Card
    let snap = shell.health.snapshot;
    let card_h = if snap.charge_inhibited || policy.tier >= ThermalTier::Hot { 54.0 } else { 36.0 };
    let card = Rect::from_min_size(pos2(x, y), vec2(w, card_h));
    let border_col = if policy.tier != ThermalTier::Normal || snap.charge_inhibited { theme::WARNING } else { theme::BORDER };
    p.rect_filled(card, theme::RADIUS_ROW, theme::CANVAS);
    p.rect_stroke(card, theme::RADIUS_ROW, Stroke::new(1.0, border_col), StrokeKind::Inside);
    let soc = snap.soc_temp_c.map_or_else(|| "--".to_owned(), |c| format!("{:.0}°C", c));
    let batt = snap.batt_temp_c.map_or_else(|| "--".to_owned(), |c| format!("{:.0}°C", c));
    p.text(pos2(card.left() + 10.0, card.top() + 18.0), Align2::LEFT_CENTER, format!("SOC {soc}  ·  BATT {batt}"), app_theme::regular(11.0), theme::INK);
    p.text(pos2(card.right() - 10.0, card.top() + 18.0), Align2::RIGHT_CENTER, policy.tier.label(), app_theme::semibold(11.0), if policy.tier == ThermalTier::Normal { theme::INK } else { theme::WARNING });
    if snap.charge_inhibited {
        p.text(pos2(card.left() + 10.0, card.top() + 38.0), Align2::LEFT_CENTER, crate::tr!("aeon-charge-paused"), app_theme::regular(10.5), theme::WARNING);
    } else if policy.tier >= ThermalTier::Hot {
        p.text(pos2(card.left() + 10.0, card.top() + 38.0), Align2::LEFT_CENTER, crate::tr!("aeon-thermal-shed"), app_theme::regular(10.5), theme::WARNING);
    }
    y += card_h + 12.0;

    // Brightness + Volume interactive bars
    let max_b = policy.brightness_cap_pct;
    if shell.brightness_pct > max_b {
        shell.brightness_pct = max_b;
    }
    if let Some(next_b) = horizontal_bar(ui, pos2(x, y), w, "aeon-bright", crate::tr!("aeon-brightness"), shell.brightness_pct, max_b) {
        shell.brightness_pct = next_b;
        shell.save_setting("brightness", &next_b.to_string());
    }
    y += 44.0;

    let vol_pct = (app.aeon_volume() * 100.0).round().clamp(0.0, 100.0) as u8;
    if let Some(next_v) = horizontal_bar(ui, pos2(x, y), w, "aeon-vol", crate::tr!("aeon-volume"), vol_pct, 100) {
        app.aeon_set_volume(f32::from(next_v) / 100.0);
    }
    y += 48.0;

    // 2×2 Toggle Grid
    let gap = 8.0;
    let tile_w = (w - gap) * 0.5;
    let tile_h = 44.0;
    let toggles = [
        ("aeon-qs-offline", crate::tr!("aeon-offline-mode"), shell.health.offline_mode),
        ("aeon-qs-eco", crate::tr!("aeon-battery-saver"), shell.health.battery_saver),
        ("aeon-qs-lock", crate::tr!("aeon-pocket-lock"), shell.pocket_lock),
        ("aeon-qs-screenoff", crate::tr!("aeon-screen-off"), shell.screen_off),
    ];
    for (i, (id, label, active)) in toggles.into_iter().enumerate() {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let r = Rect::from_min_size(pos2(x + col * (tile_w + gap), y + row * (tile_h + gap)), vec2(tile_w, tile_h));
        let fill = if active { theme::INK } else { theme::ELEVATED };
        let fg = if active { theme::CANVAS } else { theme::INK };
        p.rect_filled(r, theme::RADIUS_ROW, fill);
        p.rect_stroke(r, theme::RADIUS_ROW, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        p.text(r.center(), Align2::CENTER_CENTER, label, app_theme::semibold(12.0), fg);
        if ui.interact(r, ui.scope_id().with(id), Sense::click()).clicked() {
            match i {
                0 => {
                    shell.health.offline_mode = !shell.health.offline_mode;
                    shell.save_setting("offline_mode", if shell.health.offline_mode { "1" } else { "0" });
                }
                1 => {
                    shell.health.battery_saver = !shell.health.battery_saver;
                    shell.save_setting("battery_saver", if shell.health.battery_saver { "1" } else { "0" });
                }
                2 => {
                    shell.pocket_lock = true;
                    shell.quick_settings = false;
                }
                _ => {
                    shell.screen_off = true;
                    shell.quick_settings = false;
                }
            }
            ui.ctx().request_repaint();
        }
    }
}

/// Pocket Lock / Screen-Off Audio minimal 0-Hz overlay.
pub fn locked_overlay(shell: &mut AeonShell, app: &App, ui: &mut Ui, area: Rect) {
    let p = ui.painter();
    p.rect_filled(area, 0.0, theme::LOCK_BG);
    let header = if shell.screen_off {
        crate::tr!("aeon-screen-off-banner")
    } else {
        crate::tr!("aeon-pocket-lock-banner")
    };
    p.text(pos2(area.center().x, area.top() + 34.0), Align2::CENTER_CENTER, header, app_theme::regular(10.5), theme::INK_MUTED);

    let time_str = local_hhmm();
    let clock_sz = dot_font::measure(&time_str, 5.0);
    dot_font::paint(p, pos2(area.center().x - clock_sz.x * 0.5, area.center().y - 54.0), &time_str, 5.0, theme::INK);

    let track = app.aeon_playing_track().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let prefix = if app.aeon_is_playing() { "▶ " } else { "|| " };
    let _ = widgets::text_at_elided(
        ui,
        pos2(area.left() + 24.0, area.center().y + 4.0),
        &format!("{prefix}{track}"),
        app_theme::regular(12.5),
        theme::COPPER,
        area.width() - 48.0,
    );

    let batt = shell.health.snapshot.batt_percent.map_or_else(|| "--%".to_owned(), |b| format!("{b}%"));
    let vol = (app.aeon_volume() * 100.0).round() as u8;
    p.text(pos2(area.center().x, area.center().y + 34.0), Align2::CENTER_CENTER, format!("BATT {batt}  ·  VOL {vol}%"), app_theme::regular(11.0), theme::INK_SECONDARY);

    let unlock_r = Rect::from_center_size(pos2(area.center().x, area.bottom() - 46.0), vec2(190.0, 44.0));
    p.rect_filled(unlock_r, 22.0, theme::SURFACE);
    p.rect_stroke(unlock_r, 22.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(unlock_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-unlock-hint"), app_theme::regular(11.5), theme::INK);
    if ui.interact(unlock_r, ui.scope_id().with("aeon-unlock-btn"), Sense::click()).clicked() {
        shell.pocket_lock = false;
        shell.screen_off = false;
        ui.ctx().request_repaint();
    }
}

/// Full-screen red Critical Thermal / Low-Battery safety modal.
pub fn critical_modal(shell: &mut AeonShell, ui: &mut Ui, area: Rect) {
    let p = ui.painter();
    p.rect_filled(area, 0.0, Color32::from_rgba_unmultiplied(10, 11, 11, 245));
    let card = Rect::from_center_size(area.center(), vec2(area.width() - 32.0, 220.0));
    p.rect_filled(card, theme::RADIUS_CARD, theme::SURFACE);
    p.rect_stroke(card, theme::RADIUS_CARD, Stroke::new(2.0, theme::ERROR), StrokeKind::Inside);

    let temp_label = shell.health.snapshot.soc_temp_c.map_or_else(|| "LOW".to_owned(), |c| format!("{:.0}°C", c));
    let sz = dot_font::measure(&temp_label, 3.2);
    dot_font::paint(p, pos2(card.center().x - sz.x * 0.5, card.top() + 24.0), &temp_label, 3.2, theme::ERROR);
    p.text(pos2(card.center().x, card.top() + 72.0), Align2::CENTER_CENTER, crate::tr!("aeon-critical-title"), app_theme::semibold(13.0), theme::ERROR);
    p.text(pos2(card.center().x, card.top() + 98.0), Align2::CENTER_CENTER, crate::tr!("aeon-critical-body"), app_theme::regular(11.5), theme::INK_SECONDARY);
    p.text(pos2(card.center().x, card.top() + 132.0), Align2::CENTER_CENTER, format!("00:{:02}", shell.critical_countdown()), app_theme::semibold(22.0), theme::INK);

    let reset_r = Rect::from_center_size(pos2(card.center().x, card.bottom() - 32.0), vec2(card.width() - 36.0, 40.0));
    p.rect_filled(reset_r, 20.0, theme::ERROR);
    p.text(reset_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-critical-cooldown"), app_theme::semibold(12.0), theme::CANVAS);
    if ui.interact(reset_r, ui.scope_id().with("aeon-critical-reset"), Sense::click()).clicked() {
        shell.health.apply_override(HealthSnapshot { soc_temp_c: Some(48.0), batt_temp_c: Some(33.0), batt_percent: Some(78), charging: false, charge_inhibited: false }, std::time::Instant::now());
        shell.critical_started = None;
        ui.ctx().request_repaint();
    }
}

fn horizontal_bar(ui: &Ui, at: Pos2, width: f32, id: &str, label: &str, value: u8, max: u8) -> Option<u8> {
    let p = ui.painter();
    p.text(pos2(at.x, at.y + 8.0), Align2::LEFT_CENTER, label, app_theme::regular(11.0), theme::INK_SECONDARY);
    p.text(pos2(at.x + width, at.y + 8.0), Align2::RIGHT_CENTER, format!("{value}%"), app_theme::regular(11.0), theme::INK);
    let hit = Rect::from_min_size(pos2(at.x, at.y + 16.0), vec2(width, 24.0));
    let track = Rect::from_min_size(pos2(at.x, at.y + 26.0), vec2(width, 4.0));
    p.rect_filled(track, 2.0, theme::BORDER);
    let frac = (f32::from(value) / 100.0).clamp(0.0, 1.0);
    p.rect_filled(Rect::from_min_size(track.min, vec2(track.width() * frac, 4.0)), 2.0, theme::COPPER);
    let resp = ui.interact(hit, ui.scope_id().with(id), Sense::click_and_drag());
    if (resp.clicked() || resp.dragged())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let raw = (((pos.x - track.left()) / track.width()).clamp(0.0, 1.0) * 100.0).round() as u8;
        return Some(raw.min(max));
    }
    None
}

pub fn local_hhmm() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    #[cfg(unix)]
    {
        let t = secs as libc::time_t;
        let mut tm = std::mem::MaybeUninit::<libc::tm>::zeroed();
        // SAFETY: `t` and `tm` are valid stack pointers for `localtime_r`.
        let ptr = unsafe { libc::localtime_r(&t, tm.as_mut_ptr()) };
        if !ptr.is_null() {
            // SAFETY: `localtime_r` initialized `tm` when returning non-null.
            let tm = unsafe { tm.assume_init() };
            return format!("{:02}:{:02}", tm.tm_hour, tm.tm_min);
        }
    }
    let mins = (secs / 60) % (24 * 60);
    format!("{:02}:{:02}", mins / 60, mins % 60)
}
