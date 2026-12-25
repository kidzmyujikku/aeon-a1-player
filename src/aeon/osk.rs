//! Compact 4-row touch On-Screen Keyboard (OSK) for portrait 4–5" screens.

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::theme;
use crate::theme as app_theme;

/// Outcome of one frame of the compact OSK.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OskEvent {
    pub changed: bool,
    pub submitted: bool,
    pub dismissed: bool,
}

const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];

/// Height required by the 4-row portrait OSK.
pub const OSK_HEIGHT: f32 = 166.0;

/// Draw the compact industrial OSK inside `rect` and apply taps directly to `buffer`.
pub fn show(ui: &mut Ui, rect: Rect, id_salt: &str, buffer: &mut String) -> OskEvent {
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::SURFACE);
    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, theme::BORDER));

    let mut ev = OskEvent::default();
    let pad = 6.0;
    let gap = 4.0;
    let key_h = 34.0;
    let mut y = rect.top() + 8.0;

    for (r_idx, row) in ROWS.iter().enumerate() {
        let count = row.len() as f32;
        let row_w = rect.width() - pad * 2.0;
        let key_w = (row_w - gap * (count - 1.0)) / count;
        for (c_idx, ch) in row.chars().enumerate() {
            let kr = Rect::from_min_size(pos2(rect.left() + pad + c_idx as f32 * (key_w + gap), y), vec2(key_w, key_h));
            let resp = ui.interact(kr, ui.scope_id().with((id_salt, r_idx, c_idx)), Sense::click());
            let fill = if resp.is_pointer_button_down_on() { theme::INK } else { theme::ELEVATED };
            let fg = if resp.is_pointer_button_down_on() { theme::CANVAS } else { theme::INK };
            p.rect_filled(kr, 6.0, fill);
            p.rect_stroke(kr, 6.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
            p.text(kr.center(), Align2::CENTER_CENTER, ch.to_string(), app_theme::regular(13.0), fg);
            if resp.clicked() {
                buffer.push(ch);
                ev.changed = true;
            }
        }
        y += key_h + gap;
    }

    // Bottom action row: [SPACE (3x)] [⌫ (1x)] [GO (1.4x)]
    let row_w = rect.width() - pad * 2.0;
    let unit = (row_w - gap * 2.0) / 5.4;
    let space_r = Rect::from_min_size(pos2(rect.left() + pad, y), vec2(unit * 3.0, key_h));
    let bs_r = Rect::from_min_size(pos2(space_r.right() + gap, y), vec2(unit, key_h));
    let done_r = Rect::from_min_size(pos2(bs_r.right() + gap, y), vec2(unit * 1.4, key_h));

    if key_button(ui, space_r, (id_salt, "space"), "SPACE", false) {
        buffer.push(' ');
        ev.changed = true;
    }
    if key_button(ui, bs_r, (id_salt, "bs"), "DEL", false) && buffer.pop().is_some() {
        ev.changed = true;
    }
    if key_button(ui, done_r, (id_salt, "go"), "GO", true) {
        ev.submitted = true;
        ev.dismissed = true;
    }

    ev
}

fn key_button(ui: &mut Ui, rect: Rect, id: (&str, &str), label: &str, primary: bool) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let fill = if primary { theme::INK } else { theme::ELEVATED };
    let fg = if primary { theme::CANVAS } else { theme::INK_SECONDARY };
    ui.painter().rect_filled(rect, 6.0, fill);
    ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, app_theme::semibold(11.0), fg);
    resp.clicked()
}
