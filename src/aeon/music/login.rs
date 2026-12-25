//! Full on-device YouTube Music WebKitGTK login modal with thermal & offline guards.

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::MusicState;
use crate::aeon::health::PolicyFlags;
use crate::aeon::{AeonShell, dot_font, theme};
use crate::theme as app_theme;
use crate::ui::App;

pub fn show(
    shell: &AeonShell,
    music: &mut MusicState,
    app: &mut App,
    ui: &mut Ui,
    area: Rect,
    policy: PolicyFlags,
) {
    let p = ui.painter();
    p.rect_filled(area, 0.0, theme::CANVAS);

    let pad = theme::PAD;
    let x = area.left() + pad;
    let w = area.width() - pad * 2.0;

    // Header
    dot_font::paint(p, pos2(x, area.top() + 18.0), "YTM LOGIN", 2.0, theme::INK);
    let close_r = Rect::from_min_size(pos2(area.right() - pad - 64.0, area.top() + 12.0), vec2(64.0, 28.0));
    p.rect_filled(close_r, 14.0, theme::SURFACE);
    p.rect_stroke(close_r, 14.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(close_r.center(), Align2::CENTER_CENTER, crate::tr!("ui-close"), app_theme::regular(11.0), theme::INK_SECONDARY);
    if ui.interact(close_r, ui.scope_id().with("aeon-login-close"), Sense::click()).clicked() {
        music.login_modal = false;
        ui.ctx().request_repaint();
        return;
    }
    p.line_segment([pos2(x, area.top() + 48.0), pos2(x + w, area.top() + 48.0)], Stroke::new(1.0, theme::BORDER));

    let card = Rect::from_center_size(area.center(), vec2(w, 210.0));
    p.rect_filled(card, theme::RADIUS_CARD, theme::SURFACE);
    p.rect_stroke(card, theme::RADIUS_CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);

    let logged_in = app.aeon_logged_in();
    let signing_in = app.aeon_signing_in();
    let blocked_offline = shell.health.offline_mode;
    let blocked_thermal = !policy.allow_heavy_modal && !blocked_offline;

    if signing_in {
        let sz = dot_font::measure("ACTIVE", 2.4);
        dot_font::paint(p, pos2(card.center().x - sz.x * 0.5, card.top() + 34.0), "ACTIVE", 2.4, theme::COPPER);
        p.text(pos2(card.center().x, card.center().y + 4.0), Align2::CENTER_CENTER, crate::tr!("aeon-login-webview-active"), app_theme::semibold(12.5), theme::INK);
        p.text(pos2(card.center().x, card.center().y + 28.0), Align2::CENTER_CENTER, crate::tr!("aeon-login-teardown-note"), app_theme::regular(11.0), theme::INK_SECONDARY);
    } else if logged_in {
        let sz = dot_font::measure("OK", 3.4);
        dot_font::paint(p, pos2(card.center().x - sz.x * 0.5, card.top() + 26.0), "OK", 3.4, theme::COPPER);
        p.text(pos2(card.center().x, card.top() + 74.0), Align2::CENTER_CENTER, crate::tr!("aeon-login-signed-in"), app_theme::semibold(13.0), theme::INK);
        p.text(pos2(card.center().x, card.top() + 98.0), Align2::CENTER_CENTER, crate::tr!("aeon-login-teardown-note"), app_theme::regular(11.0), theme::INK_SECONDARY);

        let done_r = Rect::from_center_size(pos2(card.center().x, card.bottom() - 62.0), vec2(card.width() - 32.0, 38.0));
        p.rect_filled(done_r, 19.0, theme::INK);
        p.text(done_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-login-continue"), app_theme::semibold(12.0), theme::CANVAS);
        if ui.interact(done_r, ui.scope_id().with("aeon-login-done"), Sense::click()).clicked() {
            music.login_modal = false;
            ui.ctx().request_repaint();
        }

        let out_r = Rect::from_center_size(pos2(card.center().x, card.bottom() - 20.0), vec2(card.width() - 32.0, 32.0));
        p.text(out_r.center(), Align2::CENTER_CENTER, crate::tr!("settings-sign-out"), app_theme::regular(11.5), theme::ERROR);
        if ui.interact(out_r, ui.scope_id().with("aeon-login-out"), Sense::click()).clicked() {
            app.aeon_sign_out();
            ui.ctx().request_repaint();
        }
    } else {
        p.text(pos2(card.left() + 16.0, card.top() + 26.0), Align2::LEFT_CENTER, crate::tr!("aeon-login-title"), app_theme::semibold(14.0), theme::INK);
        p.text(pos2(card.left() + 16.0, card.top() + 52.0), Align2::LEFT_CENTER, crate::tr!("aeon-login-teardown-note"), app_theme::regular(11.0), theme::INK_SECONDARY);

        if blocked_offline {
            p.text(pos2(card.left() + 16.0, card.top() + 92.0), Align2::LEFT_CENTER, crate::tr!("aeon-login-offline-block"), app_theme::semibold(11.5), theme::WARNING);
        } else if blocked_thermal {
            p.text(pos2(card.left() + 16.0, card.top() + 92.0), Align2::LEFT_CENTER, crate::tr!("aeon-login-thermal-block"), app_theme::semibold(11.5), theme::ERROR);
        }

        let can_launch = !blocked_offline && !blocked_thermal;
        let btn_r = Rect::from_center_size(pos2(card.center().x, card.bottom() - 34.0), vec2(card.width() - 32.0, 42.0));
        p.rect_filled(btn_r, 21.0, if can_launch { theme::INK } else { theme::ELEVATED });
        p.text(btn_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-login-launch"), app_theme::semibold(12.0), if can_launch { theme::CANVAS } else { theme::INK_MUTED });
        if can_launch && ui.interact(btn_r, ui.scope_id().with("aeon-login-go"), Sense::click()).clicked() {
            app.aeon_start_sign_in(ui.ctx());
            ui.ctx().request_repaint();
        }
    }

    p.text(pos2(area.center().x, area.bottom() - 18.0), Align2::CENTER_CENTER, crate::tr!("aeon-login-offline-ok"), app_theme::regular(10.5), theme::INK_MUTED);
}
