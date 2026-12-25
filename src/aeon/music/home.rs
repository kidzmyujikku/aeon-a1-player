//! Music Home screen backed by `ytm-rs` `app.home` (Mood Chips, Speed Dial, Quick Picks, Mixes).

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::{LibSubTab, MusicState, MusicView, track_row};
use crate::aeon::{AeonShell, Route, dot_font, theme};
use crate::model::{Card, ShelfKind, Track};
use crate::theme as app_theme;
use crate::ui::{App, widgets};

pub fn show(
    shell: &mut AeonShell,
    music: &mut MusicState,
    app: &mut App,
    ui: &mut Ui,
    area: Rect,
) {
    let offline = shell.health.offline_mode;
    if !offline {
        app.aeon_ensure_home();
    }

    let pad = theme::PAD;
    let header_h = 48.0;
    let header_r = Rect::from_min_size(area.min, vec2(area.width(), header_h));
    let p = ui.painter();

    // Top bar: [←]  MUSIC  [YTM ● / LOGIN]
    let back_r = Rect::from_center_size(pos2(header_r.left() + pad + 18.0, header_r.center().y), vec2(36.0, 36.0));
    p.circle_filled(back_r.center(), 18.0, theme::SURFACE);
    p.circle_stroke(back_r.center(), 18.0, Stroke::new(1.0, theme::BORDER));
    p.text(back_r.center(), Align2::CENTER_CENTER, "←", app_theme::semibold(14.0), theme::INK);
    if ui.interact(back_r, ui.scope_id().with("aeon-mh-back"), Sense::click()).clicked() {
        shell.navigate(Route::Launcher);
        ui.ctx().request_repaint();
        return;
    }

    let h_sz = dot_font::measure("MUSIC", 2.2);
    dot_font::paint(p, pos2(header_r.center().x - h_sz.x * 0.5, header_r.center().y - h_sz.y * 0.5), "MUSIC", 2.2, theme::INK);

    let logged_in = app.aeon_logged_in();
    let auth_r = Rect::from_center_size(pos2(header_r.right() - pad - 32.0, header_r.center().y), vec2(64.0, 28.0));
    p.rect_filled(auth_r, 14.0, theme::SURFACE);
    p.rect_stroke(auth_r, 14.0, Stroke::new(1.0, if logged_in { theme::BORDER } else { theme::COPPER }), StrokeKind::Inside);
    p.text(
        auth_r.center(),
        Align2::CENTER_CENTER,
        if logged_in { "YTM ●" } else { "LOGIN" },
        app_theme::semibold(10.5),
        if logged_in { theme::INK } else { theme::COPPER },
    );
    if ui.interact(auth_r, ui.scope_id().with("aeon-mh-auth"), Sense::click()).clicked() {
        music.login_modal = true;
        ui.ctx().request_repaint();
    }

    // Scrollable feed body
    let body_r = Rect::from_min_max(pos2(area.left() + pad, header_r.bottom()), pos2(area.right() - pad, area.bottom()));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("aeon-music-home-scroll").max_rect(body_r));
    child.set_clip_rect(body_r.intersect(ui.clip_rect()));

    egui::ScrollArea::vertical()
        .id_salt("aeon-mh-vscroll")
        .auto_shrink(false)
        .max_height(body_r.height())
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;

            if offline {
                let (banner_r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
                ui.painter().rect_filled(banner_r, theme::RADIUS_ROW, theme::SURFACE);
                ui.painter().rect_stroke(banner_r, theme::RADIUS_ROW, Stroke::new(1.0, theme::WARNING), StrokeKind::Inside);
                ui.painter().text(pos2(banner_r.left() + 12.0, banner_r.center().y), Align2::LEFT_CENTER, crate::tr!("aeon-offline-local-hint"), app_theme::regular(11.5), theme::WARNING);
                ui.painter().text(pos2(banner_r.right() - 12.0, banner_r.center().y), Align2::RIGHT_CENTER, "LOCAL ›", app_theme::semibold(11.0), theme::WARNING);
                if resp.clicked() {
                    music.lib_tab = LibSubTab::Local;
                    music.view = MusicView::Library;
                    ui.ctx().request_repaint();
                }
                return;
            }

            let Some(home) = app.aeon_home().cloned() else {
                let msg = if app.aeon_home_loading() { crate::tr!("ui-loading") } else { crate::tr!("aeon-home-empty") };
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
                ui.painter().text(r.center(), Align2::CENTER_CENTER, msg, app_theme::regular(12.5), theme::INK_SECONDARY);
                return;
            };

            // 1. Horizontal Mood & Activity Chips (Action::HomeChip)
            if !home.chips.is_empty() {
                let mut picked_chip: Option<Option<String>> = None;
                egui::ScrollArea::horizontal()
                    .id_salt("aeon-mh-chips")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for (i, c) in home.chips.iter().enumerate() {
                                let label = &c.title;
                                let g = ui.painter().layout_no_wrap(label.clone(), app_theme::semibold(11.5), theme::INK);
                                let w = (g.size().x + 22.0).max(52.0);
                                let (r, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
                                let fill = if c.selected { theme::INK } else { theme::SURFACE };
                                let fg = if c.selected { theme::CANVAS } else { theme::INK_SECONDARY };
                                ui.painter().rect_filled(r, 16.0, fill);
                                ui.painter().rect_stroke(r, 16.0, Stroke::new(1.0, if c.selected { theme::INK } else { theme::BORDER }), StrokeKind::Inside);
                                ui.painter().text(r.center(), Align2::CENTER_CENTER, label, app_theme::semibold(11.5), fg);
                                if resp.clicked() {
                                    picked_chip = Some(if c.selected { None } else { c.params.clone() });
                                }
                                let _ = i;
                            }
                        });
                    });
                if let Some(params) = picked_chip {
                    app.aeon_home_chip(params);
                    ui.ctx().request_repaint();
                }
            }

            if home.shelves.is_empty() {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
                ui.painter().text(r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-home-empty"), app_theme::regular(12.5), theme::INK_SECONDARY);
                return;
            }

            // 2. Render YouTube Music Home shelves (Speed Dial, Quick Picks, Mixed for You / Cards)
            let mut open_now_playing = false;
            for (s_idx, shelf) in home.shelves.iter().take(6).enumerate() {
                match &shelf.kind {
                    ShelfKind::Cards(cards) if shelf.speed_dial => {
                        if let Some(target) = speed_dial_grid(ui, s_idx, &shelf.title, cards) {
                            app.aeon_open_target(target);
                            open_now_playing = true;
                        }
                    }
                    ShelfKind::Songs { tracks, .. } => {
                        if let Some(action) = quick_picks_shelf(ui, s_idx, &shelf.title, tracks, app.aeon_playing_track().map(|t| t.id.as_str())) {
                            match action {
                                QuickPickAction::PlayAll => app.aeon_play_all(tracks.clone()),
                                QuickPickAction::PlayOne(t) => app.aeon_play_or_toggle(t),
                            }
                            open_now_playing = true;
                        }
                    }
                    ShelfKind::Cards(cards) => {
                        if let Some(target) = cards_carousel(ui, s_idx, &shelf.title, cards) {
                            app.aeon_open_target(target);
                            open_now_playing = true;
                        }
                    }
                }
            }
            if open_now_playing {
                music.view = MusicView::NowPlaying;
                ui.ctx().request_repaint();
            }
        });
}

enum QuickPickAction {
    PlayAll,
    PlayOne(Track),
}

fn paint_card_cover(
    ui: &Ui,
    rect: Rect,
    card: &Card,
    square_radius: f32,
    fallback_index: Option<usize>,
) {
    let radius = if card.round {
        rect.width().min(rect.height()) * 0.5
    } else {
        square_radius
    };
    ui.painter().rect_filled(rect, radius, theme::CANVAS);
    ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);

    let inner = rect.shrink(1.0);
    let inner_radius = (radius - 1.0).max(0.0);
    if let crate::model::Target::Song(t) = &card.target
        && (!t.thumbs.is_empty() || card.thumbs.is_empty())
    {
        widgets::paint_song_cover(ui, inner, t, inner_radius);
    } else if !card.thumbs.is_empty() {
        widgets::paint_cover(ui, inner, &card.thumbs, inner_radius, 1.0);
    } else if let Some(i) = fallback_index {
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, format!("{:02}", i + 1), app_theme::semibold(10.0), theme::COPPER);
    } else {
        ui.painter().circle_filled(rect.center(), 4.0, theme::COPPER);
    }
}

fn speed_dial_grid(ui: &mut Ui, salt: usize, title: &str, cards: &[Card]) -> Option<crate::model::Target> {
    if cards.is_empty() {
        return None;
    }
    let (hdr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(pos2(hdr.left(), hdr.center().y), Align2::LEFT_CENTER, title.to_ascii_uppercase(), app_theme::semibold(10.5), theme::INK_SECONDARY);

    let gap = 8.0;
    let cols = 3;
    let cell_w = ((ui.available_width() - gap * (cols - 1) as f32) / cols as f32).max(64.0);
    let wide_cell = cell_w >= 150.0;
    let cell_h = if wide_cell { 72.0 } else { 94.0 };
    let shown: Vec<&Card> = cards.iter().take(6).collect();
    let rows = shown.len().div_ceil(cols);
    let total_h = rows as f32 * cell_h + (rows.saturating_sub(1)) as f32 * gap;
    let (grid_r, _) = ui.allocate_exact_size(vec2(ui.available_width(), total_h), Sense::hover());

    let mut chosen = None;
    for (i, card) in shown.into_iter().enumerate() {
        let c = (i % cols) as f32;
        let r = (i / cols) as f32;
        let rect = Rect::from_min_size(pos2(grid_r.left() + c * (cell_w + gap), grid_r.top() + r * (cell_h + gap)), vec2(cell_w, cell_h));
        let resp = ui.interact(rect, ui.scope_id().with(("aeon-sd", salt, i)), Sense::click());
        ui.painter().rect_filled(rect, theme::RADIUS_ROW, theme::SURFACE);
        ui.painter().rect_stroke(rect, theme::RADIUS_ROW, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);

        if wide_cell {
            let art_r = Rect::from_min_size(rect.min + vec2(8.0, 8.0), Vec2::splat(56.0));
            paint_card_cover(ui, art_r, card, 6.0, Some(i));
            let text_left = art_r.right() + 10.0;
            let text_w = (rect.right() - text_left - 8.0).max(20.0);
            let _ = widgets::text_at_elided(ui, pos2(text_left, rect.top() + 18.0), &card.title, app_theme::semibold(11.0), theme::INK, text_w);
            let _ = widgets::text_at_elided(ui, pos2(text_left, rect.top() + 38.0), &card.subtitle, app_theme::regular(10.0), theme::INK_SECONDARY, text_w);
        } else {
            let art_r = Rect::from_min_size(rect.min + vec2(8.0, 8.0), Vec2::splat(44.0));
            paint_card_cover(ui, art_r, card, 6.0, Some(i));
            let _ = widgets::text_at_elided(ui, pos2(rect.left() + 8.0, rect.bottom() - 36.0), &card.title, app_theme::semibold(11.0), theme::INK, cell_w - 16.0);
            let _ = widgets::text_at_elided(ui, pos2(rect.left() + 8.0, rect.bottom() - 20.0), &card.subtitle, app_theme::regular(10.0), theme::INK_SECONDARY, cell_w - 16.0);
        }
        if resp.clicked() {
            chosen = Some(card.target.clone());
        }
    }
    chosen
}

fn quick_picks_shelf(
    ui: &mut Ui,
    salt: usize,
    title: &str,
    tracks: &[Track],
    playing_id: Option<&str>,
) -> Option<QuickPickAction> {
    if tracks.is_empty() {
        return None;
    }
    let (hdr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    ui.painter().text(pos2(hdr.left(), hdr.center().y), Align2::LEFT_CENTER, title.to_ascii_uppercase(), app_theme::semibold(10.5), theme::INK_SECONDARY);

    let play_all_r = Rect::from_min_size(pos2(hdr.right() - 68.0, hdr.center().y - 12.0), vec2(68.0, 24.0));
    ui.painter().rect_filled(play_all_r, 12.0, theme::INK);
    ui.painter().text(play_all_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-play-all"), app_theme::semibold(10.0), theme::CANVAS);
    if ui.interact(play_all_r, ui.scope_id().with(("aeon-pa", salt)), Sense::click()).clicked() {
        return Some(QuickPickAction::PlayAll);
    }

    for (i, t) in tracks.iter().take(5).enumerate() {
        let active = playing_id == Some(t.id.as_str());
        if track_row(ui, ("aeon-qp", salt, i), t, active, None) {
            return Some(QuickPickAction::PlayOne(t.clone()));
        }
    }
    None
}

fn cards_carousel(ui: &mut Ui, salt: usize, title: &str, cards: &[Card]) -> Option<crate::model::Target> {
    if cards.is_empty() {
        return None;
    }
    let (hdr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(pos2(hdr.left(), hdr.center().y), Align2::LEFT_CENTER, title.to_ascii_uppercase(), app_theme::semibold(10.5), theme::INK_SECONDARY);

    let mut chosen = None;
    egui::ScrollArea::horizontal()
        .id_salt(("aeon-car", salt))
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (i, card) in cards.iter().take(8).enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(118.0, 156.0), Sense::click());
                    ui.painter().rect_filled(r, theme::RADIUS_ROW, theme::SURFACE);
                    ui.painter().rect_stroke(r, theme::RADIUS_ROW, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
                    let art_r = Rect::from_min_size(r.min + vec2(8.0, 8.0), Vec2::splat(102.0));
                    paint_card_cover(ui, art_r, card, 7.0, None);
                    let _ = widgets::text_at_elided(ui, pos2(r.left() + 8.0, r.top() + 116.0), &card.title, app_theme::semibold(11.5), theme::INK, 102.0);
                    let _ = widgets::text_at_elided(ui, pos2(r.left() + 8.0, r.top() + 134.0), &card.subtitle, app_theme::regular(10.0), theme::INK_SECONDARY, 102.0);
                    if resp.clicked() {
                        chosen = Some(card.target.clone());
                    }
                    let _ = i;
                }
            });
        });
    chosen
}
