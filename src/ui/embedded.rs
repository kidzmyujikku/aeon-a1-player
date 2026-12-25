//! aeon A1's opt-in portrait player. The desktop App still owns every request and audio command.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

use super::{Action, App, Page, fmt_time, pages, widgets};
use crate::model::{Target, Track};
use crate::theme::{self, icon};

const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 480.0;
const BG: Color32 = Color32::from_rgb(18, 21, 20);
const SURFACE: Color32 = Color32::from_rgb(29, 34, 31);
const EDGE: Color32 = Color32::from_rgb(51, 59, 54);
const FG: Color32 = Color32::from_rgb(239, 242, 235);
const MUTED: Color32 = Color32::from_rgb(147, 160, 150);
const ACCENT: Color32 = Color32::from_rgb(190, 214, 165);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum View {
    #[default]
    Player,
    Search,
    Queue,
}

/// Fit the portrait canvas inside the actual available area, without cropping it.
struct Canvas {
    origin: Pos2,
    scale: f32,
}

impl Canvas {
    fn fit(area: Rect) -> Self {
        let scale = (area.width() / WIDTH).min(area.height() / HEIGHT).max(0.0);
        let bounds = Rect::from_center_size(area.center(), vec2(WIDTH, HEIGHT) * scale);
        Self { origin: bounds.min, scale }
    }

    fn point(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn rect(&self, x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect::from_min_size(self.point(x, y), vec2(width, height) * self.scale)
    }

    fn font(&self, size: f32) -> FontId {
        theme::regular(size * self.scale)
    }

    fn text(&self, ui: &Ui, x: f32, y: f32, text: &str, size: f32, color: Color32) {
        ui.painter().text(self.point(x, y), Align2::LEFT_TOP, text, self.font(size), color);
    }

    fn line(&self, ui: &Ui, at: (f32, f32), text: &str, size: f32, color: Color32, width: f32) {
        let _ = widgets::text_at_elided(ui, self.point(at.0, at.1), text, self.font(size), color, width * self.scale);
    }
}

fn icon_button(ui: &Ui, canvas: &Canvas, rect: Rect, id: &str, glyph: char, label: &str, state: (bool, bool)) -> bool {
    let (enabled, primary) = state;
    let response = ui.interact(rect, ui.scope_id().with(id), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let fill = if primary && enabled { ACCENT } else if enabled && (response.hovered() || response.has_focus()) { EDGE } else { SURFACE };
    ui.painter().rect_filled(rect, 13.0 * canvas.scale, fill);
    let color = if primary && enabled { BG } else if enabled { FG } else { MUTED };
    widgets::icon_at(ui, rect.center(), glyph, 22.0 * canvas.scale, color);
    enabled && response.clicked()
}

fn navigation(ui: &Ui, c: &Canvas, view: &mut View) {
    ui.painter().rect_filled(c.rect(0.0, 435.0, WIDTH, 45.0), 0.0, SURFACE);
    ui.painter().line_segment([c.point(0.0, 435.0), c.point(WIDTH, 435.0)], Stroke::new(c.scale, EDGE));
    let tabs = [
        (View::Player, icon::MUSIC, crate::tr!("aeon-player")),
        (View::Search, icon::SEARCH, crate::tr!("aeon-search")),
        (View::Queue, icon::LIST_MUSIC, crate::tr!("ui-queue")),
    ];
    for (i, (tab, glyph, label)) in tabs.into_iter().enumerate() {
        let w = WIDTH / 3.0;
        let r = c.rect(i as f32 * w, 435.0, w, 45.0);
        let response = widgets::named(ui.interact(r, ui.scope_id().with(("aeon-tab", i)), Sense::click()), label);
        if response.clicked() {
            *view = tab;
        }
        let active = *view == tab;
        let color = if active { ACCENT } else { MUTED };
        if active {
            ui.painter().rect_filled(Rect::from_center_size(pos2(r.center().x, r.top() + 2.0 * c.scale), vec2(24.0, 2.0) * c.scale), c.scale, ACCENT);
        }
        widgets::icon_at(ui, pos2(r.center().x, r.top() + 15.0 * c.scale), glyph, 17.0 * c.scale, color);
        ui.painter().text(pos2(r.center().x, r.top() + 32.0 * c.scale), Align2::CENTER_CENTER, label, c.font(11.0), color);
    }
}

fn player(app: &mut App, ui: &Ui, c: &Canvas) {
    let track = app.playing_track().cloned();
    let cover = c.rect(42.0, 48.0, 236.0, 236.0);
    ui.painter().rect_filled(cover, 10.0 * c.scale, SURFACE);
    if let Some(t) = &track {
        widgets::paint_song_cover(ui, cover, t, 10.0 * c.scale);
    } else {
        // A neutral disc motif, not invented artwork for an unidentified track.
        let center = cover.center();
        for radius in [72.0, 57.0, 42.0] {
            ui.painter().circle_stroke(center, radius * c.scale, Stroke::new(c.scale, EDGE));
        }
        ui.painter().circle_filled(center, 19.0 * c.scale, ACCENT);
        ui.painter().circle_filled(center, 5.0 * c.scale, SURFACE);
    }
    let title = track.as_ref().map(|t| t.title.as_str()).unwrap_or(crate::tr!("player-nothing-playing"));
    let artist = track.as_ref().map_or_else(|| crate::tr!("aeon-empty-player").to_owned(), Track::artist_line);
    let _ = widgets::text_at_elided(ui, c.point(18.0, 294.0), title, theme::semibold(21.0 * c.scale), FG, 284.0 * c.scale);
    c.line(ui, (18.0, 322.0), &artist, 14.0, MUTED, 284.0);

    let status = &app.audio.status;
    let total = track.as_ref().and_then(|t| status.stream_duration(app.generation).or_else(|| t.duration.map(|s| std::time::Duration::from_secs(u64::from(s))))).map_or(0.0, |d| d.as_secs_f32());
    let elapsed = if track.is_some() { app.resume_at.unwrap_or_else(|| status.position_smooth()).as_secs_f32() } else { 0.0 };
    let elapsed = if total > 0.0 { elapsed.min(total) } else { elapsed };
    let progress = if total > 0.0 { (elapsed / total).clamp(0.0, 1.0) } else { 0.0 };
    // One generously sized tap target. Seeking is dispatched through App, never directly to the device.
    let hit = c.rect(12.0, 339.0, 296.0, 44.0);
    let bar = c.rect(18.0, 352.0, 284.0, 4.0);
    let seek = ui.interact(hit, ui.scope_id().with("aeon-seek"), if total > 0.0 { Sense::click() } else { Sense::hover() });
    seek.widget_info(|| egui::WidgetInfo::slider(total > 0.0, elapsed as f64, crate::tr!("ui-seek")));
    ui.painter().rect_filled(bar, 2.0 * c.scale, EDGE);
    if progress > 0.0 {
        let played = Rect::from_min_size(bar.min, vec2(bar.width() * progress, bar.height()));
        ui.painter().rect_filled(played, 2.0 * c.scale, ACCENT);
    }
    if total > 0.0 {
        ui.painter().circle_filled(pos2(bar.left() + bar.width() * progress, bar.center().y), 3.5 * c.scale, ACCENT);
    }
    c.text(ui, 18.0, 367.0, &fmt_time(elapsed as u32), 11.0, MUTED);
    ui.painter().text(c.point(302.0, 367.0), Align2::RIGHT_TOP, fmt_time(total as u32), c.font(11.0), MUTED);
    if total > 0.0 && seek.clicked()
        && let Some(p) = seek.interact_pointer_pos()
    {
        let fraction = ((p.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
        app.actions.push(Action::Seek(total * fraction));
        ui.ctx().request_repaint();
    }

    let enabled = track.is_some();
    if icon_button(ui, c, c.rect(65.0, 387.0, 48.0, 44.0), "aeon-prev", icon::SKIP_BACK, crate::tr!("ui-previous"), (enabled, false)) {
        app.prev();
    }
    let playing = app.playing() || app.buffering;
    let (glyph, label) = if playing { (icon::PAUSE, crate::tr!("ui-pause")) } else { (icon::PLAY, crate::tr!("ui-play")) };
    if icon_button(ui, c, c.rect(130.0, 385.0, 60.0, 48.0), "aeon-play", glyph, label, (enabled, true)) {
        app.actions.push(Action::TogglePlay);
        ui.ctx().request_repaint();
    }
    if icon_button(ui, c, c.rect(207.0, 387.0, 48.0, 44.0), "aeon-next", icon::SKIP_FORWARD, crate::tr!("ui-next"), (enabled, false)) {
        app.next();
    }
}

fn row(ui: &mut Ui, c: &Canvas, track: &Track, active: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0 * c.scale), Sense::click());
    let response = widgets::named(response, &format!("{} — {}", track.title, track.artist_line()));
    let fill = if active || response.hovered() || response.has_focus() { EDGE } else { SURFACE };
    ui.painter().rect_filled(r, 8.0 * c.scale, fill);
    let cover = Rect::from_min_size(r.min + vec2(6.0, 6.0) * c.scale, Vec2::splat(44.0 * c.scale));
    widgets::paint_song_cover(ui, cover, track, 5.0 * c.scale);
    let left = r.left() + 60.0 * c.scale;
    let width = (r.right() - left - 8.0 * c.scale).max(1.0);
    let _ = widgets::text_at_elided(ui, pos2(left, r.top() + 8.0 * c.scale), &track.title, theme::semibold(14.0 * c.scale), if active { ACCENT } else { FG }, width);
    let _ = widgets::text_at_elided(ui, pos2(left, r.top() + 29.0 * c.scale), &track.artist_line(), c.font(12.0), MUTED, width);
    response.clicked()
}

/// Render only visible list rows, including when a desktop session restores a very long queue.
fn list(ui: &mut Ui, c: &Canvas, area: Rect, salt: &str, tracks: &[&Track], active: Option<usize>) -> Option<usize> {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(salt).max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    child.spacing_mut().item_spacing.y = 4.0 * c.scale;
    let mut choice = None;
    egui::ScrollArea::vertical().id_salt(salt).auto_shrink(false).max_height(area.height()).show_rows(&mut child, 56.0 * c.scale, tracks.len(), |ui, range| {
        for i in range {
            if row(ui, c, tracks[i], active == Some(i)) {
                choice = Some(i);
            }
        }
    });
    choice
}

fn search(app: &mut App, ui: &mut Ui, c: &Canvas, view: &mut View) {
    let field = c.rect(16.0, 54.0, 234.0, 44.0);
    ui.painter().rect_filled(field, 9.0 * c.scale, SURFACE);
    let inner = field.shrink2(vec2(10.0, 0.0) * c.scale);
    let edit = ui.put(inner, egui::TextEdit::singleline(&mut app.search_text)
        .hint_text(egui::RichText::new(crate::tr!("aeon-search-hint")).color(MUTED))
        .font(c.font(15.0))
        .text_color(FG)
        .frame(egui::Frame::NONE)
        .align(Align2::LEFT_CENTER)
        .desired_width(inner.width()))
        .accessible_name(crate::tr!("aeon-search-hint"));
    app.search_focused = edit.has_focus();
    app.search_rect = Some(field);
    let query = app.search_text.trim().to_owned();
    let submitted = icon_button(ui, c, c.rect(256.0, 54.0, 48.0, 44.0), "aeon-submit-search", icon::SEARCH, crate::tr!("aeon-search"), (!query.is_empty(), true))
        || (edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
    if submitted && !query.is_empty() {
        app.actions.push(Action::Go(Page::Search(query)));
        ui.ctx().request_repaint();
        return;
    }
    let Page::Search(q) = &app.page else {
        c.line(ui, (16.0, 120.0), crate::tr!("aeon-search-prompt"), 14.0, MUTED, 288.0);
        return;
    };
    let Some(results) = app.search.as_ref().filter(|r| &r.query == q) else {
        let message = if app.offline { crate::tr!("nav-offline") } else if app.load_failed { crate::tr!("nav-load-failed") } else if app.loading { crate::tr!("ui-loading") } else { crate::tr!("aeon-search-prompt") };
        c.line(ui, (16.0, 120.0), message, 14.0, MUTED, 288.0);
        return;
    };
    let rows = pages::Rows::new(app, ui.input(|i| i.time));
    let tracks: Vec<&Track> = results.tracks.iter().filter(|t| rows.shows(t)).collect();
    if tracks.is_empty() {
        c.line(ui, (16.0, 120.0), crate::tr!("aeon-no-songs"), 14.0, MUTED, 288.0);
        return;
    }
    let selected = list(ui, c, c.rect(16.0, 108.0, 288.0, 320.0), &format!("aeon-search-{q}"), &tracks, None).map(|i| (*tracks[i]).clone());
    if let Some(track) = selected {
        let action = if app.playing_song().is(&track.id) { Action::TogglePlay } else { Action::Open(Target::Song(track)) };
        app.actions.push(action);
        *view = View::Player;
        ui.ctx().request_repaint();
    }
}

fn queue(app: &mut App, ui: &mut Ui, c: &Canvas, view: &mut View) {
    c.text(ui, 16.0, 54.0, crate::tr!("ui-queue"), 20.0, FG);
    if app.queue.entries.is_empty() {
        c.line(ui, (16.0, 94.0), crate::tr!("aeon-empty-queue"), 14.0, MUTED, 288.0);
        return;
    }
    let tracks: Vec<&Track> = app.queue.entries.iter().map(|entry| &entry.track).collect();
    if let Some(index) = list(ui, c, c.rect(16.0, 86.0, 288.0, 342.0), "aeon-queue", &tracks, app.queue.index) {
        app.actions.push(if app.queue.index == Some(index) { Action::TogglePlay } else { Action::QueueJump(index) });
        *view = View::Player;
        ui.ctx().request_repaint();
    }
}

pub(crate) fn show(app: &mut App, ui: &mut Ui) {
    let area = ui.max_rect();
    let c = Canvas::fit(area);
    if c.scale <= 0.0 {
        return;
    }
    ui.painter().rect_filled(area, 0.0, BG);
    let view_id = egui::Id::unique("aeon-embedded-view");
    let mut view = ui.ctx().data(|d| d.get_temp::<View>(view_id)).unwrap_or_default();
    ui.painter().text(c.point(16.0, 8.0), Align2::LEFT_TOP, "aeon.", theme::bold(26.0 * c.scale), FG);
    if let Some((message, _)) = &app.toast {
        c.line(ui, (104.0, 16.0), message, 11.0, MUTED, 156.0);
    } else if app.buffering {
        c.line(ui, (104.0, 16.0), crate::tr!("ui-loading"), 11.0, MUTED, 156.0);
    }
    if icon_button(ui, &c, c.rect(266.0, 0.0, 44.0, 44.0), "aeon-close", icon::X, crate::tr!("ui-close"), (true, false)) {
        app.quit(ui.ctx());
        return;
    }
    // Draw the selected nav state before the page; a press switches immediately.
    navigation(ui, &c, &mut view);
    match view {
        View::Player => {
            app.search_focused = false;
            app.search_rect = None;
            player(app, ui, &c);
        }
        View::Search => search(app, ui, &c, &mut view),
        View::Queue => {
            app.search_focused = false;
            app.search_rect = None;
            queue(app, ui, &c, &mut view);
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(view_id, view));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_canvas_fits_native_viewport() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT));
        let c = Canvas::fit(area);
        assert_eq!(c.scale, 1.0);
        assert_eq!(c.rect(0.0, 0.0, WIDTH, HEIGHT), area);
    }

    #[test]
    fn short_preview_letterboxes_without_cropping_navigation() {
        let area = Rect::from_min_size(pos2(10.0, 20.0), vec2(640.0, 440.0));
        let c = Canvas::fit(area);
        let fitted = c.rect(0.0, 0.0, WIDTH, HEIGHT);
        assert!(c.scale < 1.0);
        assert!(fitted.left() >= area.left() && fitted.right() <= area.right() + 0.01);
        assert!(fitted.top() >= area.top() - 0.01 && fitted.bottom() <= area.bottom() + 0.01);
        assert!((c.rect(0.0, 435.0, WIDTH, 45.0).bottom() - fitted.bottom()).abs() < 0.01);
    }
}
