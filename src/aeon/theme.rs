//! aeon A1 Monochromatic Industrial color tokens and spacing constants.

use egui::Color32;

/// Root matte obsidian background (#0A0B0B).
pub const CANVAS: Color32 = Color32::from_rgb(10, 11, 11);
/// Machined graphite module surface (#131515).
pub const SURFACE: Color32 = Color32::from_rgb(19, 21, 21);
/// Stepped slate elevated control (#1C1F1E).
pub const ELEVATED: Color32 = Color32::from_rgb(28, 31, 30);
/// 1px industrial hairline border (#2A2E2D).
pub const BORDER: Color32 = Color32::from_rgb(42, 46, 45);
/// Focused module frame / active outline (#3D4341).
pub const BORDER_STRONG: Color32 = Color32::from_rgb(61, 67, 65);
/// Primary paper-white ink (#F2F4F2, 18.1:1 on CANVAS).
pub const INK: Color32 = Color32::from_rgb(242, 244, 242);
/// Secondary technical neutral ink (#9BA3A0, >=5.8:1 on ELEVATED).
pub const INK_SECONDARY: Color32 = Color32::from_rgb(155, 163, 160);
/// Muted / inactive decorative ink (#6A726F).
pub const INK_MUTED: Color32 = Color32::from_rgb(106, 114, 111);
/// Restrained Signal Copper accent (#E07A47) echoing the physical rotary encoder.
pub const COPPER: Color32 = Color32::from_rgb(224, 122, 71);
/// Thermal Warm/Hot, JEITA charge-paused, and low-battery warning (#E5A95C).
pub const WARNING: Color32 = Color32::from_rgb(229, 169, 92);
/// Critical thermal shutdown, error, and destructive accent (#E05A5A).
pub const ERROR: Color32 = Color32::from_rgb(224, 90, 90);
/// Pocket Lock / Screen-Off deep matte background (#050606).
pub const LOCK_BG: Color32 = Color32::from_rgb(5, 6, 6);

/// Baseline responsive portrait logical dimensions (360 × 640).
pub const BASELINE_SIZE: [f32; 2] = [360.0, 640.0];
/// Persistent top status bar height.
pub const STATUS_BAR_H: f32 = 28.0;
/// Persistent mini-player height (including 2px copper progress hairline).
pub const MINI_PLAYER_H: f32 = 54.0;
/// Standard horizontal screen padding.
pub const PAD: f32 = 16.0;
/// Primary modular card corner radius.
pub const RADIUS_CARD: f32 = 14.0;
/// Secondary button / row corner radius.
pub const RADIUS_ROW: f32 = 10.0;
