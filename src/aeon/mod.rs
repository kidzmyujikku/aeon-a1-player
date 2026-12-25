//! aeon A1 embedded pocket companion shell (Option A modular single-process architecture).

pub mod chrome;
pub mod dot_font;
pub mod health;
pub mod input;
pub mod launcher;
pub mod storage;
pub mod theme;

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use self::health::ThermalPolicyEngine;
use self::input::InputAction;
use self::storage::AeonStore;
use crate::theme as app_theme;
use crate::ui::App;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Launcher,
    Music,
    Reader,
    Manga,
    Drop,
    Settings,
    Placeholder(&'static str),
}

pub struct AeonShell {
    pub route: Route,
    pub quick_settings: bool,
    pub pocket_lock: bool,
    pub screen_off: bool,
    pub brightness_pct: u8,
    pub health: ThermalPolicyEngine,
    pub store: Option<AeonStore>,
    pub critical_started: Option<Instant>,
    critical_flushed: bool,
}

impl AeonShell {
    fn new() -> Self {
        let store = AeonStore::open_default();
        let mut health = ThermalPolicyEngine::from_env();
        let mut brightness_pct = 72;
        if let Some(s) = &store {
            if let Some(b) = s.get_setting("brightness").and_then(|v| v.parse::<u8>().ok()) {
                brightness_pct = b.clamp(10, 100);
            }
            health.offline_mode = s.get_setting("offline_mode").as_deref() == Some("1");
            health.battery_saver = s.get_setting("battery_saver").as_deref() == Some("1");
        }
        Self {
            route: Route::Launcher,
            quick_settings: false,
            pocket_lock: false,
            screen_off: false,
            brightness_pct,
            health,
            store,
            critical_started: None,
            critical_flushed: false,
        }
    }

    pub fn locked(&self) -> bool {
        self.pocket_lock || self.screen_off
    }

    pub fn navigate(&mut self, next: Route) {
        if self.route != next {
            self.flush_storage();
            self.route = next;
        }
    }

    pub fn save_setting(&self, key: &str, value: &str) {
        if let Some(s) = &self.store {
            s.set_setting(key, value);
        }
    }

    pub fn flush_storage(&self) {
        if let Some(s) = &self.store {
            s.flush();
        }
    }

    pub fn critical_countdown(&self) -> u64 {
        let elapsed = self.critical_started.map_or(0, |t| t.elapsed().as_secs());
        10u64.saturating_sub(elapsed)
    }

    /// True only when the UI legitimately needs a 1-Hz tick; otherwise 0 Hz static idle.
    pub fn needs_1hz_repaint(&self, playing_or_buffering: bool) -> bool {
        if self.critical_started.is_some() {
            return true;
        }
        if self.locked() {
            return false;
        }
        matches!(self.route, Route::Music) && playing_or_buffering
    }
}

fn shell_lock() -> &'static Mutex<AeonShell> {
    static SHELL: OnceLock<Mutex<AeonShell>> = OnceLock::new();
    SHELL.get_or_init(|| Mutex::new(AeonShell::new()))
}

/// Query by `src/ui/mod.rs` to enforce the 0-Hz idle / 1-Hz active embedded repaint gate.
pub fn needs_1hz_repaint(playing_or_buffering: bool) -> bool {
    shell_lock()
        .lock()
        .map(|s| s.needs_1hz_repaint(playing_or_buffering))
        .unwrap_or(false)
}

/// Flush SQLite progress atomically on application exit.
pub fn flush_on_exit() {
    if let Ok(s) = shell_lock().lock() {
        s.flush_storage();
    }
}

/// Entry point invoked from `App::update` when `AEON_EMBEDDED=1`.
pub fn show(app: &mut App, ui: &mut Ui) {
    let area = ui.max_rect();
    ui.painter().rect_filled(area, 0.0, theme::CANVAS);

    let Ok(mut shell) = shell_lock().lock() else {
        return;
    };

    let now = Instant::now();
    let poll_interval = if shell.locked() { Duration::from_secs(30) } else { Duration::from_secs(5) };
    shell.health.maybe_poll(now, poll_interval);
    let policy = shell.health.policy();

    // Critical thermal / battery safety gate: pause audio + flush SQLite atomically.
    if policy.must_shutdown {
        if shell.critical_started.is_none() {
            shell.critical_started = Some(now);
            shell.critical_flushed = false;
        }
        if !shell.critical_flushed {
            if app.aeon_is_playing() {
                app.aeon_toggle_play();
            }
            shell.flush_storage();
            shell.critical_flushed = true;
        }
        chrome::critical_modal(&mut shell, ui, area);
        return;
    }
    shell.critical_started = None;
    shell.critical_flushed = false;

    // Physical controls (keyboard simulator in desktop/QEMU; evdev/GPIO later).
    let raw_inputs = input::poll_keyboard_simulator(ui.ctx(), app.aeon_search_focused());
    for act in raw_inputs {
        let effective = if shell.locked() { input::filter_locked(act) } else { Some(act) };
        if let Some(a) = effective {
            dispatch_input(&mut shell, app, ui.ctx(), a);
        }
    }

    if shell.locked() {
        chrome::locked_overlay(&mut shell, app, ui, area);
        return;
    }

    let status_r = Rect::from_min_size(area.min, vec2(area.width(), theme::STATUS_BAR_H));
    chrome::status_bar(&mut shell, ui, status_r, policy);

    let show_mini = !matches!(shell.route, Route::Launcher | Route::Music);
    let body_bottom = if show_mini { area.bottom() - theme::MINI_PLAYER_H } else { area.bottom() };
    let body_r = Rect::from_min_max(pos2(area.left(), status_r.bottom()), pos2(area.right(), body_bottom));

    match shell.route {
        Route::Launcher => launcher::show(&mut shell, app, ui, body_r, policy),
        Route::Music => {
            // Slice 1 delegates to existing embedded music view; Slice 2 upgrades to full industrial YTM UI.
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt("aeon-music-host").max_rect(body_r));
            crate::ui::embedded::show(app, &mut child);
            // Compact back pill to Launcher in top-left of music host.
            let back_r = Rect::from_min_size(pos2(body_r.left() + 8.0, body_r.top() + 4.0), vec2(58.0, 26.0));
            ui.painter().rect_filled(back_r, 13.0, theme::SURFACE);
            ui.painter().rect_stroke(back_r, 13.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
            ui.painter().text(back_r.center(), Align2::CENTER_CENTER, "← HOME", app_theme::regular(10.0), theme::INK_SECONDARY);
            if ui.interact(back_r, ui.scope_id().with("aeon-music-back"), Sense::click()).clicked() {
                shell.navigate(Route::Launcher);
                ui.ctx().request_repaint();
            }
        }
        Route::Reader => placeholder_screen(&mut shell, ui, body_r, "READER", crate::tr!("aeon-slice-reader")),
        Route::Manga => placeholder_screen(&mut shell, ui, body_r, "MANGA", crate::tr!("aeon-slice-manga")),
        Route::Drop => placeholder_screen(&mut shell, ui, body_r, "DROP", crate::tr!("aeon-slice-drop")),
        Route::Settings => settings_preview(&mut shell, app, ui, body_r, policy),
        Route::Placeholder(title) => placeholder_screen(&mut shell, ui, body_r, title, crate::tr!("aeon-v11-planned")),
    }

    if show_mini {
        let mini_r = Rect::from_min_max(pos2(area.left(), body_bottom), area.max);
        chrome::mini_player(&mut shell, app, ui, mini_r);
    }

    if shell.quick_settings {
        let overlay_r = Rect::from_min_max(pos2(area.left(), status_r.bottom()), area.max);
        chrome::quick_settings_overlay(&mut shell, app, ui, overlay_r, policy);
    }
}

fn dispatch_input(shell: &mut AeonShell, app: &mut App, ctx: &egui::Context, action: InputAction) {
    match action {
        InputAction::Side3Long => {
            shell.pocket_lock = !shell.pocket_lock;
            shell.screen_off = false;
        }
        InputAction::Side3Short => {
            if shell.quick_settings {
                shell.quick_settings = false;
            } else {
                shell.navigate(Route::Launcher);
            }
        }
        InputAction::RotaryCw => {
            let v = (app.aeon_volume() + 0.05).clamp(0.0, 1.0);
            app.aeon_set_volume(v);
        }
        InputAction::RotaryCcw => {
            let v = (app.aeon_volume() - 0.05).clamp(0.0, 1.0);
            app.aeon_set_volume(v);
        }
        InputAction::RotaryPress => {
            if app.aeon_playing_track().is_some() {
                app.aeon_toggle_play();
            }
        }
        InputAction::Side1 => app.aeon_prev(),
        InputAction::Side2 => app.aeon_next(),
    }
    ctx.request_repaint();
}

fn placeholder_screen(shell: &mut AeonShell, ui: &mut Ui, area: Rect, heading: &str, message: &str) {
    let p = ui.painter();
    let back_r = Rect::from_min_size(pos2(area.left() + theme::PAD, area.top() + 12.0), vec2(66.0, 32.0));
    p.rect_filled(back_r, 16.0, theme::SURFACE);
    p.rect_stroke(back_r, 16.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(back_r.center(), Align2::CENTER_CENTER, "← HOME", app_theme::regular(10.5), theme::INK);
    if ui.interact(back_r, ui.scope_id().with(("aeon-ph-back", heading)), Sense::click()).clicked() {
        shell.navigate(Route::Launcher);
        ui.ctx().request_repaint();
    }
    let sz = dot_font::measure(heading, 2.8);
    dot_font::paint(p, pos2(area.center().x - sz.x * 0.5, area.center().y - 34.0), heading, 2.8, theme::INK);
    p.text(pos2(area.center().x, area.center().y + 12.0), Align2::CENTER_CENTER, message, app_theme::regular(12.0), theme::INK_SECONDARY);
}

fn settings_preview(shell: &mut AeonShell, app: &App, ui: &mut Ui, area: Rect, policy: health::PolicyFlags) {
    let p = ui.painter();
    let x = area.left() + theme::PAD;
    let w = area.width() - theme::PAD * 2.0;
    let mut y = area.top() + 12.0;

    let back_r = Rect::from_min_size(pos2(x, y), vec2(66.0, 32.0));
    p.rect_filled(back_r, 16.0, theme::SURFACE);
    p.rect_stroke(back_r, 16.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(back_r.center(), Align2::CENTER_CENTER, "← HOME", app_theme::regular(10.5), theme::INK);
    if ui.interact(back_r, ui.scope_id().with("aeon-set-back"), Sense::click()).clicked() {
        shell.navigate(Route::Launcher);
        ui.ctx().request_repaint();
    }
    let sz = dot_font::measure("SETTINGS", 2.1);
    dot_font::paint(p, pos2(area.center().x - sz.x * 0.5, y + 8.0), "SETTINGS", 2.1, theme::INK);
    y += 46.0;

    let soc = shell.health.snapshot.soc_temp_c.map_or_else(|| "--".to_owned(), |c| format!("{:.0}°C", c));
    let batt = shell.health.snapshot.batt_percent.map_or_else(|| "--%".to_owned(), |b| format!("{b}%"));
    let vol = (app.aeon_volume() * 100.0).round() as u8;
    let rows = [
        ("Power & Thermal", format!("{} · SoC {soc} · Batt {batt}", policy.tier.label())),
        ("Network & Radio", if shell.health.offline_mode { "Offline Mode (Wi-Fi off)".to_owned() } else { "Online".to_owned() }),
        ("Display", format!("Brightness {}% · 0 Hz static idle", shell.brightness_pct)),
        ("Audio Output", format!("ALSA default · Vol {vol}%")),
        ("Controls", "Rotary: [ / ] / Enter · Side: ← / → / Esc / L".to_owned()),
        ("About aeon A1", "Fork of Aeri (ytm-rs) · GPL-3.0-only".to_owned()),
    ];
    for (i, (k, v)) in rows.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, y), vec2(w, 48.0));
        if r.bottom() > area.bottom() - 4.0 {
            break;
        }
        p.rect_filled(r, theme::RADIUS_ROW, theme::SURFACE);
        p.rect_stroke(r, theme::RADIUS_ROW, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        p.text(pos2(r.left() + 12.0, r.top() + 16.0), Align2::LEFT_CENTER, k, app_theme::semibold(12.0), theme::INK);
        p.text(pos2(r.left() + 12.0, r.top() + 33.0), Align2::LEFT_CENTER, v, app_theme::regular(11.0), theme::INK_SECONDARY);
        if ui.interact(r, ui.scope_id().with(("aeon-set-row", i)), Sense::click()).clicked() && i <= 2 {
            shell.quick_settings = true;
            ui.ctx().request_repaint();
        }
        y += 54.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repaint_gate_is_zero_hz_on_static_screens_and_locked_state() {
        let mut s = AeonShell {
            route: Route::Launcher,
            quick_settings: false,
            pocket_lock: false,
            screen_off: false,
            brightness_pct: 72,
            health: ThermalPolicyEngine::new(Box::new(health::MockHealthProvider::from_env_value("normal"))),
            store: None,
            critical_started: None,
            critical_flushed: false,
        };
        // Static Launcher: 0 Hz even while music plays in background.
        assert!(!s.needs_1hz_repaint(true));
        // Music visible + playing: 1 Hz.
        s.route = Route::Music;
        assert!(s.needs_1hz_repaint(true));
        assert!(!s.needs_1hz_repaint(false));
        // Pocket Lock / Screen Off: strictly 0 Hz even when Music is active.
        s.pocket_lock = true;
        assert!(!s.needs_1hz_repaint(true));
    }
}
