//! The window: options on the left, the case on the right.
use crate::bins_tab::{fixed_note, BinsTab};
use crate::canister_tab::CanisterTab;
use crate::grid::Board;
use crate::items::{self, Item, Layout, GROUPS};
use crate::limits::{self, digits, round_to as tidy, Note};
use crate::logo;
use crate::look::{self, *};
use crate::params::{self, Kind, Pocket};
use crate::settings::{self, cap, label, unit, LogoPick, Settings, SECTIONS, SUB};
use crate::tray::{self, Square};
use crate::viewer::Viewer;
use crate::worker::{Done, Job, Worker};
use crate::model::{Info, Logo};
use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, Layout as Flow, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, Role};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

const LICENCES: &str = include_str!("../assets/licences.txt");
const SIZES: [&str; 4] = ["Inner_width", "Inner_depth", "Inner_height", "Lid_height"];

/// What "Fit case to items" did, while the case is still as it left it.
struct Fitted { to: [f64; 4], before: [f64; 4], items: Vec<Item> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tab { Cases, Bins, Canisters }

pub struct App {
    pub s: Settings,
    /// The last settings that worked, and what was put right to get there.
    good: Settings,
    pub warn: Option<Note>,
    /// The logo's outline, which has to fit too.
    art: Option<(LogoPick, Option<Arc<Logo>>)>,
    pub bins: BinsTab,
    pub cans: CanisterTab,
    pub tab: Tab,
    pub viewer: Viewer,
    worker: Worker,
    folder: Option<PathBuf>,
    /// Tests: save here without asking.
    pub save_to: Option<PathBuf>,
    open: HashSet<&'static str>,
    more: HashSet<&'static str>,
    // Rendering
    sent: Option<Settings>,
    sent_at: Instant,
    pub busy: usize,
    pub info: Option<Info>,
    latches: usize,
    pub status: String,
    pub error: Option<String>,
    error_note: &'static str,
    saving: Option<&'static str>,
    // Saving the settings
    kept: Settings,
    kept_at: Instant,
    // Items
    layout: Option<(Settings, Layout)>,
    fitting: bool,
    fitted: Option<Fitted>,
    fit_note: &'static str,
    // Logo
    logo_error: String,
    logo_shape: Vec<[[f32; 2]; 3]>,
    // Tray grid
    tray_sel: Option<Square>,
    tray_path: Vec<Square>,
    tray_from: egui::Pos2,
    licences: bool,
}

/// Swaps setting names in the model's messages for the words on screen.
fn friendly(msg: &str) -> String {
    let (mut out, mut word) = (String::new(), String::new());
    for c in msg.chars().chain(['\0']) {
        if c.is_ascii_alphanumeric() || c == '_' { word.push(c); continue; }
        if params::find(&word).is_some() { out += &format!("“{}”", label(&word)); } else { out += &word; }
        word.clear();
        if c != '\0' { out.push(c); }
    }
    out
}

impl App {
    /// `folder` is where settings are kept; None forgets them.
    pub fn new(cc: &eframe::CreationContext<'_>, folder: Option<PathBuf>) -> Self {
        look::setup(&cc.egui_ctx);
        let s = folder.as_deref().map(Settings::load).unwrap_or_default();
        let ctx = cc.egui_ctx.clone();
        let (bins, on_bins) = BinsTab::new(cc, folder.clone());
        let (cans, on_cans) = CanisterTab::new(cc, folder.clone());
        let tab = if on_bins { Tab::Bins } else if on_cans { Tab::Canisters } else { Tab::Cases };
        App {
            bins, cans, tab, good: Settings::default(), warn: None, art: None,
            viewer: Viewer::new(cc.wgpu_render_state.clone()),
            worker: Worker::new(move || ctx.request_repaint()),
            folder, save_to: None, open: HashSet::new(), more: HashSet::new(),
            sent: None, sent_at: Instant::now(), busy: 0, info: None, latches: 1, status: String::new(), error: None, error_note: "", saving: None,
            kept: s.clone(), kept_at: Instant::now(), layout: None, fitting: false, fitted: None, fit_note: "",
            logo_error: String::new(), logo_shape: Vec::new(), tray_sel: None, tray_path: Vec::new(), tray_from: pos2(0.0, 0.0), licences: false, s,
        }
    }
    /// Where the items go. Worked out again only when something it uses changes.
    pub fn placed(&mut self) -> &Layout {
        let key = Settings { logo: None, open: 0.0, ..self.s.clone() };
        if self.layout.as_ref().is_none_or(|l| l.0 != key) {
            let l = items::layout(&self.s.p(), &self.s.items, self.s.gap, Some(Duration::from_millis(60)));
            self.layout = Some((key, l));
        }
        &self.layout.as_ref().unwrap().1
    }
    fn job(&mut self) -> Job {
        let placed = if self.s.insert_on() { self.placed().pockets.clone() } else { Vec::new() };
        Job { vals: self.s.for_model(&placed), logo: self.s.logo.clone() }
    }
    fn hear(&mut self) {
        while let Ok(d) = self.worker.done.try_recv() {
            match d {
                Done::Preview(n, r) => {
                    self.busy -= n;
                    match r {
                        Ok(p) => {
                            self.status = format!("Rendered in {:.1} s", p.took.as_secs_f64().max(0.05));
                            self.viewer.show(&p);
                            self.latches = p.latches;
                            self.logo_shape = p.logo;
                            self.info = Some(p.info);
                            self.error = None;
                        }
                        Err(e) => {
                            self.error = Some(friendly(&e));
                            self.error_note = if self.info.is_some() { "Still showing the last version that worked." } else { "" };
                            self.status = "Not rendered".into();
                        }
                    }
                }
                Done::Fit(size, items) => {
                    self.fitting = false;
                    let before = SIZES.map(|n| self.s.num(n));
                    match size {
                        // Something changed while it was being worked out: leave the case alone.
                        _ if items != self.s.items => {}
                        Some(z) => {
                            let to = [z.w, z.d, z.h, z.lid];
                            self.resize(to);
                            self.fitted = Some(Fitted { to, before, items });
                        }
                        None => self.fit_note = if self.s.num("Insert_height") > 0.0 { "No case size works. Try setting Insert height to 0." } else { "No case size holds all of these. Try fewer." },
                    }
                }
                Done::Saved(_, r) => {
                    self.saving = None;
                    match r {
                        Ok(Some(p)) => self.status = format!("Saved {}", p.file_name().unwrap_or_default().to_string_lossy()),
                        Ok(None) => {}
                        Err(e) => { self.error = Some(friendly(&e)); self.error_note = "Nothing was saved."; }
                    }
                }
                Done::Logo(r) => match r {
                    Ok(Some(l)) => { self.logo_error.clear(); self.s.logo = Some(l); }
                    Ok(None) => {}
                    Err(e) => self.logo_error = e,
                },
            }
        }
    }
    fn art(&mut self) -> Option<Arc<Logo>> {
        let l = self.s.logo.as_ref()?;
        // One that cannot be traced says so when it is rendered.
        if self.art.as_ref().is_none_or(|a| a.0 != *l) { self.art = Some((l.clone(), logo::load(&l.data, l.threshold, l.invert).ok().map(Arc::new))); }
        self.art.as_ref().and_then(|a| a.1.clone())
    }
    /// Sets a number, or the nearest to it that works.
    fn set_number(&mut self, name: &'static str, asked: f64) -> f64 {
        let art = self.art();
        let (v, said) = limits::case_number(&self.s, name, asked, &art);
        self.s.set(name, v);
        if limits::problem(&self.s, &art).is_none() { self.good = self.s.clone(); }
        self.warn = said.map(|t| Note { name: Some(name.into()), text: friendly(&t) });
        v
    }
    fn resize(&mut self, to: [f64; 4]) {
        for (n, x) in SIZES.iter().zip(to) { self.s.set(n, x); }
    }
    /// Renders and saves what has changed.
    fn keep_up(&mut self, ctx: &egui::Context) {
        if (Settings { open: self.good.open, ..self.s.clone() }) != self.good {
            let art = self.art();
            self.warn = limits::settle_case(&self.good, &mut self.s, &art).map(|n| Note { text: friendly(&n.text), ..n });
            self.good = self.s.clone();
        }
        // The lid's angle changes the view, not the parts.
        let now = Settings { open: 0.0, ..self.s.clone() };
        if self.sent.as_ref() != Some(&now) {
            let job = self.job();
            self.worker.render(job);
            self.sent = Some(now);
            self.busy += 1;
            self.sent_at = Instant::now();
        }
        if self.kept != self.s {
            if self.kept_at.elapsed() > Duration::from_millis(400) { self.keep(); } else { ctx.request_repaint_after(Duration::from_millis(420)); }
        }
    }
    fn keep(&mut self) {
        if let Some(f) = &self.folder {
            // Not being able to save settings is no reason to stop.
            if let Err(e) = self.s.save(f) { eprintln!("settings not saved: {e}"); }
        }
        self.kept = self.s.clone();
        self.kept_at = Instant::now();
    }

    // -------------------------------------------------------- the panel ---
    fn panel(&mut self, ui: &mut Ui, frame: &eframe::Frame) {
        egui::Panel::bottom("foot").frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 8))).show(ui, |ui| {
            ui.horizontal(|ui| {
                note(ui, concat!("Case Studio ", env!("CARGO_PKG_VERSION")), MUTED);
                ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                    if ui.add(quiet("Reset all")).on_hover_text("Puts every option on this tab back to its starting value").clicked() {
                        match self.tab { Tab::Bins => return self.bins.reset(), Tab::Canisters => return self.cans.reset(), Tab::Cases => {} }
                        self.s = Settings { open: self.s.open, ..Settings::default() };
                        (self.tray_sel, self.fitted, self.fit_note, self.warn) = (None, None, "", None);
                        self.logo_error.clear();
                    }
                    if ui.add(quiet("Licences")).clicked() { self.licences = true; }
                });
            });
        });
        egui::CentralPanel::no_frame().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin { left: 18, right: 18, top: 18, bottom: 12 }).show(ui, |ui| {
                    ui.label(RichText::new("Case Studio").font(bold(19.0)));
                    ui.label(RichText::new(match self.tab { Tab::Bins => "Stackable bins in any mix of sizes", Tab::Canisters => "Round canisters with screw-on lids", Tab::Cases => "Hinged or press-fit hard case, printed in parts" }).size(13.0).color(MUTED));
                    ui.add_space(10.0);
                    if let Some(i) = tabs(ui, &["Cases", "Bins", "Canisters"], self.tab as usize) { self.tab = [Tab::Cases, Tab::Bins, Tab::Canisters][i]; }
                    ui.add_space(12.0);
                    match self.tab { Tab::Bins => return self.bins.panel(ui), Tab::Canisters => return self.cans.panel(ui, frame), Tab::Cases => {} }
                    let units = if self.s.insert_on() { self.placed().units } else { 0 };
                    for sec in SECTIONS {
                        egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(10).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let open = self.open.contains(sec.id);
                            if section_bar(ui, sec.title, &self.s.summary(sec.id, units), open) && !self.open.remove(sec.id) { self.open.insert(sec.id); }
                            if open {
                                let r = ui.max_rect();
                                ui.painter().hline(r.x_range(), ui.cursor().top(), Stroke::new(1.0, LINE));
                                egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 14, top: 6, bottom: 12 }).show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    self.section(ui, sec, frame);
                                });
                            }
                        });
                        ui.add_space(6.0);
                    }
                });
            });
        });
    }
    fn section(&mut self, ui: &mut Ui, sec: &settings::Section, frame: &eframe::Frame) {
        if sec.id == "size" { self.presets(ui); }
        for n in sec.main { self.option(ui, n, frame); }
        if sec.more.iter().any(|n| self.s.shown(n)) {
            let open = self.more.contains(sec.id);
            ui.add_space(4.0);
            let r = ui.max_rect();
            ui.painter().hline(r.x_range(), ui.cursor().top(), Stroke::new(1.0, LINE));
            let text = if open { "Fewer options" } else { "More options" };
            let b = ui.add(egui::Button::new(RichText::new(text).font(bold(12.5)).color(ACCENT)).frame(false));
            chevron(ui, b.rect.right_center() + vec2(10.0, 0.0), open, ACCENT);
            if b.clicked() && !self.more.remove(sec.id) { self.more.insert(sec.id); }
            if open { for n in sec.more { self.option(ui, n, frame); } }
        }
    }
    fn presets(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        egui::Frame::new().fill(ACCENT_SOFT).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 7)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Start from").font(bold(13.0)));
                egui::ComboBox::from_id_salt("preset").selected_text("Choose a size…").width(ui.available_width()).show_ui(ui, |ui| {
                    for (name, size) in settings::presets() {
                        if ui.selectable_label(false, name).clicked() {
                            for (n, x) in SIZES.iter().zip(size) { self.s.set(n, x); }
                        }
                    }
                });
            });
        });
    }
    /// One option, if it is of any use as things stand.
    fn option(&mut self, ui: &mut Ui, name: &'static str, frame: &eframe::Frame) {
        if !self.s.shown(name) { return; }
        ui.add_space(6.0);
        let top = ui.cursor().top();
        ui.push_id(name, |ui| match name {
            "Items" => self.items(ui),
            "Pockets" => self.pockets(ui),
            "Tray_merges" => self.tray(ui),
            "Logo" => self.logo(ui, frame),
            "Dividers_on" => {
                let mut on = self.s.dividers_on;
                if self.toggle(ui, name, &mut on) {
                    self.s.dividers_on = on;
                    // Start with something to see.
                    if on && self.s.num("Dividers_x") + self.s.num("Dividers_y") == 0.0 { self.s.set("Dividers_x", 2.0); }
                }
            }
            _ => self.plain(ui, name),
        });
        if SUB.contains(&name) {
            let r = Rect::from_x_y_ranges(ui.max_rect().left() - 8.0..=ui.max_rect().left() - 6.0, top..=ui.cursor().top());
            ui.painter().rect_filled(r, 0.0, LINE);
        }
    }
    fn hint(&self, ui: &mut Ui, name: &str) {
        if let Some(w) = self.warn.as_ref().filter(|w| w.name.as_deref() == Some(name)) { note(ui, w.text.as_str(), DANGER); }
        let h = self.s.hint(name);
        if !h.is_empty() { note(ui, h, MUTED); }
    }
    fn head(&self, ui: &mut Ui, text: &str) -> egui::Response {
        ui.label(RichText::new(text).font(bold(13.5)))
    }
    fn toggle(&mut self, ui: &mut Ui, name: &str, on: &mut bool) -> bool {
        let text = label(name);
        let mut flipped = false;
        ui.horizontal(|ui| {
            self.head(ui, &text);
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| flipped = switch(ui, on, &text));
        });
        self.hint(ui, name);
        flipped
    }
    fn plain(&mut self, ui: &mut Ui, name: &'static str) {
        let Some(p) = params::find(name) else { return };
        let text = label(name);
        match &p.kind {
            Kind::Bool => {
                let mut on = self.s.flag(name);
                if self.toggle(ui, name, &mut on) {
                    self.s.set(name, on);
                    // Open the lid to show the tray.
                    if name == "Include_tray" && on && self.s.open < 45.0 { self.s.open = 105.0; }
                }
                return;
            }
            Kind::Num { min, max, step } => {
                let l = self.head(ui, &text);
                let (d, mut v) = (digits(*step), self.s.num(name));
                ui.horizontal(|ui| {
                    if let (Some(a), Some(b)) = (min, max) {
                        ui.spacing_mut().slider_width = ui.available_width() - 96.0;
                        ui.add(egui::Slider::new(&mut v, *a..=*b).step_by(*step).show_value(false)).labelled_by(l.id);
                        if tidy(v, d) != self.s.num(name) { v = self.set_number(name, v); }
                    }
                    let was = v;
                    let u = unit(name);
                    let mut n = egui::DragValue::new(&mut v).speed(step * 0.25).fixed_decimals(d).update_while_editing(false).min_size(vec2(84.0, 28.0));
                    if !u.is_empty() { n = n.suffix(if u == "°" { "°".into() } else { format!(" {u}") }); }
                    ui.add_sized([84.0, 28.0], n).labelled_by(l.id);
                    if v != was { self.set_number(name, v); }
                });
            }
            Kind::NumChoice(c) => {
                let l = self.head(ui, &text);
                let v = self.s.num(name);
                let shown = c.iter().find(|o| o.0 == v).map_or(String::new(), |o| cap(&o.1));
                egui::ComboBox::from_id_salt("c").selected_text(shown).width(ui.available_width()).show_ui(ui, |ui| {
                    for (x, t) in c { if ui.selectable_label(*x == v, cap(t)).clicked() { self.set_number(name, *x); } }
                }).response.labelled_by(l.id);
            }
            Kind::Choice(c) => {
                let l = self.head(ui, &text);
                let v = self.s.str(name).to_string();
                egui::ComboBox::from_id_salt("c").selected_text(cap(&v)).width(ui.available_width()).height(420.0).show_ui(ui, |ui| {
                    for x in c { if ui.selectable_label(*x == v, cap(x)).clicked() { self.s.set(name, x.as_str()); } }
                }).response.labelled_by(l.id);
            }
            Kind::Text => {
                let l = self.head(ui, &text);
                let mut t = self.s.str(name).to_string();
                let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text("No text").char_limit(40).margin(vec2(10.0, 6.0)).desired_width(f32::INFINITY));
                if r.labelled_by(l.id).changed() { self.s.set(name, t); }
            }
        }
        self.hint(ui, name);
    }

    // ------------------------------------------------------------- logo ---
    fn logo(&mut self, ui: &mut Ui, frame: &eframe::Frame) {
        self.head(ui, "Image");
        if logo_picker(ui, &mut self.s.logo, &mut self.logo_error, &self.logo_shape) {
            let ask = ask_image(frame);
            self.worker.pick(move || ask.pick_file());
        }
    }
    /// Uses a file as the logo, as if it had been chosen.
    pub fn use_logo(&mut self, path: PathBuf) {
        self.worker.pick(move || Some(path));
    }

    // ------------------------------------------------------------ items ---
    fn items(&mut self, ui: &mut Ui) {
        self.head(ui, "Common items");
        note(ui, "Pick what you want to store. The pockets are sized and arranged for you.", MUTED);
        let p = self.s.p();
        let mut add = None;
        egui::ComboBox::from_id_salt("add").selected_text("Add an item…").width(ui.available_width()).height(420.0).show_ui(ui, |ui| {
            for (group, list) in GROUPS {
                ui.add_space(4.0);
                ui.label(RichText::new(*group).font(bold(12.0)).color(MUTED));
                for t in *list { if ui.selectable_label(false, t.name).clicked() { add = Some(t); } }
            }
        });
        if let Some(t) = add {
            // The two starting pockets are only an example; clear them out of the way.
            if self.s.items.is_empty() && self.s.vals["Pockets"] == Settings::default().vals["Pockets"] { self.s.set_pockets(&[]); }
            let fits = |up| items::shape(t, up, self.s.gap, &p).ok;
            let up = fits(true) || !fits(false);
            match self.s.items.iter_mut().find(|i| i.id == t.id && i.up == up) {
                Some(i) => i.n = (i.n + 1).min(99),
                None => self.s.items.push(Item { id: t.id.into(), n: 1, up }),
            }
        }
        if self.s.items.is_empty() { return; }
        let counts = self.placed().counts.clone();
        let (mut drop, gap) = (None, self.s.gap);
        let mut taller = None;
        for (k, it) in self.s.items.iter_mut().enumerate() {
            let t = it.thing();
            ui.push_id(k, |ui| ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                    if ui.add(quiet("×").min_size(vec2(20.0, 24.0))).on_hover_text(format!("Remove {}", t.name)).clicked() { drop = Some(k); }
                    egui::ComboBox::from_id_salt("way").selected_text(t.ways()[!it.up as usize]).width(98.0).show_ui(ui, |ui| {
                        for (j, up) in [true, false].into_iter().enumerate() {
                            let mut text = t.ways()[j].to_string();
                            let mut need = None;
                            if up != it.up && !items::shape(t, up, gap, &p).ok {
                                need = items::height_needed(t, up, gap, &p);
                                text += &need.map_or(" (too tall)".into(), |h| format!(" (raises inside height to {h} mm)"));
                                if need.is_none() { ui.add_enabled(false, egui::Button::new(text)); continue; }
                            }
                            if ui.selectable_label(up == it.up, text).clicked() { it.up = up; taller = need.or(taller); }
                        }
                    });
                    let n = ui.add_sized([44.0, 26.0], egui::DragValue::new(&mut it.n).range(1..=99).speed(0.1).update_while_editing(false));
                    n.widget_info(|| WidgetInfo::labeled(Role::SpinButton, true, format!("{}: how many", t.name)));
                    ui.with_layout(Flow::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(t.name).truncate()));
                });
            }));
            let fits = counts.get(k).copied().unwrap_or(it.n);
            if !items::shape(t, it.up, gap, &p).ok {
                note(ui, match items::height_needed(t, it.up, gap, &p) {
                    Some(h) if h > p.Inner_height => format!("Too tall for this case. It needs an inside height of {h} mm."),
                    _ => "This case is too shallow for it.".into(),
                }, DANGER);
            } else if fits < it.n {
                note(ui, if fits > 0 { format!("Only {fits} of {} fit. The rest are left out.", it.n) } else { "No room left for these.".into() }, DANGER);
            }
        }
        if let Some(h) = taller { self.s.set("Inner_height", h); }
        if let Some(k) = drop { self.s.items.remove(k); self.fit_note = ""; }
        if self.fitted.as_ref().is_some_and(|f| SIZES.map(|n| self.s.num(n)) != f.to || f.items != self.s.items) { self.fitted = None; }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let b = ui.add_enabled(!self.fitting, egui::Button::new(if self.fitting { "Fitting…" } else { "Fit case to items" }));
            if b.on_hover_text("Makes the case as small as it can be with all of these inside").clicked() {
                (self.fitting, self.fitted, self.fit_note) = (true, None, "");
                self.worker.fit(self.s.p(), self.s.items.clone(), self.s.gap);
            }
            if let Some(f) = &self.fitted {
                let same = f.to == f.before;
                let lid = if f.to[3] != f.before[3] { format!(", lid {} mm.", f.to[3]) } else { ".".into() };
                let before = f.before;
                let mut undo = false;
                ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                    if !same { undo = ui.button("Undo").clicked(); }
                    ui.with_layout(Flow::left_to_right(Align::Center), |ui| note(ui, if same { "Already the smallest fit.".into() }
                        else { format!("Now {} × {} × {} mm inside{lid}", f.to[0], f.to[1], f.to[2]) }, MUTED));
                });
                if undo { self.resize(before); self.fitted = None; }
            } else if !self.fit_note.is_empty() { note(ui, self.fit_note, DANGER); }
        });
        ui.horizontal(|ui| {
            let l = ui.label("Looseness").on_hover_text("Gap on each side of an item. Raise it if they are tight.");
            ui.add_sized([64.0, 26.0], egui::DragValue::new(&mut self.s.gap).range(0.1..=1.5).speed(0.02).fixed_decimals(1).suffix(" mm").update_while_editing(false)).labelled_by(l.id);
            self.s.gap = tidy(self.s.gap, 1);
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                if ui.button("Edit sizes").on_hover_text("Turns these into ordinary pockets in the table below, to move or resize by hand").clicked() {
                    let all: Vec<Pocket> = self.s.pockets().into_iter().chain(self.placed().pockets.clone()).collect();
                    self.s.set_pockets(&all);
                    self.s.items.clear();
                }
            });
        });
    }
    fn pockets(&mut self, ui: &mut Ui) {
        self.head(ui, "Pockets");
        note(ui, "Your own pockets, cut into the top of the insert. X and Y are measured from the centre of the case.", MUTED);
        let mut all = self.s.pockets();
        let (was, names) = (all.clone(), ["X", "Y", "Width", "Depth", "Cut", "Radius"]);
        let (shape_w, x_w, gap) = (64.0, 18.0, 3.0);
        let w = ((ui.available_width() - shape_w - x_w - 7.0 * gap - 4.0) / 6.0).floor();
        ui.style_mut().override_font_id = Some(look::font(12.0));
        ui.spacing_mut().item_spacing.x = gap;
        ui.spacing_mut().interact_size.x = 20.0; // or the number boxes will not go this narrow
        ui.spacing_mut().button_padding.x = 4.0;
        if all.is_empty() {
            note(ui, "No pockets: the insert is a plain block.", MUTED);
        } else {
            ui.horizontal(|ui| {
                let mut cell = |w: f32, t: &str| { let (r, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover()); centred(ui, r.center(), t, 11.0, MUTED); };
                cell(shape_w, "Shape");
                for n in names { cell(w, n); }
            });
        }
        let mut drop = None;
        for (i, k) in all.iter_mut().enumerate() {
            ui.push_id(i, |ui| ui.horizontal(|ui| {
                ui.allocate_ui(vec2(shape_w, 26.0), |ui| {
                    egui::ComboBox::from_id_salt("shape").selected_text(if k.circle { "Circle" } else { "Rect" }).width(shape_w).show_ui(ui, |ui| {
                        ui.selectable_value(&mut k.circle, false, "Rect");
                        ui.selectable_value(&mut k.circle, true, "Circle");
                    });
                });
                for (c, n) in names.iter().enumerate() {
                    let off = k.circle && (c == 3 || c == 5);
                    let lo = if c < 2 { -300.0 } else if off || c == 5 { 0.0 } else { 0.5 };
                    let r = ui.add_enabled_ui(!off, |ui| ui.add_sized([w, 26.0], egui::DragValue::new(&mut k.v[c]).range(lo..=300.0).speed(0.25).max_decimals(2).update_while_editing(false))).inner;
                    let n = if k.circle && c == 2 { "Diameter" } else { n };
                    r.widget_info(|| WidgetInfo::labeled(Role::SpinButton, !off, format!("Pocket {} {n}", i + 1)));
                    r.on_hover_text(n);
                    k.v[c] = tidy(k.v[c], 2);
                }
                if ui.add_sized([x_w, 26.0], quiet("×")).on_hover_text(format!("Remove pocket {}", i + 1)).clicked() { drop = Some(i); }
            }));
        }
        if all.iter().any(|k| k.circle) { note(ui, "For circles, Width is the diameter.", MUTED); }
        if let Some(i) = drop { all.remove(i); }
        ui.spacing_mut().button_padding.x = 10.0;
        if ui.button("+ Add pocket").clicked() { all.push(Pocket { circle: false, v: [0.0, 0.0, 30.0, 20.0, 10.0, 2.0] }); }
        if all != was { self.s.set_pockets(&all); }
    }

    // -------------------------------------------------------- tray grid ---
    fn tray(&mut self, ui: &mut Ui) {
        self.head(ui, "Pocket layout");
        let p = self.s.p();
        let (nc, nr) = (p.Tray_columns as i64, p.Tray_rows as i64);
        let gap = 2.0 * p.Insert_clearance;
        let cell = [(p.Inner_width, nc), (p.Inner_depth, nr)].map(|(s, n)| (s - gap - (n + 1) as f64 * p.Tray_wall) / n as f64);
        let size = |n: i64, k: usize| (n as f64 * (cell[k] + p.Tray_wall) - p.Tray_wall).max(0.0);
        if self.tray_sel.is_some_and(|s| s.0 >= nc || s.1 >= nr) { self.tray_sel = None; }
        let all = self.s.tray();
        let span = |p: &tray::Shape| {
            let r = |f: fn(&Square) -> i64| p.iter().map(f).max().unwrap() - p.iter().map(f).min().unwrap() + 1;
            (r(|q| q.0), r(|q| q.1))
        };
        let words = |p: &tray::Shape| {
            let (w, d) = span(p);
            format!("{} × {} mm{}", tidy(size(w, 0), 1), tidy(size(d, 1), 1), if w * d == p.len() as i64 { "" } else { " overall" })
        };
        let picked = self.tray_sel.and_then(|s| all.iter().find(|p| p.contains(&s)));
        note(ui, match picked {
            None => "Drag over squares to join them in any shape, like an L or a T. Or click one, then each square next to it.".into(),
            Some(p) => format!("{}. Click a square next to it to add it, or click it again to finish.", words(p)),
        }, MUTED);
        let picked_joined = picked.is_some_and(|p| p.len() > 1);

        let w = ui.available_width();
        let h = w / (p.Inner_width / p.Inner_depth).clamp(0.8, 2.4) as f32;
        let edge = |ui: &mut Ui, t: &str| { let (r, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover()); centred(ui, r.center(), t, 11.0, MUTED); };
        edge(ui, "Back");
        let (rect, r) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
        let board = Board { rect, cols: nc, rows: nr };
        let (square, at) = (|q: Square| board.square(q), |x: egui::Pos2, inset: f32| board.at(x, inset));
        let (press, held, released, now) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_down(), i.pointer.primary_released(), i.pointer.interact_pos()));
        let mut result: Option<(Vec<tray::Shape>, Option<Square>)> = None;
        let mut clicked = None;
        if let (true, true, Some(x)) = (press, r.is_pointer_button_down_on(), now) {
            self.tray_path = at(x, 0.0).into_iter().collect();
            self.tray_from = x;
        }
        if !self.tray_path.is_empty() {
            if let Some(x) = now {
                let d = x - self.tray_from;
                let n = (d.length() / 3.0).ceil() as i32;
                for i in 1..=n {
                    if let Some(q) = at(self.tray_from + d * (i as f32 / n as f32), 0.15) { tray::visit(&all, &mut self.tray_path, q); }
                }
                self.tray_from = x;
            }
            if released {
                let path = std::mem::take(&mut self.tray_path);
                let first = all.iter().find(|p| p.contains(&path[0])).unwrap();
                if path.iter().all(|q| first.contains(q)) { clicked = Some(path[0]); } else { result = Some((tray::join(&all, &path), None)); }
            } else if !held { self.tray_path.clear(); }
        }
        // Tab moves between pockets; Enter or Space picks one.
        let mut ring = None;
        for (i, k) in all.iter().enumerate() {
            let b = ui.interact(square(k[0]), r.id.with(i), Sense::focusable_noninteractive());
            let on = self.tray_sel.is_some_and(|s| k.contains(&s));
            b.widget_info(|| WidgetInfo::selected(Role::Button, true, on, format!("Pocket at column {}, row {} from the back, {}", k[0].0 + 1, nr - k[0].1, words(k))));
            if b.has_focus() {
                ring = Some(k[0]);
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) || i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) { clicked = Some(k[0]); }
            }
        }
        if let Some(q) = clicked {
            let p = all.iter().find(|p| p.contains(&q)).unwrap();
            match self.tray_sel.and_then(|s| all.iter().find(|p| p.contains(&s))) {
                Some(was) if was.contains(&q) => self.tray_sel = None,
                Some(was) if was.iter().any(|a| p.iter().any(|b| tray::touching(*a, *b))) => result = Some((tray::join(&all, &[self.tray_sel.unwrap(), q]), self.tray_sel)),
                _ => self.tray_sel = Some(q),
            }
        }

        // Drawing
        let pt = ui.painter();
        pt.rect_filled(rect, 8.0, TRAY);
        let hot = r.hover_pos().filter(|_| self.tray_path.is_empty()).and_then(|x| at(x, 0.0));
        let crossed = |k: &tray::Shape| self.tray_path.iter().any(|q| k.contains(q));
        let dragging = all.iter().filter(|k| crossed(k)).count() > 1;
        for k in &all {
            let on = self.tray_sel.is_some_and(|s| k.contains(&s)) || (dragging && crossed(k));
            let fill = if on { ACCENT } else if hot.is_some_and(|h| k.contains(&h)) { TRAY_HOT } else { TRAY_CELL };
            board.paint(pt, k, fill);
            let (w, d) = span(k);
            if w * d == k.len() as i64 {
                let b = k.iter().map(|q| square(*q)).reduce(|a, b| a.union(b)).unwrap();
                if b.width() >= 52.0 && b.height() >= 14.0 {
                    centred(ui, b.center(), &format!("{:.0} × {:.0}", size(w, 0), size(d, 1)), 11.0, if on { Color32::WHITE } else { TRAY_INK });
                }
            }
        }
        if let Some(q) = ring { pt.rect_stroke(square(q), 4.0, Stroke::new(2.0, ACCENT), StrokeKind::Outside); }
        edge(ui, "Front");
        let joined = all.iter().any(|p| p.len() > 1);
        ui.horizontal(|ui| {
            if ui.add_enabled(picked_joined, egui::Button::new("Split pocket")).clicked() {
                result = Some((all.iter().filter(|p| !p.contains(&self.tray_sel.unwrap())).cloned().collect(), None));
            }
            if ui.add_enabled(joined, egui::Button::new("Split all")).clicked() { result = Some((vec![], None)); }
        });
        if let Some((pockets, sel)) = result {
            self.s.set_tray(&pockets);
            self.tray_sel = sel;
        }
    }

    // -------------------------------------------------------- the stage ---
    fn stage(&mut self, ui: &mut Ui, frame: &eframe::Frame) {
        let rect = ui.max_rect();
        backdrop(ui, rect);
        let r = ui.interact(rect, ui.scope_id().with("view"), Sense::click_and_drag());
        r.widget_info(|| WidgetInfo::labeled(Role::Image, true, "3D preview of the case. Drag to rotate, scroll to zoom, right-drag to pan."));
        let r = r.on_hover_cursor(egui::CursorIcon::Grab);
        self.viewer.open = self.s.open as f32;
        self.viewer.press = self.s.press();
        self.viewer.lift = self.s.num("Lid_height") as f32 + 15.0;
        look_round(ui, &r, rect, &mut self.viewer);

        // Status, top right
        let inner = rect.shrink(16.0);
        let busy = self.busy > 0 && self.sent_at.elapsed() > Duration::from_millis(150);
        if self.busy > 0 { ui.request_repaint_after(Duration::from_millis(80)); }
        let status = if self.saving.is_some() { "Saving…".to_string() } else if busy { "Rendering…".into() } else { self.status.clone() };
        status_line(ui, inner, &status, busy || self.saving.is_some());
        // Facts about the design, top left
        let (left, right) = (inner.left(), inner.right() - 220.0);
        let mut at = inner.min;
        if let Some(i) = &self.info {
            let x = |s: &str| s.replace(" x ", " × ").replace("M3x", "M3×");
            let (kind, rest) = i.texture.split_once(": ").unwrap_or(("", ""));
            for (n, t, warn) in [("Outside", x(&i.outer).replace(" mm body;", " mm;").replace(" mm body", " mm"), false), ("Base", i.base.replace("; LID", " · lid"), false), ("Hardware", x(&i.hardware), false),
                ("Tray", i.tray.clone(), false), (cap(kind).as_str(), rest.replace("cells;", "cells ·"), false), ("Shrunk to fit", i.fit.clone(), true)] {
                if !t.is_empty() { at = chip(ui, at, n, &t, warn, right, left); }
            }
        }
        at = fixed_note(ui, at, inner, self.warn.as_ref());
        if let Some(e) = &self.error {
            let top = at.y + if at.x > left { 39.0 } else { 0.0 };
            let area = Rect::from_min_size(pos2(left, top), vec2(inner.width().min(560.0), 200.0));
            ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                egui::Frame::new().fill(DANGER_BG).stroke(Stroke::new(1.0, DANGER_LINE)).corner_radius(10).inner_margin(12).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(e).size(13.0).color(DANGER)).wrap());
                    if !self.error_note.is_empty() { note(ui, self.error_note, DANGER); }
                });
            });
        }

        // The two cards along the bottom, stacked when they do not fit side by side.
        let known = |ui: &Ui, n: &str| ui.data(|d| d.get_temp::<egui::Vec2>(egui::Id::unique(("card", n)))).unwrap_or(vec2(400.0, 46.0));
        let (a, b) = (known(ui, "lid"), known(ui, "files"));
        let stacked = a.x + b.x + 12.0 > inner.width();
        let up = if stacked { b.y + 8.0 } else { 0.0 };
        self.card(ui, "lid", Rect::from_min_size(pos2(inner.left(), inner.bottom() - up - a.y), a), |me, ui| {
            let l = note(ui, "Lid", MUTED);
            ui.spacing_mut().slider_width = 150.0;
            ui.add(egui::Slider::new(&mut me.s.open, 0.0..=180.0).step_by(1.0).show_value(false)).labelled_by(l.id);
            let t = if me.s.press() { format!("{:.0} mm", me.s.open / 180.0 * (me.s.num("Lid_height") + 15.0)) } else { format!("{:.0}°", me.s.open) };
            ui.add_sized([40.0, 20.0], egui::Label::new(RichText::new(t).size(12.5)));
            if ui.add(quiet("Fit view")).clicked() { me.viewer.fit(); }
            let spin = me.viewer.spin;
            let b = if spin { egui::Button::new(RichText::new("Spin").color(ACCENT)).fill(ACCENT_SOFT).stroke(Stroke::NONE) } else { quiet("Spin") };
            if ui.add(b).clicked() { me.viewer.spin = !spin; }
        });
        let width = b.x.min(inner.width());
        self.card(ui, "files", Rect::from_min_size(pos2(inner.right() - width, inner.bottom() - b.y), vec2(width, b.y)), |me, ui| {
            note(ui, "Download STL", MUTED);
            let s = &me.s;
            let top_inlay = (s.has_text() && s.str("Text_face") == "lid top" && s.str("Text_style") == "inlay") || (s.logo.is_some() && s.str("Logo_style") == "inlay");
            let side_inlay = s.has_text() && s.str("Text_face") != "lid top" && s.str("Text_style") == "inlay";
            let pins = !s.press() && s.flag("Printed_pins");
            let latch = if me.latches > 1 { format!("Latch ×{}", me.latches) } else { "Latch".into() };
            for (part, name, on, tip) in [("base", "Base", true, ""), ("lid", "Lid", true, ""), ("latch", latch.as_str(), s.latch(), ""),
                ("insert", "Insert", s.insert_on(), ""), ("tray", "Tray", s.tray_on(), ""), ("pins", "Pins", pins, "Every hinge and latch pin, cut to length"),
                ("baseinlay", "Base inlay", side_inlay, "Side lettering: load with the base as one object, in its own filament"),
                ("text", "Inlay", top_inlay, "Lettering and logo: load with the lid as one object, in their own filament")] {
                if on {
                    let b = ui.add_enabled(me.saving.is_none(), egui::Button::new(name));
                    if (if tip.is_empty() { b } else { b.on_hover_text(tip) }).clicked() { me.save(part, frame); return; }
                }
            }
            if ui.add_enabled(me.saving.is_none(), primary("All parts (.zip)")).clicked() { me.save("all", frame); }
        });
    }
    /// A floating card, sized by what was in it last time.
    fn card(&mut self, ui: &mut Ui, name: &str, rect: Rect, add: impl FnOnce(&mut Self, &mut Ui)) {
        floating(ui, name, rect, |ui| add(self, ui));
    }
    fn save(&mut self, part: &'static str, frame: &eframe::Frame) {
        self.saving = Some(part);
        let job = self.job();
        let to = self.save_to.clone();
        let ask = rfd::FileDialog::new().set_parent(frame).set_title("Save").add_filter(if part == "all" { "Zip file" } else { "STL file" }, &[if part == "all" { "zip" } else { "stl" }]);
        self.worker.save(job, part, move |name| match to {
            Some(d) => Some(d.join(name)),
            None => ask.set_file_name(name).save_file(),
        });
    }
    fn licence_window(&mut self, ctx: &egui::Context) {
        let mut open = self.licences;
        egui::Window::new("Licences").open(&mut open).collapsible(false).default_size([640.0, 520.0]).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            let lines: Vec<&str> = LICENCES.lines().collect();
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 16.0, lines.len(), |ui, rows| {
                for l in &lines[rows] { ui.add(egui::Label::new(RichText::new(if l.is_empty() { " " } else { *l }).size(12.0)).truncate()); }
            });
        });
        self.licences = open;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.hear();
        self.bins.hear();
        self.cans.hear();
        let ctx = ui.ctx().clone();
        // A picture dropped on the window becomes the logo.
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()).filter(|p| p.is_file())) {
            match self.tab {
                Tab::Cases => { self.open.insert("logo"); self.use_logo(p); }
                Tab::Canisters => self.cans.use_logo(p),
                Tab::Bins => {}
            }
        }
        let w = (ui.max_rect().width() * 0.28).clamp(350.0, 400.0);
        egui::Panel::left("options").exact_size(w).resizable(false).frame(egui::Frame::new().fill(PANEL)).show(ui, |ui| self.panel(ui, frame));
        egui::CentralPanel::no_frame().show(ui, |ui| match self.tab {
            Tab::Bins => self.bins.stage(ui, frame, self.save_to.as_ref()),
            Tab::Canisters => self.cans.stage(ui, frame, self.save_to.as_ref()),
            Tab::Cases => self.stage(ui, frame),
        });
        self.licence_window(&ctx);
        // Only the tab on show is worked on.
        if self.tab == Tab::Cases { self.keep_up(&ctx); }
        self.bins.keep_up(&ctx, self.tab == Tab::Bins);
        self.cans.keep_up(&ctx, self.tab == Tab::Canisters);
    }
    fn on_exit(&mut self) {
        self.keep();
        self.bins.keep(self.tab == Tab::Bins);
        self.cans.keep(self.tab == Tab::Canisters);
    }
}
pub fn ask_image(frame: &eframe::Frame) -> rfd::FileDialog {
    rfd::FileDialog::new().set_parent(frame).set_title("Choose an image").add_filter("Images", &["svg", "png", "jpg", "jpeg", "webp", "gif", "bmp"])
}
/// The logo's file, its outline and how it is traced. True when a file is to be chosen.
pub fn logo_picker(ui: &mut Ui, logo: &mut Option<LogoPick>, error: &mut String, shape: &[[[f32; 2]; 3]]) -> bool {
    let on = logo.clone();
    let mut choose = false;
    ui.horizontal(|ui| {
        if on.is_some() {
            let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
            ui.painter().rect(rect, 7.0, Color32::WHITE, Stroke::new(1.0, LINE), StrokeKind::Inside);
            // The outline as it will be printed, shrunk to fit.
            let pts = || shape.iter().flatten();
            let half = pts().flat_map(|p| p.iter().copied()).fold(0.01f32, |a, x| a.max(x.abs()));
            let mut m = egui::Mesh::default();
            for p in pts() { m.colored_vertex(rect.center() + vec2(p[0], -p[1]) * (17.0 / half), INK); }
            m.indices = (0..m.vertices.len() as u32).collect();
            ui.painter().add(m);
        }
        ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
            if on.is_some() && ui.add(quiet("Remove")).clicked() { *logo = None; error.clear(); }
            choose = ui.button(if on.is_some() { "Replace…" } else { "Choose image…" }).clicked();
            let name = on.as_ref().map_or("No image", |l| &l.name);
            ui.with_layout(Flow::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(name).truncate()));
        });
    });
    note(ui, match &on {
        None => "SVG works best. PNG and JPG are traced to an outline: dark parts, or the opaque parts of a transparent PNG, become the logo.",
        Some(l) if l.traced => "Traced from a picture. Adjust the threshold until the preview looks right.",
        Some(_) => "Vector artwork, used as drawn. Text must be turned into paths first.",
    }, MUTED);
    if !error.is_empty() { note(ui, error.clone(), DANGER); }
    if let Some(l) = logo.as_mut().filter(|l| l.traced) {
        ui.horizontal(|ui| {
            let t = note(ui, "Threshold", MUTED);
            ui.spacing_mut().slider_width = ui.available_width();
            ui.add(egui::Slider::new(&mut l.threshold, 0.05..=0.95).step_by(0.05).show_value(false)).labelled_by(t.id);
            l.threshold = tidy(l.threshold, 2);
        });
        ui.checkbox(&mut l.invert, RichText::new("Invert (use the light parts instead)").size(12.5).color(MUTED));
    }
    choose
}
/// Draws the model, and turns it with the mouse.
pub fn look_round(ui: &mut Ui, r: &egui::Response, rect: Rect, viewer: &mut Viewer) {
    if r.dragged() {
        ui.set_cursor_icon(egui::CursorIcon::Grabbing);
        viewer.spin = false;
        let pan = !r.dragged_by(egui::PointerButton::Primary) || ui.input(|i| i.modifiers.shift);
        if pan { viewer.pan(r.drag_delta(), rect.height()); } else { viewer.turn(r.drag_delta()); }
    }
    if r.double_clicked() { viewer.fit(); }
    if r.contains_pointer() {
        let (wheel, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
        if wheel != 0.0 || pinch != 1.0 { viewer.zoom((-wheel * 0.0024).exp() / pinch); }
    }
    if viewer.spin {
        viewer.theta -= ui.input(|i| i.stable_dt.min(0.1)) * 0.5;
        ui.request_repaint();
    }
    let ppp = ui.pixels_per_point();
    let px = [(rect.width() * ppp).round() as u32, (rect.height() * ppp).round() as u32];
    if let Some(id) = viewer.draw(px) {
        ui.painter().image(id, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else if !viewer.works() {
        centred(ui, rect.center(), "The 3D preview is off: this PC's graphics could not be started. Downloads still work.", 13.5, MUTED);
    }
}
/// What is going on, top right, over how to use the view.
pub fn status_line(ui: &mut Ui, inner: Rect, status: &str, busy: bool) {
    let mut y = inner.top();
    for (t, gap) in [(status, 24.0), ("Drag to rotate", 17.0), ("Right-drag to pan · scroll to zoom", 17.0)] {
        let g = line(ui, t, look::font(12.0), MUTED, 260.0);
        let at = pos2(inner.right() - g.size().x, y + 5.0);
        if gap > 20.0 {
            ui.interact(Rect::from_min_size(at, g.size().max(vec2(1.0, 1.0))), ui.scope_id().with("status"), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(Role::Label, true, t));
            if busy { egui::Spinner::new().color(ACCENT).paint_at(ui, Rect::from_center_size(at + vec2(-14.0, g.size().y / 2.0), vec2(13.0, 13.0))); }
        }
        ui.painter().galley(at, g, MUTED);
        y += gap;
    }
}
/// How big a floating card was last time.
pub fn card_size(ui: &Ui, name: &str) -> egui::Vec2 { ui.data(|d| d.get_temp::<egui::Vec2>(egui::Id::unique(("card", name)))).unwrap_or(vec2(400.0, 46.0)) }
/// A floating card, sized by what was in it last time.
pub fn floating(ui: &mut Ui, name: &str, rect: Rect, add: impl FnOnce(&mut Ui)) {
    let r = ui.scope_builder(UiBuilder::new().id_salt(name).max_rect(Rect::from_min_size(rect.min, vec2(2000.0, 200.0))).layout(Flow::left_to_right(Align::Min)), |ui| {
        egui::Frame::new().fill(Color32::from_white_alpha(235)).stroke(Stroke::new(1.0, Color32::from_black_alpha(15))).corner_radius(12)
            .shadow(egui::Shadow { offset: [0, 2], blur: 12, spread: 0, color: Color32::from_black_alpha(18) }).inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; add(ui) })).response.rect
    }).inner;
    let key = egui::Id::unique(("card", name));
    if ui.data(|d| d.get_temp::<egui::Vec2>(key)) != Some(r.size()) {
        ui.data_mut(|d| d.insert_temp(key, r.size()));
        ui.request_repaint();
    }
}
/// The window's title-bar icon.
pub fn icon() -> egui::IconData {
    let i = image::load_from_memory(include_bytes!("../assets/icon.png")).expect("built-in icon").into_rgba8();
    egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn messages_use_the_words_on_screen() {
        assert_eq!(friendly("Raise Inner_height or lower Lid_height."), "Raise “Inside height” or lower “Lid height”.");
        assert_eq!((tidy(2.4000000000000004, 1), digits(0.05), digits(1.0)), (2.4, 2, 0));
    }
}
