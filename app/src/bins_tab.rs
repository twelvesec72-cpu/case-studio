//! The Bins tab: its options, its 3D view and its downloads.
use crate::app::{card_size, floating, look_round, status_line};
use crate::bins::{DESIGNS, Bin, LIFT, STRIP_DOWN, PLATE_T, STYLES, TEXTURES, UNIT};
use crate::limits::{self, Note};
use crate::look::*;
use crate::settings::cap;
use crate::solid::{g6, M};
use crate::stl;
use crate::viewer::{Shown, Viewer};
use eframe::egui::{self, pos2, vec2, Align, Color32, Layout as Flow, Rect, RichText, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

const CREAM: [f32; 3] = [0.98, 0.93, 0.82];
const SOFT: [f32; 3] = [0.17, 0.18, 0.19];

/// Shop paint to show each style in.
fn paint(style: &str) -> [f32; 3] {
    match style {
        "stamped" => [0.47, 0.56, 0.52],
        "riveted" => [0.52, 0.25, 0.19],
        "fuel can" => [0.45, 0.47, 0.29],
        "hot rod" => [0.70, 0.14, 0.11],
        "service station" => [0.26, 0.55, 0.56],
        _ => [0.50, 0.58, 0.36],
    }
}
/// A part to show, in one colour.
pub(crate) struct Mesh { pub data: Vec<[f32; 6]>, pub min: [f32; 3], pub max: [f32; 3], pub colour: [f32; 3] }
struct Preview { meshes: Vec<Mesh>, size: [f64; 3], shrunk: Vec<String>, took: Duration }
enum Done { Preview(usize, Result<Preview, String>), Saved(Result<Option<PathBuf>, String>) }

fn guard<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("Something went wrong making this bin. Change a setting and try again.".into()))
}
pub(crate) fn mesh(m: &M, colour: [f32; 3]) -> Mesh {
    let mut out = Mesh { data: vec![], min: [f32::MAX; 3], max: [f32::MIN; 3], colour };
    for t in &stl::tris(m).0 {
        let n = stl::Tris::normal(t);
        for v in t {
            for k in 0..3 { out.min[k] = out.min[k].min(v[k]); out.max[k] = out.max[k].max(v[k]); }
            out.data.push([v[0], v[1], v[2], n[0], n[1], n[2]]);
        }
    }
    out
}
/// The bin that is shown stacked on `b`, and how many fit side by side.
fn above(b: &Bin) -> (Bin, i64) {
    let one = Bin { wide: 1.0, rail: 1.0, names: b.labels().first().cloned().unwrap_or_default(), ..b.clone() };
    if b.supported() && one.check().is_ok() { (one, b.wide as i64) } else { (Bin { rail: b.wide, ..b.clone() }, 1) }
}
fn preview(b: &Bin, stacked: bool) -> Result<Preview, String> {
    let t = Instant::now();
    b.check()?;
    let mut jobs: Vec<(Bin, &'static str, Vec<[f64; 3]>)> = b.parts().into_iter().map(|p| (b.clone(), p, vec![[0.0; 3]])).collect();
    if stacked {
        let (top, n) = above(b);
        for p in top.parts() { jobs.push((top.clone(), p, (0..n).map(|i| [i as f64 * UNIT, 0.0, b.height]).collect())); }
    }
    let own = b.parts().len();
    let meshes = std::thread::scope(|s| {
        let all: Vec<_> = jobs.iter().enumerate().map(|(i, (b, p, at))| s.spawn(move || {
            let (m, letters) = match if *p == "nameplates" { b.two_tone() } else { None } { Some([m, l]) => (m, Some(l)), None => (b.placed(p), None) };
            m.status().map_err(|e| format!("The {p} could not be made: {e}"))?;
            let colour = match *p { "bin" if i < own => paint(&b.style), "bin" => paint(&b.style).map(|c| c * 0.8 + 0.17), "nameplates" => CREAM, "cleat" => [0.72, 0.56, 0.36], "letters" => SOFT, _ => SOFT };
            Ok::<_, String>(at.iter().flat_map(|a| [Some((&m, colour)), letters.as_ref().map(|l| (l, SOFT))].into_iter().flatten()
                .map(move |(m, colour)| mesh(&m.translate(a[0], a[1], a[2]), colour))).collect::<Vec<_>>())
        })).collect();
        all.into_iter().map(|j| j.join().map_err(|_| "Something went wrong making this bin.".to_string())?).collect::<Result<Vec<_>, String>>()
    })?;
    Ok(Preview { meshes: meshes.into_iter().flatten().filter(|m| !m.data.is_empty()).collect(), size: b.size(), shrunk: b.shrunk(), took: t.elapsed() })
}

/// What a slider needs to know about its number.
pub(crate) struct Slide<'a> { pub title: &'a str, pub range: std::ops::RangeInclusive<f64>, pub step: f64, pub unit: &'a str, pub hint: &'a str, pub warn: Option<&'a str> }
/// A number with its slider. It only takes values that work; if it was moved, the
/// answer says what was wrong with the value asked for, if anything.
pub(crate) fn slide(ui: &mut Ui, s: Slide, v: &mut f64, check: impl Fn(f64) -> Result<(), String>) -> Option<Option<String>> {
    let Slide { title, range, step, unit, hint, warn } = s;
    ui.add_space(6.0);
    let l = ui.label(RichText::new(title).font(bold(13.5)));
    let digits = if step >= 1.0 { 0 } else if step >= 0.1 { 1 } else { 2 };
    let (old, mut moved) = (*v, None);
    let mut x = old;
    let mut limit = |x: &mut f64| if limits::round_to(*x, digits) != old {
        let (y, said) = limits::nearest(*x, old, range.clone(), digits, unit, &check);
        *x = y;
        moved = Some(said);
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = ui.available_width() - 100.0;
        ui.add(egui::Slider::new(&mut x, range.clone()).step_by(step).show_value(false)).labelled_by(l.id);
        limit(&mut x);
        let was = x;
        let n = egui::DragValue::new(&mut x).speed(step * 0.25).fixed_decimals(digits).update_while_editing(false).suffix(unit);
        ui.add_sized([88.0, 28.0], n).labelled_by(l.id);
        if x != was { limit(&mut x); }
    });
    *v = limits::round_to(x, digits);
    if let Some(w) = warn { note(ui, w, DANGER); }
    if !hint.is_empty() { note(ui, hint, MUTED); }
    moved
}

/// Says what was changed to make a design work. Where the next thing below it goes.
pub(crate) fn fixed_note(ui: &mut Ui, at: egui::Pos2, inner: Rect, warn: Option<&Note>) -> egui::Pos2 {
    let Some(n) = warn.filter(|n| n.name.is_none()) else { return at };
    let top = at.y + if at.x > inner.left() { 39.0 } else { 0.0 };
    let r = ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(pos2(inner.left(), top), vec2(inner.width().min(560.0), 200.0))), |ui| {
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, ACCENT)).corner_radius(10).inner_margin(12)
            .show(ui, |ui| ui.add(egui::Label::new(RichText::new(&n.text).size(13.0).color(INK)).wrap())).response.rect
    }).inner;
    pos2(inner.left(), r.bottom() + 8.0)
}

pub struct BinsTab {
    pub b: Bin,
    /// The last settings that worked, and what was put right to get there.
    good: Bin,
    pub warn: Option<Note>,
    pub stacked: bool,
    pub viewer: Viewer,
    folder: Option<PathBuf>,
    jobs: Sender<(Bin, bool)>,
    send: Sender<Done>,
    done: Receiver<Done>,
    wake: Arc<dyn Fn() + Send + Sync>,
    open: HashSet<&'static str>,
    sent: Option<(Bin, bool)>,
    sent_at: Instant,
    pub busy: usize,
    /// Fit the view to the next model, because more or less is shown.
    refit: bool,
    size: Option<[f64; 3]>,
    shrunk: Vec<String>,
    pub status: String,
    pub error: Option<String>,
    saving: bool,
    kept: Value,
    kept_at: Instant,
}
impl BinsTab {
    /// Also says whether this tab was showing when the app was closed.
    pub fn new(cc: &eframe::CreationContext<'_>, folder: Option<PathBuf>) -> (Self, bool) {
        let old: Value = folder.as_ref().and_then(|f| std::fs::read(f.join("bins.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let (jobs, todo) = channel::<(Bin, bool)>();
        let (send, done) = channel();
        let ctx = cc.egui_ctx.clone();
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || ctx.request_repaint());
        let (out, ping) = (send.clone(), wake.clone());
        std::thread::spawn(move || while let Ok(mut job) = todo.recv() {
            let mut n = 1;
            while let Ok(newer) = todo.try_recv() { job = newer; n += 1; }
            if out.send(Done::Preview(n, guard(|| preview(&job.0, job.1)))).is_err() { break; }
            ping();
        });
        let mut viewer = Viewer::new(cc.wgpu_render_state.clone());
        (viewer.theta, viewer.phi) = (296f32.to_radians(), 25f32.to_radians());
        let on = old["showing"] == true;
        (BinsTab { b: Bin::from_json(&old["bin"]), good: Bin::default(), warn: None, stacked: old["stacked"] == true, viewer, folder, jobs, send, done, wake, open: HashSet::new(), sent: None, sent_at: Instant::now(),
            busy: 0, refit: false, size: None, shrunk: vec![], status: String::new(), error: None, saving: false, kept: old, kept_at: Instant::now() }, on)
    }
    pub fn reset(&mut self) { self.b = Bin::default(); self.warn = None; }
    pub fn hear(&mut self) {
        while let Ok(d) = self.done.try_recv() {
            match d {
                Done::Preview(n, r) => {
                    self.busy -= n;
                    match r {
                        Ok(p) => {
                            let all: Vec<Shown> = p.meshes.iter().map(|m| Shown { name: "bin", data: &m.data, min: m.min, max: m.max, colour: m.colour }).collect();
                            self.viewer.set(&all);
                            if std::mem::take(&mut self.refit) { self.viewer.fit(); }
                            self.status = format!("Rendered in {:.1} s", p.took.as_secs_f64().max(0.05));
                            (self.size, self.shrunk, self.error) = (Some(p.size), p.shrunk, None);
                        }
                        Err(e) => { self.error = Some(e); self.status = "Not rendered".into(); }
                    }
                }
                Done::Saved(r) => {
                    self.saving = false;
                    match r {
                        Ok(Some(p)) => self.status = format!("Saved {}", p.file_name().unwrap_or_default().to_string_lossy()),
                        Ok(None) => {}
                        Err(e) => self.error = Some(e),
                    }
                }
            }
        }
    }
    /// Renders and saves what has changed.
    pub fn keep_up(&mut self, ctx: &egui::Context, showing: bool) {
        if self.b != self.good {
            self.warn = self.b.settle(&self.good);
            self.good = self.b.clone();
        }
        let now = (self.b.clone(), self.stacked);
        if showing && self.sent.as_ref() != Some(&now) {
            let _ = self.jobs.send(now.clone());
            self.sent = Some(now);
            self.busy += 1;
            self.sent_at = Instant::now();
        }
        if self.kept != self.state(showing) {
            if self.kept_at.elapsed() > Duration::from_millis(400) { self.keep(showing); } else { ctx.request_repaint_after(Duration::from_millis(420)); }
        }
    }
    fn state(&self, showing: bool) -> Value { json!({"bin": self.b.to_json(), "stacked": self.stacked, "showing": showing}) }
    pub fn keep(&mut self, showing: bool) {
        self.kept = self.state(showing);
        self.kept_at = Instant::now();
        let Some(f) = &self.folder else { return };
        // Written beside it first, so a crash cannot leave half a file.
        let tmp = f.join("bins.tmp");
        let r = std::fs::create_dir_all(f).and_then(|_| std::fs::write(&tmp, format!("{:#}", self.kept))).and_then(|_| std::fs::rename(&tmp, f.join("bins.json")));
        if let Err(e) = r { eprintln!("bin settings not saved: {e}"); }
    }

    // ---------------------------------------------------------- options ---
    fn number(&mut self, ui: &mut Ui, title: &str, name: &'static str, step: f64, unit: &str, hint: &str) {
        let old = self.b.clone();
        let mut v = old.num(name);
        let warn = self.warn.as_ref().filter(|w| w.name.as_deref() == Some(name)).map(|w| w.text.clone());
        let s = Slide { title, range: Bin::range(name), step, unit, hint, warn: warn.as_deref() };
        if let Some(said) = slide(ui, s, &mut v, |x| { let mut b = old.clone(); b.set_num(name, x); b.check() }) {
            self.b.set_num(name, v);
            if self.b.check().is_ok() { self.good = self.b.clone(); }
            self.warn = said.map(|text| Note { name: Some(name.into()), text });
        }
    }
    pub(crate) fn title(ui: &mut Ui, text: &str) { ui.add_space(6.0); ui.label(RichText::new(text).font(bold(13.5))); }
    pub(crate) fn toggle(ui: &mut Ui, text: &str, hint: &str, on: &mut bool) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(text).font(bold(13.5)));
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| switch(ui, on, text));
        });
        if !hint.is_empty() { note(ui, hint, MUTED); }
    }
    fn section(&mut self, ui: &mut Ui, id: &'static str, title: &str, summary: String, add: impl FnOnce(&mut Self, &mut Ui)) {
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(10).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let open = self.open.contains(id);
            if section_bar(ui, title, &summary, open) && !self.open.remove(id) { self.open.insert(id); }
            if open {
                ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, LINE));
                egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 14, top: 6, bottom: 12 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.push_id(id, |ui| add(self, ui));
                });
            }
        });
        ui.add_space(6.0);
    }
    pub fn panel(&mut self, ui: &mut Ui) {
        let b = &self.b;
        let on = |x: bool, t: &str| if x { Some(t.to_string()) } else { None };
        let soft = [on(b.has_mat(), "Mat"), on(b.feet, "feet")].into_iter().flatten().collect::<Vec<_>>().join(" and ");
        let sums = [format!("{} × {} squares · {} mm tall", b.wide, b.deep, g6(b.height)),
            match (b.open(), b.supported(), b.support.as_str()) { (true, false, _) => "Open front".into(), (false, false, _) => "Closed".into(), (o, _, s) => format!("{}, {}", if o { "Open front" } else { "Closed" }, if s == "full" { "full dividers" } else { "supports" }) },
            match b.plate.as_str() { "slide" => format!("Replaceable, {}", match b.labels().len() { 0 => "blank".into(), 1 => "1 plate".into(), n => format!("{n} plates") }), "built" => "Built in".into(), _ => "None".into() },
            if soft.is_empty() { "None".into() } else { cap(&soft) }, match b.mount.as_str() { "cleat" => "French cleat", "screws" => "Screw holes", _ => "None" }.into(), STYLES.iter().find(|s| s.0 == b.style).map_or(String::new(), |s| s.1.into()), format!("{} mm gap", g6(b.stack_gap))];
        let [size, shape, plate, soft, wall, style, fit] = sums;
        self.section(ui, "style", "Style", style, |me, ui| {
            ui.add_space(4.0);
            for pair in STYLES.chunks(2) {
                let names: Vec<(&str, &str)> = pair.iter().map(|s| (s.0, s.1)).collect();
                choose(ui, &mut me.b.style, &names);
                ui.add_space(2.0);
            }
            if let Some(s) = STYLES.iter().find(|s| s.0 == me.b.style) { note(ui, s.2, MUTED); }
            if !me.b.plain() { note(ui, "Styles only change the outside. They all stack on each other.", MUTED); return; }
            Self::title(ui, "Texture on the sides and back");
            egui::ComboBox::from_id_salt("texture").selected_text(cap(&me.b.texture)).width(ui.available_width()).height(420.0).show_ui(ui, |ui| {
                for t in TEXTURES { ui.selectable_value(&mut me.b.texture, t.into(), cap(t)); }
            });
            if me.b.texture != "none" { me.number(ui, "Pattern size", "pattern_size", 0.5, " mm", ""); }
        });
        self.section(ui, "size", "Size", size, |me, ui| {
            note(ui, format!("Every bin covers whole {UNIT} mm squares. That keeps the stacking lugs evenly spaced, so any size stacks on any other."), MUTED);
            me.number(ui, "Width", "wide", 1.0, " sq", &format!("{} mm", g6(me.b.wide * UNIT)));
            me.number(ui, "Depth", "deep", 1.0, " sq", &format!("{} mm", g6(me.b.deep * UNIT)));
            me.number(ui, "Height", "height", 5.0, " mm", "Each bin adds exactly this much to a stack, so two 50 mm bins reach as high as one 100 mm bin.");
        });
        self.section(ui, "shape", "Shape", shape, |me, ui| {
            Self::title(ui, "Front");
            choose(ui, &mut me.b.front, &[("open", "Open"), ("closed", "Closed")]);
            note(ui, if me.b.open() { "Low front, so you can reach in while bins are stacked." } else { "Four full-height sides, like a box." }, MUTED);
            if me.b.open() { me.number(ui, "Front height", "front_height", 1.0, " mm", ""); }
            Self::toggle(ui, "Scoop front", "Rounds the corner between the floor and the front, so small parts slide up and out. It replaces the TPU mat.", &mut me.b.scoop);
            if me.b.scoop {
                me.number(ui, "Scoop radius", "scoop_size", 1.0, " mm", "");
                let r = me.b.scoop_radius();
                if r < me.b.scoop_size - 0.01 { note(ui, format!("There is room for {} mm in this bin.", g6((r * 10.0).round() / 10.0)), MUTED); }
            }
            if me.b.wide > 1.0 {
                Self::title(ui, "Support for smaller bins");
                choose(ui, &mut me.b.support, &[("rib", "Part way"), ("full", "Full dividers"), ("none", "None")]);
                note(ui, match me.b.support.as_str() {
                    "none" => "One open space. Only bins this wide or wider can stack on it.",
                    "full" => "A wall at every square, front to back. It also makes separate compartments.",
                    _ if me.b.open() => "Walls that stop short of the front, so narrower bins can stack on top.",
                    _ => "A wall at every square, so narrower bins can stack on top.",
                }, MUTED);
            }
            if me.b.open() && me.b.deep > 1.0 { note(ui, "Bins that are less deep than this one go at the back, behind the sloped sides.", MUTED); }
            me.number(ui, "Wall", "wall", 0.1, " mm", if me.b.plain() { "Walls thicken to a 5 mm edge at the top for stacking." } else { "At the thinnest. The style's relief adds 1.2 mm." });
        });
        self.section(ui, "plate", "Nameplate", plate, |me, ui| {
            choose(ui, &mut me.b.plate, &[("slide", "Replaceable"), ("built", "Built in"), ("none", "None")]);
            note(ui, match me.b.plate.as_str() { "slide" => "Slides down into the front and clicks. Plates swap between bins of the same width.", "built" => "Lettering printed as part of the front.", _ => "A plain front." }, MUTED);
            if me.b.plate == "none" { return; }
            Self::title(ui, "Design");
            for row in [&DESIGNS[..1], &DESIGNS[1..4], &DESIGNS[4..]] {
                let names: Vec<(&str, &str)> = row.iter().map(|s| (s.0, s.1)).collect();
                choose(ui, &mut me.b.plate_design, &names);
            }
            if let Some(s) = DESIGNS.iter().find(|s| s.0 == me.b.plate_design) { note(ui, s.2, MUTED); }
            Self::title(ui, if me.b.plate == "slide" { "Names" } else { "Name" });
            let r = ui.add(egui::TextEdit::singleline(&mut me.b.names).hint_text("No text").char_limit(200).margin(vec2(10.0, 6.0)).desired_width(f32::INFINITY));
            r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Names"));
            if me.b.plate == "slide" { note(ui, "Put commas between names to print a plate for each: Washers, Nuts, Bolts", MUTED); }
            if !me.shrunk.is_empty() { note(ui, format!("Made smaller to fit: {}", me.shrunk.join(", ")), MUTED); }
            Self::title(ui, "Lettering");
            choose(ui, &mut me.b.letter_style, &[("raised", "Raised"), ("engraved", "Engraved"), ("inlay", "Two-colour")]);
            if me.b.letter_style == "inlay" { note(ui, "The letters are a separate file, to print in another filament.", MUTED); }
            if me.b.letter_style == "raised" && me.b.plate == "slide" { note(ui, format!("For letters in a second colour, change filament at {} mm.", g6(PLATE_T)), MUTED); }
            Self::title(ui, "Font");
            egui::ComboBox::from_id_salt("font").selected_text(me.b.font.clone()).width(ui.available_width()).show_ui(ui, |ui| {
                for f in ["Sans Bold", "Sans", "Serif Bold", "Mono Bold"] { ui.selectable_value(&mut me.b.font, f.into(), f); }
            });
            me.number(ui, "Letter height", "letters", 0.5, " mm", "");
            me.number(ui, "Nameplate height", "plate_height", 1.0, " mm", "Keep this the same on every bin so that plates can swap.");
        });
        self.section(ui, "soft", "TPU mat and feet", soft, |me, ui| {
            if me.b.scoop { note(ui, "The mat is off because this bin has a scoop front.", MUTED); }
            else { Self::toggle(ui, "Mat", "Soft liner for the bottom, printed separately in TPU. Just lay it in.", &mut me.b.mat); }
            if me.b.has_mat() {
                Self::toggle(ui, "Ribbed top", "", &mut me.b.mat_ribs);
                me.number(ui, "Mat thickness", "mat_thick", 0.2, " mm", "");
            }
            Self::toggle(ui, "Feet", "Four soft feet that push into the bottom. They hang inside the bin below, so they never get in the way of stacking.", &mut me.b.feet);
        });
        self.section(ui, "wall", "Wall mount", wall, |me, ui| {
            let was = me.b.mount.clone();
            choose(ui, &mut me.b.mount, &[("none", "None"), ("cleat", "French cleat"), ("screws", "Screw holes")]);
            // A new strip starts as long as the bin.
            if me.b.cleat() && was != "cleat" { me.b.rail = me.b.wide; }
            note(ui, match me.b.mount.as_str() {
                "cleat" => "A printed strip screws to the wall and bins hook on anywhere along it. Slide them to where you want them, or lift them off.",
                "screws" => "Countersunk holes through the back, high enough to reach over the front with a screwdriver.",
                _ => "For bins that stand on a bench or shelf.",
            }, MUTED);
            if me.b.cleat() {
                me.number(ui, "Strip length", "rail", 1.0, " sq", &format!("{} mm. Butt strips together for a longer run.", g6(me.b.rail * UNIT)));
                note(ui, "Snap the thin fins out of the slot in the back before hanging. They only hold up its lip while it prints.", MUTED);
                if me.b.locks() { note(ui, "To lock a bin in place, drive a 3 x 6 mm (or #4 x 1/4\") countersunk screw through either small hole inside the back, into the strip.", MUTED); }
                else if me.b.open() { note(ui, format!("No lock screw holes: a screwdriver can't get over the front. They come back at a “Height” of {} mm, or with a lower front.", g6(me.b.lock_from().ceil())), MUTED); }
                else { note(ui, "No lock screw holes: a screwdriver can't reach the back of a closed bin.", MUTED); }
                note(ui, format!("The top of a bin comes {} mm above the bottom edge of the strip. Lift it {LIFT} mm to take it off.", g6(STRIP_DOWN)), MUTED);
            }
            if me.b.mounted() {
                me.number(ui, "Screw hole", "screw", 0.1, " mm", "4.2 mm suits a 4 mm or #8 countersunk screw. Use studs or wall anchors.");
                note(ui, "The back wall gets thicker inside. The outside size and the stacking stay the same.", MUTED);
            }
        });
        self.section(ui, "fit", "Fit", fit, |me, ui| {
            note(ui, "Printers vary. Download the fit test first: a small bin with a plate and feet. Print the bin twice and stack them.", MUTED);
            me.number(ui, "Stacking gap", "stack_gap", 0.05, " mm", "Room round each lug. Raise it if bins are hard to stack or lift off. Use the same gap for every bin.");
            me.number(ui, "Nameplate gap", "plate_gap", 0.05, " mm", "Raise it if plates are hard to slide in.");
            me.number(ui, "Mat gap", "mat_gap", 0.1, " mm", "");
        });
    }

    // ------------------------------------------------------------ stage ---
    pub fn stage(&mut self, ui: &mut Ui, frame: &eframe::Frame, to: Option<&PathBuf>) {
        let rect = ui.max_rect();
        backdrop(ui, rect);
        let r = ui.interact(rect, ui.scope_id().with("bins view"), Sense::click_and_drag());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, true, "3D preview of the bin. Drag to rotate, scroll to zoom, right-drag to pan."));
        look_round(ui, &r.on_hover_cursor(egui::CursorIcon::Grab), rect, &mut self.viewer);
        let inner = rect.shrink(16.0);
        let busy = self.busy > 0 && self.sent_at.elapsed() > Duration::from_millis(150);
        if self.busy > 0 { ui.request_repaint_after(Duration::from_millis(80)); }
        let status = if self.saving { "Saving…".to_string() } else if busy { "Rendering…".into() } else { self.status.clone() };
        status_line(ui, inner, &status, busy || self.saving);
        let mut at = inner.min;
        if let Some([w, d, h]) = self.size.map(|s| s.map(g6)) {
            let (l, r) = (inner.left(), inner.right() - 220.0);
            at = chip(ui, at, "Outside", &format!("{w} × {d} × {h} mm"), false, r, l);
            if self.stacked {
                let (_, n) = above(&self.b);
                at = chip(ui, at, "On top", &if n > 1 { format!("{n} bins, one square wide") } else { "another the same size".into() }, false, r, l);
            }
        }
        at = fixed_note(ui, at, inner, self.warn.as_ref());
        if let Some(e) = self.error.clone() {
            let top = at.y + if at.x > inner.left() { 39.0 } else { 0.0 };
            ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(pos2(inner.left(), top), vec2(inner.width().min(560.0), 200.0))), |ui| {
                egui::Frame::new().fill(DANGER_BG).stroke(Stroke::new(1.0, DANGER_LINE)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(e).size(13.0).color(DANGER)).wrap());
                    if self.size.is_some() { note(ui, "Still showing the last version that worked.", DANGER); }
                });
            });
        }
        let (a, b) = (card_size(ui, "bin view"), card_size(ui, "bin files"));
        let up = if a.x + b.x + 12.0 > inner.width() { b.y + 8.0 } else { 0.0 };
        floating(ui, "bin view", Rect::from_min_size(pos2(inner.left(), inner.bottom() - up - a.y), a), |ui| {
            note(ui, "Show stacked", MUTED);
            if switch(ui, &mut self.stacked, "Show stacked") { self.refit = true; }
            if ui.add(quiet("Fit view")).clicked() { self.viewer.fit(); }
            let spin = self.viewer.spin;
            let s = if spin { egui::Button::new(RichText::new("Spin").color(ACCENT)).fill(ACCENT_SOFT).stroke(Stroke::NONE) } else { quiet("Spin") };
            if ui.add(s).clicked() { self.viewer.spin = !spin; }
        });
        let width = b.x.min(inner.width());
        floating(ui, "bin files", Rect::from_min_size(pos2(inner.right() - width, inner.bottom() - b.y), vec2(width, b.y)), |ui| {
            note(ui, "Download STL", MUTED);
            let free = !self.saving;
            for p in self.b.parts() {
                let name = match p { "nameplates" => "Nameplates", "letters" => "Letters", "mat" => "Mat", "feet" => "Feet", "cleat" => "Wall strip", _ => "Bin" };
                if ui.add_enabled(free, egui::Button::new(name)).clicked() { self.save(p, frame, to); }
            }
            if ui.add_enabled(free, egui::Button::new("Fit test")).on_hover_text("A small bin, plate and feet to check the fits before a long print").clicked() { self.save("test", frame, to); }
            if ui.add_enabled(free, primary("All parts (.zip)")).clicked() { self.save("all", frame, to); }
        });
    }
    fn save(&mut self, part: &'static str, frame: &eframe::Frame, to: Option<&PathBuf>) {
        self.saving = true;
        let (b, to) = (self.b.clone(), to.cloned());
        let zip = matches!(part, "all" | "test");
        let ask = rfd::FileDialog::new().set_parent(frame).set_title("Save").add_filter(if zip { "Zip file" } else { "STL file" }, &[if zip { "zip" } else { "stl" }]);
        let (out, ping) = (self.send.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let r = guard(|| {
                let (name, data) = match part {
                    "all" => (format!("bin_{}.zip", b.tag()), b.zip(false)?),
                    "test" => ("bin_fit_test.zip".into(), b.test_piece().zip(true)?),
                    p => (format!("bin_{}_{p}.stl", b.tag()), b.stl(p)?),
                };
                let path = match to { Some(d) => Some(d.join(name)), None => ask.set_file_name(name).save_file() };
                let Some(path) = path else { return Ok(None) };
                std::fs::write(&path, data).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
                Ok(Some(path))
            });
            let _ = out.send(Done::Saved(r));
            ping();
        });
    }
}
