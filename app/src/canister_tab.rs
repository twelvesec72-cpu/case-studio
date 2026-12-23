//! The Canisters tab: its options, its 3D view and its downloads.
use crate::app::{ask_image, card_size, floating, logo_picker, look_round, status_line};
use crate::bins::TEXTURES;
use crate::bins_tab::{fixed_note, mesh, slide, BinsTab, Mesh, Slide};
use crate::limits::Note;
use crate::canister::{Can, Jar, STYLES};
use crate::look::*;
use crate::model::Logo;
use crate::settings::{cap, drop_logos, find_logo, keep_logo, LogoPick};
use crate::solid::g6;
use crate::viewer::{Shown, Viewer};
use crate::logo;
use eframe::egui::{self, pos2, vec2, Color32, Rect, RichText, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

const INLAY: [f32; 3] = [0.17, 0.18, 0.19];
/// The start of the name a logo's file is kept under.
const KEPT: &str = "canister-logo-";

/// Old shop colours for each style: body, then lid.
fn paint(style: &str) -> [[f32; 3]; 2] {
    match style {
        "oil drum" => [[0.20, 0.36, 0.48], [0.86, 0.80, 0.66]],
        "grease tin" => [[0.60, 0.20, 0.15], [0.30, 0.31, 0.32]],
        "fuel cap" => [[0.86, 0.80, 0.66], [0.66, 0.18, 0.13]],
        "piston" => [[0.55, 0.57, 0.58], [0.30, 0.32, 0.34]],
        "deco" => [[0.26, 0.50, 0.48], [0.86, 0.80, 0.66]],
        _ => [[0.45, 0.47, 0.29], [0.33, 0.34, 0.24]],
    }
}
/// What is made: the settings, the logo, and whether the lid is shown lifted off.
type Job = (Can, Option<LogoPick>, bool);
struct Preview { meshes: Vec<Mesh>, size: [f64; 2], holds: f64, shrunk: (bool, bool), shape: Vec<[[f32; 2]; 3]>, took: Duration }
enum Done { Preview(usize, Result<Preview, String>), Saved(Result<Option<PathBuf>, String>), Logo(Result<Option<LogoPick>, String>) }

fn guard<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("Something went wrong making this canister. Change a setting and try again.".into()))
}
type Cache = Option<(LogoPick, Arc<Logo>)>;
fn jar(c: &Can, l: &Option<LogoPick>, cache: &mut Cache) -> Result<Jar, String> {
    if let Some(l) = l {
        if cache.as_ref().is_none_or(|c| c.0 != *l) { *cache = Some((l.clone(), logo::load(&l.data, l.threshold, l.invert)?.into())); }
    }
    let j = Jar::new(c.clone(), l.as_ref().and_then(|_| cache.as_ref().map(|c| c.1.clone())));
    j.check()?;
    Ok(j)
}
fn preview((c, l, open): &Job, cache: &mut Cache) -> Result<Preview, String> {
    let t = Instant::now();
    let j = jar(c, l, cache)?;
    let (body, lid) = (paint(&c.style)[0], paint(c.lid())[1]);
    let up = if *open { j.size()[1] - j.shoulder() + 4.0 } else { 0.0 };
    let meshes = std::thread::scope(|s| {
        let all: Vec<_> = j.parts().into_iter().map(|p| { let j = &j; s.spawn(move || {
            let m = j.placed(p);
            m.status().map_err(|e| format!("The {p} could not be made: {e}"))?;
            Ok::<_, String>(match p { "body" => mesh(&m, body), "lid" => mesh(&m.translate(0.0, 0.0, up), lid), _ => mesh(&m.translate(0.0, 0.0, up), INLAY) })
        }) }).collect();
        all.into_iter().map(|j| j.join().map_err(|_| "Something went wrong making this canister.".to_string())?).collect::<Result<Vec<_>, String>>()
    })?;
    let shape = j.logo.as_ref().map(|l| {
        let pts: Vec<[f64; 2]> = l.loops.iter().flatten().copied().collect();
        manifold3d::triangulate_polygons(&l.loops, 1e-9).unwrap_or_default().iter().map(|t| t.map(|i| pts[i as usize].map(|x| x as f32))).collect()
    }).unwrap_or_default();
    Ok(Preview { meshes, size: j.size(), holds: j.holds(), shrunk: j.shrunk(), shape, took: t.elapsed() })
}

pub struct CanisterTab {
    pub c: Can,
    /// The last settings that worked, and what was put right to get there.
    good: Can,
    pub warn: Option<Note>,
    pub logo: Option<LogoPick>,
    /// Show the lid lifted off.
    pub lifted: bool,
    pub viewer: Viewer,
    folder: Option<PathBuf>,
    jobs: Sender<Job>,
    send: Sender<Done>,
    done: Receiver<Done>,
    wake: Arc<dyn Fn() + Send + Sync>,
    open: HashSet<&'static str>,
    sent: Option<Job>,
    sent_at: Instant,
    pub busy: usize,
    /// Fit the view to the next model, because it is taller or shorter.
    refit: bool,
    size: Option<[f64; 2]>,
    holds: f64,
    shrunk: (bool, bool),
    shape: Vec<[[f32; 2]; 3]>,
    logo_error: String,
    pub status: String,
    pub error: Option<String>,
    saving: bool,
    kept: (Job, bool),
    kept_at: Instant,
}
impl CanisterTab {
    /// Also says whether this tab was showing when the app was closed.
    pub fn new(cc: &eframe::CreationContext<'_>, folder: Option<PathBuf>) -> (Self, bool) {
        let old: Value = folder.as_ref().and_then(|f| std::fs::read(f.join("canisters.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let (jobs, todo) = channel::<Job>();
        let (send, done) = channel();
        let ctx = cc.egui_ctx.clone();
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || ctx.request_repaint());
        let (out, ping) = (send.clone(), wake.clone());
        std::thread::spawn(move || {
            let mut cache = None;
            while let Ok(mut job) = todo.recv() {
                let mut n = 1;
                while let Ok(newer) = todo.try_recv() { job = newer; n += 1; }
                if out.send(Done::Preview(n, guard(|| preview(&job, &mut cache)))).is_err() { break; }
                ping();
            }
        });
        let mut viewer = Viewer::new(cc.wgpu_render_state.clone());
        (viewer.theta, viewer.phi) = (285f32.to_radians(), 34f32.to_radians());
        let (c, logo) = (Can::from_json(&old["canister"]), folder.as_ref().and_then(|f| find_logo(&old["logo"], f, KEPT)));
        let (lifted, on) = (old["lifted"] != false, old["showing"] == true);
        (CanisterTab { kept: ((c.clone(), logo.clone(), lifted), on), c, good: Can::default(), warn: None, logo, lifted, viewer, folder, jobs, send, done, wake, open: HashSet::new(), sent: None, sent_at: Instant::now(),
            busy: 0, refit: false, size: None, holds: 0.0, shrunk: (false, false), shape: vec![], logo_error: String::new(), status: String::new(), error: None, saving: false, kept_at: Instant::now() }, on)
    }
    pub fn reset(&mut self) { (self.c, self.logo) = (Can::default(), None); self.warn = None; self.logo_error.clear(); }
    pub fn hear(&mut self) {
        while let Ok(d) = self.done.try_recv() {
            match d {
                Done::Preview(n, r) => {
                    self.busy -= n;
                    match r {
                        Ok(p) => {
                            let all: Vec<Shown> = p.meshes.iter().filter(|m| !m.data.is_empty()).map(|m| Shown { name: "canister", data: &m.data, min: m.min, max: m.max, colour: m.colour }).collect();
                            self.viewer.set(&all);
                            if std::mem::take(&mut self.refit) { self.viewer.fit(); }
                            self.status = format!("Rendered in {:.1} s", p.took.as_secs_f64().max(0.05));
                            (self.size, self.holds, self.shrunk, self.shape, self.error) = (Some(p.size), p.holds, p.shrunk, p.shape, None);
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
                Done::Logo(Ok(l)) => if l.is_some() { self.logo = l; self.logo_error.clear(); },
                Done::Logo(Err(e)) => self.logo_error = e,
            }
        }
    }
    fn job(&self) -> Job { (self.c.clone(), self.logo.clone(), self.lifted) }
    /// Renders and saves what has changed.
    pub fn keep_up(&mut self, ctx: &egui::Context, showing: bool) {
        if self.c != self.good {
            self.warn = self.c.settle(&self.good);
            self.good = self.c.clone();
        }
        let now = self.job();
        if showing && self.sent.as_ref() != Some(&now) {
            let _ = self.jobs.send(now.clone());
            self.sent = Some(now.clone());
            self.busy += 1;
            self.sent_at = Instant::now();
        }
        if self.kept != (now, showing) {
            if self.kept_at.elapsed() > Duration::from_millis(400) { self.keep(showing); } else { ctx.request_repaint_after(Duration::from_millis(420)); }
        }
    }
    pub fn keep(&mut self, showing: bool) {
        self.kept = (self.job(), showing);
        self.kept_at = Instant::now();
        let Some(f) = &self.folder else { return };
        let write = || {
            std::fs::create_dir_all(f)?;
            let logo = keep_logo(self.logo.as_ref(), f, KEPT)?;
            let all = json!({"canister": self.c.to_json(), "logo": logo, "lifted": self.lifted, "showing": showing});
            // Written beside it first, so a crash cannot leave half a file.
            let tmp = f.join("canisters.tmp");
            std::fs::write(&tmp, format!("{all:#}"))?;
            std::fs::rename(&tmp, f.join("canisters.json"))?;
            drop_logos(&logo, f, KEPT)
        };
        if let Err(e) = write() { eprintln!("canister settings not saved: {e}"); }
    }
    fn pick(&self, ask: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        let (out, ping) = (self.send.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let _ = out.send(Done::Logo(guard(|| {
                let Some(path) = ask() else { return Ok(None) };
                let data = std::fs::read(&path).map_err(|e| format!("That file could not be opened: {e}"))?;
                LogoPick::new(&path.file_name().unwrap_or_default().to_string_lossy(), data).map(Some)
            })));
            ping();
        });
    }
    /// Uses a file as the logo, as if it had been chosen.
    pub fn use_logo(&mut self, path: PathBuf) {
        self.open.insert("logo");
        self.pick(move || Some(path));
    }

    // ---------------------------------------------------------- options ---
    fn section(&mut self, ui: &mut Ui, id: &'static str, title: &str, summary: String, add: impl FnOnce(&mut Self, &mut Ui)) {
        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(10).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let open = self.open.contains(id);
            if section_bar(ui, title, &summary, open) && !self.open.remove(id) { self.open.insert(id); }
            if open {
                ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, LINE));
                egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 14, top: 6, bottom: 12 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.push_id(("canister", id), |ui| add(self, ui));
                });
            }
        });
        ui.add_space(6.0);
    }
    fn number(&mut self, ui: &mut Ui, title: &str, name: &'static str, step: f64, unit: &str, hint: &str) {
        let old = self.c.clone();
        let mut v = old.num(name);
        let warn = self.warn.as_ref().filter(|w| w.name.as_deref() == Some(name)).map(|w| w.text.clone());
        let s = Slide { title, range: Can::range(name), step, unit, hint, warn: warn.as_deref() };
        if let Some(said) = slide(ui, s, &mut v, |x| { let mut c = old.clone(); c.set_num(name, x); c.check() }) {
            self.c.set_num(name, v);
            if self.c.check().is_ok() { self.good = self.c.clone(); }
            self.warn = said.map(|text| Note { name: Some(name.into()), text });
        }
    }
    fn words(ui: &mut Ui, title: &str, v: &mut String) {
        BinsTab::title(ui, title);
        ui.add(egui::TextEdit::singleline(v).hint_text("No text").char_limit(60).margin(vec2(10.0, 6.0)).desired_width(f32::INFINITY))
            .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, title));
    }
    pub fn panel(&mut self, ui: &mut Ui, frame: &eframe::Frame) {
        let c = &self.c;
        let named = |n: &str| STYLES.iter().find(|s| s.0 == n).map_or("", |s| s.1);
        let style = if c.lid() == c.style { named(&c.style).to_string() } else { format!("{}, {} lid", named(&c.style), named(c.lid()).to_lowercase()) };
        let size = format!("{} × {} mm inside", g6(c.inside), g6(c.depth));
        let texture = if c.texture == "none" { "None".into() } else { cap(&c.texture) };
        let edge = c.place == "edge";
        let said: Vec<&str> = [c.words.trim(), if edge { c.words2.trim() } else { "" }].into_iter().filter(|t| !t.is_empty()).collect();
        let (words, image) = (if said.is_empty() { "None".into() } else { said.join(" · ") }, self.logo.as_ref().map_or("None".into(), |l| l.name.clone()));
        let fit = format!("{} mm gap", g6(c.gap));
        self.section(ui, "style", "Style", style, |me, ui| {
            BinsTab::title(ui, "Container");
            for pair in STYLES.chunks(2) {
                choose(ui, &mut me.c.style, &pair.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>());
                ui.add_space(2.0);
            }
            if let Some(s) = STYLES.iter().find(|s| s.0 == me.c.style) { note(ui, s.2[0], MUTED); }
            BinsTab::title(ui, "Lid");
            choose(ui, &mut me.c.lid_style, &[("match", "Match the container")]);
            ui.add_space(2.0);
            for pair in STYLES.chunks(2) {
                choose(ui, &mut me.c.lid_style, &pair.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>());
                ui.add_space(2.0);
            }
            if let Some(s) = STYLES.iter().find(|s| s.0 == me.c.lid()) { note(ui, s.2[1], MUTED); }
            note(ui, "Any lid fits any container made with the same inside width, wall and thread, so you can swap them after printing too.", MUTED);
        });
        self.section(ui, "size", "Size", size, |me, ui| {
            me.number(ui, "Inside width", "inside", 1.0, " mm", "Across the opening.");
            me.number(ui, "Inside depth", "depth", 1.0, " mm", "From the floor to the rim.");
            me.number(ui, "Wall", "wall", 0.1, " mm", "At the thinnest, under the texture.");
            BinsTab::toggle(ui, "Straight inside", if me.c.straight { "The same width all the way down, so everything tips straight out. Uses more filament." } else { "Off: it is wider below the neck, which holds more and uses less filament." }, &mut me.c.straight);
        });
        self.section(ui, "texture", "Texture", texture, |me, ui| {
            BinsTab::title(ui, "Pattern");
            egui::ComboBox::from_id_salt("canister texture").selected_text(cap(&me.c.texture)).width(ui.available_width()).height(420.0).show_ui(ui, |ui| {
                for t in TEXTURES { ui.selectable_value(&mut me.c.texture, t.into(), cap(t)); }
            });
            if me.c.texture == "none" { return; }
            me.number(ui, "Pattern size", "pattern_size", 0.5, " mm", "Stretched very slightly so that it meets itself round the back, with no seam.");
            BinsTab::toggle(ui, "On the lid top too", "It keeps clear of the text and logo.", &mut me.c.lid_texture);
        });
        self.section(ui, "text", "Lid text", words, |me, ui| {
            BinsTab::title(ui, "Position");
            choose(ui, &mut me.c.place, &[("centre", "Centre"), ("edge", "Round the edge")]);
            let edge = me.c.place == "edge";
            Self::words(ui, if edge { "Along the top" } else { "Text" }, &mut me.c.words);
            if edge { Self::words(ui, "Along the bottom", &mut me.c.words2); }
            BinsTab::title(ui, "Font");
            egui::ComboBox::from_id_salt("canister font").selected_text(me.c.font.clone()).width(ui.available_width()).show_ui(ui, |ui| {
                for f in ["Sans Bold", "Sans", "Serif Bold", "Mono Bold"] { ui.selectable_value(&mut me.c.font, f.into(), f); }
            });
            me.number(ui, "Letter height", "letters", 0.5, " mm", if me.shrunk.0 { "Made smaller to fit the lid." } else { "" });
            me.finish(ui);
        });
        self.section(ui, "logo", "Lid logo", image, |me, ui| {
            BinsTab::title(ui, "Image");
            if logo_picker(ui, &mut me.logo, &mut me.logo_error, &me.shape) {
                let ask = ask_image(frame);
                me.pick(move || ask.pick_file());
            }
            if me.logo.is_none() { return; }
            me.number(ui, "Logo width", "logo_size", 1.0, " mm", if me.shrunk.1 { "Made smaller to fit the lid." } else { "" });
            me.finish(ui);
        });
        self.section(ui, "fit", "Thread", fit, |me, ui| {
            note(ui, "A coarse thread with 45° sides, so it prints without supports. Try the thread test first: two quick rings with this same thread.", MUTED);
            me.number(ui, "Thread gap", "gap", 0.05, " mm", "Raise it if the lid is stiff, lower it if it is sloppy.");
            me.number(ui, "Thread size", "pitch", 0.5, " mm", "From one ridge to the next. Bigger is easier to print and closes in fewer turns.");
            me.number(ui, "Thread length", "turns", 0.5, " turns", "");
        });
    }
    /// How text and logo are made; the same for both.
    fn finish(&mut self, ui: &mut Ui) {
        BinsTab::title(ui, "Finish");
        choose(ui, &mut self.c.mark, &[("raised", "Raised"), ("engraved", "Engraved"), ("inlay", "Two-colour")]);
        note(ui, match self.c.mark.as_str() {
            "raised" => "Stands up out of a sunk outline, level with the lid, so the lid still prints flat. Used for text and logo.",
            "engraved" => "Cut into the lid. Used for text and logo.",
            _ => "A separate part, to print in another filament. Used for text and logo.",
        }, MUTED);
    }

    // ------------------------------------------------------------ stage ---
    pub fn stage(&mut self, ui: &mut Ui, frame: &eframe::Frame, to: Option<&PathBuf>) {
        let rect = ui.max_rect();
        backdrop(ui, rect);
        let r = ui.interact(rect, ui.scope_id().with("canister view"), Sense::click_and_drag());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, true, "3D preview of the canister. Drag to rotate, scroll to zoom, right-drag to pan."));
        look_round(ui, &r.on_hover_cursor(egui::CursorIcon::Grab), rect, &mut self.viewer);
        let inner = rect.shrink(16.0);
        let busy = self.busy > 0 && self.sent_at.elapsed() > Duration::from_millis(150);
        if self.busy > 0 { ui.request_repaint_after(Duration::from_millis(80)); }
        let status = if self.saving { "Saving…".to_string() } else if busy { "Rendering…".into() } else { self.status.clone() };
        status_line(ui, inner, &status, busy || self.saving);
        let mut at = inner.min;
        if let Some([w, h]) = self.size.map(|s| s.map(|x| g6((x * 10.0).round() / 10.0))) {
            let (l, r) = (inner.left(), inner.right() - 220.0);
            at = chip(ui, at, "Outside", &format!("{w} mm across × {h} mm high"), false, r, l);
            at = chip(ui, at, "Holds", &format!("{} ml", self.holds.round()), false, r, l);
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
        let (a, b) = (card_size(ui, "canister view"), card_size(ui, "canister files"));
        let up = if a.x + b.x + 12.0 > inner.width() { b.y + 8.0 } else { 0.0 };
        floating(ui, "canister view", Rect::from_min_size(pos2(inner.left(), inner.bottom() - up - a.y), a), |ui| {
            note(ui, "Lid off", MUTED);
            if switch(ui, &mut self.lifted, "Lid off") { self.refit = true; }
            if ui.add(quiet("Fit view")).clicked() { self.viewer.fit(); }
            let spin = self.viewer.spin;
            let s = if spin { egui::Button::new(RichText::new("Spin").color(ACCENT)).fill(ACCENT_SOFT).stroke(Stroke::NONE) } else { quiet("Spin") };
            if ui.add(s).clicked() { self.viewer.spin = !spin; }
        });
        let width = b.x.min(inner.width());
        let inlay = self.c.mark == "inlay" && (self.logo.is_some() || !self.c.words.trim().is_empty() || self.c.place == "edge" && !self.c.words2.trim().is_empty());
        floating(ui, "canister files", Rect::from_min_size(pos2(inner.right() - width, inner.bottom() - b.y), vec2(width, b.y)), |ui| {
            note(ui, "Download STL", MUTED);
            let free = !self.saving;
            for (p, name) in [("body", "Body"), ("lid", "Lid"), ("inlay", "Inlay")] {
                if p == "inlay" && !inlay { continue; }
                if ui.add_enabled(free, egui::Button::new(name)).clicked() { self.save(p, frame, to); }
            }
            if ui.add_enabled(free, egui::Button::new("Thread test")).on_hover_text("Two short rings with this thread, to check the fit before a long print").clicked() { self.save("test", frame, to); }
            if ui.add_enabled(free, primary("All parts (.zip)")).clicked() { self.save("all", frame, to); }
        });
    }
    fn save(&mut self, part: &'static str, frame: &eframe::Frame, to: Option<&PathBuf>) {
        self.saving = true;
        let ((c, l, _), to) = (self.job(), to.cloned());
        let zip = matches!(part, "all" | "test");
        let ask = rfd::FileDialog::new().set_parent(frame).set_title("Save").add_filter(if zip { "Zip file" } else { "STL file" }, &[if zip { "zip" } else { "stl" }]);
        let (out, ping) = (self.send.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let r = guard(|| {
                let j = jar(&c, &l, &mut None)?;
                let (name, data) = match part {
                    "all" => (format!("canister_{}.zip", j.tag()), j.zip(false)?),
                    "test" => ("canister_thread_test.zip".into(), j.zip(true)?),
                    p => (format!("canister_{}_{p}.stl", j.tag()), j.stl(p)?),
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
