//! Colours, fonts and the few controls the window draws itself.
use eframe::egui::{self, Align2, Color32, CornerRadius, FontFamily, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, Role, vec2};
use std::sync::Arc;

const fn rgb(x: u32) -> Color32 { Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8) }
pub const PANEL: Color32 = rgb(0xfbfaf8);
pub const INK: Color32 = rgb(0x1d1f22);
pub const MUTED: Color32 = rgb(0x5f636a);
pub const LINE: Color32 = rgb(0xe5e2dc);
pub const ACCENT: Color32 = rgb(0x3e6a4b);
pub const ACCENT_SOFT: Color32 = rgb(0xe4ede6);
pub const DANGER: Color32 = rgb(0x9c3418);
pub const DANGER_BG: Color32 = rgb(0xfdf1eb);
pub const DANGER_LINE: Color32 = rgb(0xf1cdbd);
pub const HOVER: Color32 = rgb(0xf1eeea);
pub const TRAY: Color32 = rgb(0xb9793a);
pub const TRAY_CELL: Color32 = rgb(0xfdf6ee);
pub const TRAY_HOT: Color32 = rgb(0xf8e8d5);
pub const TRAY_INK: Color32 = rgb(0x7a4c1f);

pub fn font(size: f32) -> FontId { FontId::proportional(size) }
pub fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("bold".into())) }

pub fn setup(ctx: &egui::Context) {
    // Windows' own font, with the built-in one behind it.
    let mut fonts = egui::FontDefinitions::default();
    let dir = std::env::var_os("WINDIR").map(std::path::PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("Fonts");
    let mut add = |key: &str, file: &str| {
        let Ok(data) = std::fs::read(dir.join(file)) else { return false };
        fonts.font_data.insert(key.into(), Arc::new(egui::FontData::from_owned(data)));
        true
    };
    let (plain, heavy) = (add("segoe", "segoeui.ttf"), add("segoe-bold", "seguisb.ttf"));
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let list = |first: Option<&str>| first.map(String::from).into_iter().chain(fallback.iter().cloned()).collect::<Vec<_>>();
    fonts.families.insert(FontFamily::Proportional, list(plain.then_some("segoe")));
    fonts.families.insert(FontFamily::Name("bold".into()), list(heavy.then_some("segoe-bold").or(plain.then_some("segoe"))));
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        use egui::TextStyle::*;
        s.text_styles = [(Heading, bold(19.0)), (Body, font(13.5)), (Button, font(13.5)), (Small, font(12.0)), (Monospace, FontId::monospace(12.0))].into();
        s.spacing.item_spacing = vec2(8.0, 4.0);
        s.spacing.button_padding = vec2(10.0, 5.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.slider_rail_height = 4.0;
        s.spacing.scroll.floating = true;
        s.interaction.selectable_labels = false;
        let v = &mut s.visuals;
        *v = egui::Visuals::light();
        v.override_text_color = None;
        v.panel_fill = PANEL;
        v.window_fill = Color32::WHITE;
        v.extreme_bg_color = Color32::WHITE;
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        v.slider_trailing_fill = true;
        v.interact_cursor = Some(egui::CursorIcon::PointingHand);
        v.menu_corner_radius = CornerRadius::same(8);
        v.window_corner_radius = CornerRadius::same(10);
        let w = &mut v.widgets;
        for (x, fill, line, ink) in [(&mut w.noninteractive, PANEL, LINE, INK), (&mut w.inactive, Color32::WHITE, LINE, INK),
            (&mut w.hovered, rgb(0xfaf9f7), rgb(0xcdc8c0), INK), (&mut w.active, HOVER, ACCENT, INK), (&mut w.open, Color32::WHITE, ACCENT, INK)] {
            x.weak_bg_fill = fill;
            x.bg_stroke = Stroke::new(1.0, line);
            x.fg_stroke = Stroke::new(1.0, ink);
            x.corner_radius = CornerRadius::same(7);
            x.expansion = 0.0;
        }
        // The slider's rail and knob.
        w.inactive.bg_fill = rgb(0xdcd9d3);
        w.hovered.bg_fill = rgb(0xd0ccc5);
        w.active.bg_fill = ACCENT;
    });
}

pub fn note(ui: &mut Ui, text: impl Into<String>, colour: Color32) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(colour)).wrap())
}
pub fn primary(text: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).color(Color32::WHITE)).fill(ACCENT).stroke(Stroke::new(1.0, ACCENT))
}
pub fn quiet(text: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).color(MUTED)).frame_when_inactive(false).frame(true).stroke(Stroke::NONE)
}
fn focus_ring(ui: &Ui, r: &Response, rect: Rect, round: f32) {
    if r.has_focus() { ui.painter().rect_stroke(rect.expand(2.0), round, Stroke::new(2.0, ACCENT), StrokeKind::Outside); }
}
/// An on/off switch. True when it has just been flipped.
pub fn switch(ui: &mut Ui, on: &mut bool, name: &str) -> bool {
    let (rect, mut r) = ui.allocate_exact_size(vec2(36.0, 20.0), Sense::click());
    if r.clicked() { *on = !*on; r.mark_changed(); }
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), *on, name));
    let t = ui.ctx().animate_bool(r.id, *on);
    let track = rgb(0xd4d1cb).lerp_to_gamma(ACCENT, t);
    ui.painter().rect_filled(rect, 10.0, track);
    ui.painter().circle_filled(egui::pos2(rect.left() + 10.0 + 16.0 * t, rect.center().y), 8.0, Color32::WHITE);
    focus_ring(ui, &r, rect, 12.0);
    r.changed()
}
/// Text on one line, cut off with an ellipsis.
pub fn line(ui: &Ui, text: &str, font: FontId, colour: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}
pub fn chevron(ui: &Ui, at: egui::Pos2, open: bool, colour: Color32) {
    let k = if open { -1.0 } else { 1.0 };
    let p = [vec2(-4.0, -2.0 * k), vec2(0.0, 2.0 * k), vec2(4.0, -2.0 * k)].map(|d| at + d);
    ui.painter().line(p.to_vec(), Stroke::new(1.6, colour));
}
/// A section's title bar: name, what is chosen, and whether it is open.
pub fn section_bar(ui: &mut Ui, title: &str, summary: &str, open: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(Role::DisclosureTriangle, true, open, title));
    if r.hovered() { ui.painter().rect_filled(rect.shrink(1.0), 9.0, rgb(0xfcfbfa)); }
    let y = rect.center().y;
    let name = line(ui, title, bold(14.0), INK, rect.width() - 50.0);
    let left = rect.left() + 14.0;
    let end = left + name.size().x;
    let half = |g: &egui::Galley| vec2(0.0, g.size().y / 2.0);
    ui.painter().galley(egui::pos2(left, y) - half(&name), name, INK);
    chevron(ui, egui::pos2(rect.right() - 18.0, y), open, MUTED);
    let sum = line(ui, summary, font(12.5), MUTED, rect.right() - 34.0 - end - 12.0);
    let x = rect.right() - 34.0 - sum.size().x;
    ui.painter().galley(egui::pos2(x, y) - half(&sum), sum, MUTED);
    focus_ring(ui, &r, rect.shrink(3.0), 8.0);
    r.clicked()
}
/// The stage's soft light: an ellipse fading out to grey.
pub fn backdrop(ui: &Ui, rect: Rect) {
    let outer = rgb(0xdedfdf);
    ui.painter().rect_filled(rect, 0.0, outer);
    let c = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.42);
    let r = vec2(rect.width() * 0.8, rect.height() * 0.7);
    let mut m = egui::Mesh::default();
    m.colored_vertex(c, rgb(0xfbfbfa));
    let n = 64;
    for (k, col) in [(0.31, rgb(0xf3f3f2)), (0.62, rgb(0xebebea)), (1.0, outer)] {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            m.colored_vertex(c + Vec2::angled(a) * r * k, col);
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(0, 1 + i, 1 + j);
        for ring in 0..2 {
            let (a, b) = (1 + ring * n, 1 + (ring + 1) * n);
            m.add_triangle(a + i, b + i, b + j);
            m.add_triangle(a + i, b + j, a + j);
        }
    }
    ui.painter().add(m);
}
/// A pill of information; returns where it ends.
pub fn chip(ui: &mut Ui, at: egui::Pos2, name: &str, text: &str, warn: bool, right: f32, left: f32) -> egui::Pos2 {
    let ink = if warn { rgb(0x7a5a12) } else { INK };
    let a = line(ui, name, bold(12.5), ink, 300.0);
    let b = line(ui, text, font(12.5), ink, (right - left - a.size().x - 28.0).max(40.0));
    let size = vec2(a.size().x + 5.0 + b.size().x + 22.0, 27.0);
    let at = if at.x + size.x > right && at.x > left { egui::pos2(left, at.y + 33.0) } else { at };
    let rect = Rect::from_min_size(at, size);
    ui.painter().rect(rect, 13.5, if warn { rgb(0xfdf3dc) } else { Color32::from_white_alpha(225) }, Stroke::new(1.0, Color32::from_black_alpha(15)), StrokeKind::Inside);
    let r = ui.interact(rect, ui.scope_id().with(name), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{name}: {text}")));
    let p = at + vec2(11.0, (27.0 - a.size().y) / 2.0);
    let gap = a.size().x + 5.0;
    ui.painter().galley(p, a, ink);
    ui.painter().galley(p + vec2(gap, 0.0), b, ink);
    egui::pos2(rect.right() + 6.0, at.y)
}
pub fn centred(ui: &Ui, at: egui::Pos2, text: &str, size: f32, colour: Color32) {
    ui.painter().text(at, Align2::CENTER_CENTER, text, font(size), colour);
}
/// A row of tabs; the one just clicked, if it was not showing.
pub fn tabs(ui: &mut Ui, names: &[&str], on: usize) -> Option<usize> {
    let mut to = None;
    egui::Frame::new().fill(HOVER).corner_radius(9).inner_margin(3).show(ui, |ui| ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = (ui.available_width() - 3.0 * (names.len() - 1) as f32) / names.len() as f32;
        for (i, n) in names.iter().enumerate() {
            let here = i == on;
            let (fill, ink, edge) = if here { (Color32::WHITE, INK, LINE) } else { (Color32::TRANSPARENT, MUTED, Color32::TRANSPARENT) };
            let r = ui.add(egui::Button::new(egui::RichText::new(*n).font(bold(13.5)).color(ink)).fill(fill).stroke(Stroke::new(1.0, edge)).min_size(vec2(w, 30.0)));
            r.widget_info(|| WidgetInfo::selected(Role::Tab, true, here, *n));
            if r.clicked() && !here { to = Some(i); }
        }
    }));
    to
}
/// Buttons in a row, one of them chosen.
pub fn choose(ui: &mut Ui, v: &mut String, all: &[(&str, &str)]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.spacing_mut().button_padding.x = 4.0;
        let w = (ui.available_width() - 6.0 * (all.len() - 1) as f32) / all.len() as f32;
        for (x, name) in all {
            let on = v == x;
            let (fill, ink, edge) = if on { (ACCENT_SOFT, ACCENT, ACCENT) } else { (Color32::WHITE, MUTED, LINE) };
            let r = ui.add(egui::Button::new(egui::RichText::new(*name).size(12.5).color(ink)).fill(fill).stroke(Stroke::new(1.0, edge)).min_size(vec2(w, 28.0)));
            r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *name));
            if r.clicked() { *v = x.to_string(); }
        }
    });
}
