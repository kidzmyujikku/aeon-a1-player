//! Industrial Music module (`ytm-rs` UI): 3-tab browse (Home · Search · Library),
//! full-focus Now Playing / Queue / Lyrics (no footer), and On-Device Login.

pub mod home;
pub mod login;
pub mod player;

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use crate::aeon::health::PolicyFlags;
use crate::aeon::{AeonShell, Route, chrome, dot_font, osk, theme};
use crate::model::Track;
use crate::theme::{self as app_theme, icon};
use crate::ui::{App, widgets};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MusicView {
    #[default]
    Home,
    Search,
    Library,
    NowPlaying,
    Queue,
    Lyrics,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LibSubTab {
    #[default]
    Local,
    Liked,
    Account,
}

#[derive(Default)]
pub struct MusicState {
    pub view: MusicView,
    pub lib_tab: LibSubTab,
    pub osk_open: bool,
    pub login_modal: bool,
}

impl MusicState {
    /// Only Now Playing and Lyrics need a 1-Hz timer when audio is playing;
    /// Home, Search, and Library stay at 0 Hz static idle.
    pub fn needs_1hz_repaint(&self, playing_or_buffering: bool) -> bool {
        playing_or_buffering && matches!(self.view, MusicView::NowPlaying | MusicView::Lyrics)
    }
}

const TAB_BAR_H: f32 = 50.0;

pub fn show(
    shell: &mut AeonShell,
    music: &mut MusicState,
    app: &mut App,
    ui: &mut Ui,
    area: Rect,
    policy: PolicyFlags,
) {
    if music.login_modal {
        login::show(shell, music, app, ui, area, policy);
        return;
    }

    // Full-focus player views have NO bottom tab footer and NO mini-player.
    match music.view {
        MusicView::NowPlaying => {
            app.aeon_set_search_focus(false);
            player::show_now_playing(music, app, ui, area);
            return;
        }
        MusicView::Queue => {
            app.aeon_set_search_focus(false);
            player::show_queue(music, app, ui, area);
            return;
        }
        MusicView::Lyrics => {
            app.aeon_set_search_focus(false);
            player::show_lyrics(music, app, ui, area);
            return;
        }
        MusicView::Home | MusicView::Search | MusicView::Library => {}
    }

    let tabs_r = Rect::from_min_max(pos2(area.left(), area.bottom() - TAB_BAR_H), area.max);
    let show_osk = music.view == MusicView::Search && music.osk_open;
    let dock_h = if show_osk { osk::OSK_HEIGHT } else { theme::MINI_PLAYER_H };
    let dock_r = Rect::from_min_max(pos2(area.left(), tabs_r.top() - dock_h), pos2(area.right(), tabs_r.top()));
    let content_r = Rect::from_min_max(area.min, pos2(area.right(), dock_r.top()));

    match music.view {
        MusicView::Home => {
            app.aeon_set_search_focus(false);
            home::show(shell, music, app, ui, content_r);
        }
        MusicView::Search => {
            show_search(music, app, ui, content_r);
        }
        MusicView::Library => {
            app.aeon_set_search_focus(false);
            show_library(shell, music, app, ui, content_r);
        }
        _ => {}
    }

    if show_osk {
        let ev = osk::show(ui, dock_r, "aeon-music-osk", app.aeon_search_text_mut());
        if ev.submitted {
            let q = app.aeon_search_text_mut().trim().to_owned();
            app.aeon_submit_search(q);
            music.osk_open = false;
            ui.ctx().request_repaint();
        } else if ev.changed || ev.dismissed {
            if ev.dismissed {
                music.osk_open = false;
            }
            ui.ctx().request_repaint();
        }
    } else {
        chrome::mini_player_for_music(music, app, ui, dock_r);
    }

    bottom_tabs(music, ui, tabs_r);
}

fn show_search(music: &mut MusicState, app: &mut App, ui: &mut Ui, area: Rect) {
    let pad = theme::PAD;
    let x = area.left() + pad;
    let w = area.width() - pad * 2.0;

    let field_r = Rect::from_min_size(pos2(x, area.top() + 12.0), vec2(w - 52.0, 44.0));
    let kbd_r = Rect::from_min_size(pos2(field_r.right() + 8.0, area.top() + 12.0), vec2(44.0, 44.0));
    ui.painter().rect_filled(field_r, theme::RADIUS_ROW, theme::SURFACE);
    ui.painter().rect_stroke(field_r, theme::RADIUS_ROW, Stroke::new(1.0, if music.osk_open { theme::INK } else { theme::BORDER }), StrokeKind::Inside);

    let inner = field_r.shrink2(vec2(10.0, 0.0));
    let edit = ui.put(
        inner,
        egui::TextEdit::singleline(app.aeon_search_text_mut())
            .hint_text(egui::RichText::new(crate::tr!("aeon-search-hint")).color(theme::INK_SECONDARY))
            .font(app_theme::regular(13.5))
            .text_color(theme::INK)
            .frame(egui::Frame::NONE)
            .align(Align2::LEFT_CENTER)
            .desired_width(inner.width()),
    );
    if edit.clicked() {
        music.osk_open = true;
    }
    app.aeon_set_search_focus(edit.has_focus());

    ui.painter().rect_filled(kbd_r, theme::RADIUS_ROW, theme::SURFACE);
    ui.painter().rect_stroke(kbd_r, theme::RADIUS_ROW, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    ui.painter().text(kbd_r.center(), Align2::CENTER_CENTER, if music.osk_open { "✕" } else { "⌨" }, app_theme::semibold(14.0), theme::INK);
    if ui.interact(kbd_r, ui.scope_id().with("aeon-osk-toggle"), Sense::click()).clicked() {
        music.osk_open = !music.osk_open;
        ui.ctx().request_repaint();
    }

    if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        let q = app.aeon_search_text_mut().trim().to_owned();
        app.aeon_submit_search(q);
        music.osk_open = false;
        ui.ctx().request_repaint();
    }

    let list_r = Rect::from_min_max(pos2(x, field_r.bottom() + 10.0), pos2(x + w, area.bottom() - 4.0));
    let (results, loading, offline, load_failed) = app.aeon_search_results();
    let Some(tracks) = results else {
        let msg = if offline {
            crate::tr!("nav-offline")
        } else if load_failed {
            crate::tr!("nav-load-failed")
        } else if loading {
            crate::tr!("ui-loading")
        } else {
            crate::tr!("aeon-search-prompt")
        };
        ui.painter().text(list_r.center(), Align2::CENTER_CENTER, msg, app_theme::regular(12.5), theme::INK_SECONDARY);
        return;
    };
    if tracks.is_empty() {
        ui.painter().text(list_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-no-songs"), app_theme::regular(12.5), theme::INK_SECONDARY);
        return;
    }

    let playing_id = app.aeon_playing_track().map(|t| t.id.clone());
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("aeon-search-list").max_rect(list_r));
    child.set_clip_rect(list_r.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.y = 6.0;
    let mut picked: Option<Track> = None;
    egui::ScrollArea::vertical()
        .id_salt("aeon-search-v")
        .auto_shrink(false)
        .max_height(list_r.height())
        .show_rows(&mut child, 56.0, tracks.len(), |ui, range| {
            for i in range {
                let active = playing_id.as_deref() == Some(tracks[i].id.as_str());
                if track_row(ui, ("aeon-sr", i), &tracks[i], active, None) {
                    picked = Some(tracks[i].clone());
                }
            }
        });
    if let Some(t) = picked {
        app.aeon_play_or_toggle(t);
        music.osk_open = false;
        music.view = MusicView::NowPlaying;
        ui.ctx().request_repaint();
    }
}

fn show_library(shell: &mut AeonShell, music: &mut MusicState, app: &mut App, ui: &mut Ui, area: Rect) {
    let pad = theme::PAD;
    let x = area.left() + pad;
    let w = area.width() - pad * 2.0;
    let p = ui.painter();

    dot_font::paint(p, pos2(x, area.top() + 16.0), "LIBRARY", 2.1, theme::INK);
    let drop_r = Rect::from_min_size(pos2(x + w - 68.0, area.top() + 10.0), vec2(68.0, 28.0));
    p.rect_filled(drop_r, 14.0, theme::SURFACE);
    p.rect_stroke(drop_r, 14.0, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    p.text(drop_r.center(), Align2::CENTER_CENTER, "+ DROP", app_theme::semibold(10.5), theme::COPPER);
    if ui.interact(drop_r, ui.scope_id().with("aeon-lib-drop"), Sense::click()).clicked() {
        shell.navigate(Route::Drop);
        ui.ctx().request_repaint();
        return;
    }

    // 3-segment monochrome selector: Local · Liked · Account
    let seg_y = area.top() + 48.0;
    let gap = 6.0;
    let seg_w = (w - gap * 2.0) / 3.0;
    let segs = [
        (LibSubTab::Local, crate::tr!("aeon-lib-local")),
        (LibSubTab::Liked, crate::tr!("aeon-lib-liked")),
        (LibSubTab::Account, crate::tr!("aeon-lib-account")),
    ];
    for (i, (tab, label)) in segs.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(x + i as f32 * (seg_w + gap), seg_y), vec2(seg_w, 32.0));
        let on = music.lib_tab == tab;
        p.rect_filled(r, 16.0, if on { theme::INK } else { theme::SURFACE });
        p.rect_stroke(r, 16.0, Stroke::new(1.0, if on { theme::INK } else { theme::BORDER }), StrokeKind::Inside);
        p.text(r.center(), Align2::CENTER_CENTER, label, app_theme::semibold(11.5), if on { theme::CANVAS } else { theme::INK_SECONDARY });
        if ui.interact(r, ui.scope_id().with(("aeon-lib-seg", i)), Sense::click()).clicked() {
            music.lib_tab = tab;
            ui.ctx().request_repaint();
        }
    }

    let body_r = Rect::from_min_max(pos2(x, seg_y + 42.0), pos2(x + w, area.bottom() - 4.0));
    match music.lib_tab {
        LibSubTab::Account => {
            let card = Rect::from_min_size(body_r.min, vec2(body_r.width(), 148.0));
            p.rect_filled(card, theme::RADIUS_CARD, theme::SURFACE);
            p.rect_stroke(card, theme::RADIUS_CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
            let logged = app.aeon_logged_in();
            p.text(pos2(card.left() + 14.0, card.top() + 24.0), Align2::LEFT_CENTER, "YouTube Music", app_theme::semibold(14.0), theme::INK);
            p.circle_filled(pos2(card.right() - 18.0, card.top() + 24.0), 4.5, if logged { theme::COPPER } else { theme::INK_MUTED });
            let sub = if logged { crate::tr!("aeon-login-signed-in") } else { crate::tr!("aeon-login-signed-out") };
            p.text(pos2(card.left() + 14.0, card.top() + 46.0), Align2::LEFT_CENTER, sub, app_theme::regular(11.5), theme::INK_SECONDARY);

            let btn = Rect::from_min_size(pos2(card.left() + 14.0, card.bottom() - 52.0), vec2(card.width() - 28.0, 38.0));
            p.rect_filled(btn, 19.0, theme::INK);
            p.text(btn.center(), Align2::CENTER_CENTER, crate::tr!("aeon-login-open"), app_theme::semibold(12.0), theme::CANVAS);
            if ui.interact(btn, ui.scope_id().with("aeon-lib-acct-btn"), Sense::click()).clicked() {
                music.login_modal = true;
                ui.ctx().request_repaint();
            }
        }
        LibSubTab::Local => {
            app.aeon_ensure_downloads();
            let list = app.aeon_downloads().map(<[Track]>::to_vec);
            render_track_slice(music, app, ui, body_r, "aeon-dl-list", list, crate::tr!("aeon-empty-downloads"));
        }
        LibSubTab::Liked => {
            if !app.aeon_logged_in() {
                p.text(body_r.center(), Align2::CENTER_CENTER, crate::tr!("aeon-login-signed-out"), app_theme::regular(12.0), theme::INK_SECONDARY);
                return;
            }
            app.aeon_ensure_liked();
            let list = app.aeon_liked_tracks().map(<[Track]>::to_vec);
            render_track_slice(music, app, ui, body_r, "aeon-lk-list", list, crate::tr!("ui-loading"));
        }
    }
}

fn render_track_slice(
    music: &mut MusicState,
    app: &mut App,
    ui: &mut Ui,
    area: Rect,
    salt: &str,
    tracks: Option<Vec<Track>>,
    empty_msg: &str,
) {
    let Some(tracks) = tracks else {
        ui.painter().text(area.center(), Align2::CENTER_CENTER, crate::tr!("ui-loading"), app_theme::regular(12.0), theme::INK_SECONDARY);
        return;
    };
    if tracks.is_empty() {
        ui.painter().text(area.center(), Align2::CENTER_CENTER, empty_msg, app_theme::regular(12.0), theme::INK_SECONDARY);
        return;
    }
    let playing_id = app.aeon_playing_track().map(|t| t.id.clone());
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(salt).max_rect(area));
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.y = 6.0;
    let mut picked = None;
    egui::ScrollArea::vertical()
        .id_salt((salt, "v"))
        .auto_shrink(false)
        .max_height(area.height())
        .show_rows(&mut child, 56.0, tracks.len(), |ui, range| {
            for i in range {
                let active = playing_id.as_deref() == Some(tracks[i].id.as_str());
                if track_row(ui, (salt, i), &tracks[i], active, None) {
                    picked = Some(tracks[i].clone());
                }
            }
        });
    if let Some(t) = picked {
        app.aeon_play_or_toggle(t);
        music.view = MusicView::NowPlaying;
        ui.ctx().request_repaint();
    }
}

/// 3-tab monochrome bottom nav (Home · Search · Library — no Now tab).
fn bottom_tabs(music: &mut MusicState, ui: &mut Ui, rect: Rect) {
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::CANVAS);
    p.line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0, theme::BORDER));
    let tabs = [
        (MusicView::Home, icon::HOUSE, crate::tr!("aeon-tab-home")),
        (MusicView::Search, icon::SEARCH, crate::tr!("aeon-search")),
        (MusicView::Library, icon::LIBRARY, crate::tr!("aeon-tab-library")),
    ];
    let w = rect.width() / 3.0;
    for (i, (tab, glyph, label)) in tabs.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + i as f32 * w, rect.top()), vec2(w, rect.height()));
        let active = music.view == tab;
        let col = if active { theme::INK } else { theme::INK_MUTED };
        if active {
            let bar = Rect::from_center_size(pos2(r.center().x, r.top() + 1.5), vec2(28.0, 2.5));
            p.rect_filled(bar, 1.0, theme::COPPER);
        }
        widgets::icon_at(ui, pos2(r.center().x, r.top() + 18.0), glyph, 17.0, col);
        p.text(pos2(r.center().x, r.top() + 36.0), Align2::CENTER_CENTER, label, app_theme::regular(11.0), col);
        if ui.interact(r, ui.scope_id().with(("aeon-mtab", i)), Sense::click()).clicked() {
            music.view = tab;
            music.osk_open = tab == MusicView::Search;
            ui.ctx().request_repaint();
        }
    }
}

/// Reusable 56 px monochrome industrial track row.
pub(crate) fn track_row(
    ui: &mut Ui,
    salt: impl std::hash::Hash,
    track: &Track,
    active: bool,
    index: Option<usize>,
) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
    let fill = if active { theme::ELEVATED } else { theme::SURFACE };
    let border = if active { theme::COPPER } else { theme::BORDER };
    ui.painter().rect_filled(r, theme::RADIUS_ROW, fill);
    ui.painter().rect_stroke(r, theme::RADIUS_ROW, Stroke::new(1.0, border), StrokeKind::Inside);

    let mut left = r.left() + 8.0;
    if let Some(n) = index {
        ui.painter().text(
            pos2(left + 10.0, r.center().y),
            Align2::CENTER_CENTER,
            format!("{n:02}"),
            app_theme::regular(11.0),
            if active { theme::COPPER } else { theme::INK_SECONDARY },
        );
        left += 24.0;
    }
    let cover = Rect::from_min_size(pos2(left, r.top() + 7.0), Vec2::splat(40.0));
    widgets::paint_song_cover(ui, cover, track, 6.0);
    let tx = cover.right() + 10.0;
    let tw = (r.right() - tx - 10.0).max(20.0);
    let _ = widgets::text_at_elided(ui, pos2(tx, r.top() + 9.0), &track.title, app_theme::semibold(12.5), theme::INK, tw);
    let _ = widgets::text_at_elided(ui, pos2(tx, r.top() + 28.0), &track.artist_line(), app_theme::regular(11.0), theme::INK_SECONDARY, tw);
    let _ = salt;
    resp.clicked()
}
