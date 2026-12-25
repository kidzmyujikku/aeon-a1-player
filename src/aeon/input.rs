//! Hardware-agnostic physical input abstraction (rotary encoder + 3 side buttons + Pocket Lock).

/// Normalized physical control events. Future Linux `evdev`/GPIO adapters emit these
/// same variants without coupling any UI code to board-specific hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputAction {
    RotaryCw,
    RotaryCcw,
    RotaryPress,
    Side1,
    Side2,
    Side3Short,
    Side3Long,
}

/// Poll desktop/QEMU keyboard shortcuts that simulate aeon A1 physical controls.
/// Suppressed whenever a text input has keyboard focus so typing never triggers controls.
pub fn poll_keyboard_simulator(ctx: &egui::Context, text_focused: bool) -> Vec<InputAction> {
    if text_focused {
        return Vec::new();
    }
    let mut actions = Vec::new();
    ctx.input(|i| {
        if i.key_pressed(egui::Key::OpenBracket) {
            actions.push(InputAction::RotaryCcw);
        }
        if i.key_pressed(egui::Key::CloseBracket) {
            actions.push(InputAction::RotaryCw);
        }
        if i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space) {
            actions.push(InputAction::RotaryPress);
        }
        if i.key_pressed(egui::Key::ArrowLeft) {
            actions.push(InputAction::Side1);
        }
        if i.key_pressed(egui::Key::ArrowRight) {
            actions.push(InputAction::Side2);
        }
        if i.key_pressed(egui::Key::Escape) {
            actions.push(InputAction::Side3Short);
        }
        if i.key_pressed(egui::Key::L) {
            actions.push(InputAction::Side3Long);
        }
    });
    actions
}

/// Filter physical inputs when Pocket Lock or Screen-Off Audio is engaged.
/// Only playback transport, volume, and unlock pass through.
pub fn filter_locked(action: InputAction) -> Option<InputAction> {
    match action {
        InputAction::RotaryCw
        | InputAction::RotaryCcw
        | InputAction::RotaryPress
        | InputAction::Side1
        | InputAction::Side2
        | InputAction::Side3Long => Some(action),
        InputAction::Side3Short => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pocket_lock_blocks_back_but_allows_transport_and_unlock() {
        assert_eq!(filter_locked(InputAction::Side3Short), None);
        assert_eq!(filter_locked(InputAction::Side3Long), Some(InputAction::Side3Long));
        assert_eq!(filter_locked(InputAction::RotaryPress), Some(InputAction::RotaryPress));
        assert_eq!(filter_locked(InputAction::Side1), Some(InputAction::Side1));
        assert_eq!(filter_locked(InputAction::Side2), Some(InputAction::Side2));
    }
}
