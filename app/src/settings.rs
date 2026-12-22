//! What the window edits: the model's settings plus a few of its own (items,
//! the logo's file, the dividers switch), how they are worded and grouped, and
//! where they are saved.
use crate::items::{self, Item};
use crate::params::{self, Kind, Pocket, Vals, P};
use crate::tray;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

pub struct Section {
    pub id: &'static str,
    pub title: &'static str,
    /// Always shown.
    pub main: &'static [&'static str],
    /// Behind "More options".
    pub more: &'static [&'static str],
}
/// Every setting, by the part of the design it belongs to. "Dividers_on",
/// "Items" and "Logo" are the window's own.
pub const SECTIONS: &[Section] = &[
    Section { id: "size", title: "Size", main: &["Inner_width", "Inner_depth", "Inner_height", "Lid_height"], more: &[] },
    Section { id: "lid", title: "Lid & closure", main: &["Lid_style", "Include_latch", "Printed_pins", "Snap_bead"],
        more: &["Hinge_count", "Hinge_screw_length", "Knuckle_rounding", "Pin_clearance",
            "Latch_count", "Latch_screw_length", "Latch_drop", "Latch_preload", "Latch_snap", "Latch_rounding"] },
    Section { id: "walls", title: "Walls & edges", main: &["Wall", "Corner_radius", "Edge_chamfer"],
        more: &["Floor_thickness", "Lid_top_thickness", "Lip_height", "Lip_thickness", "Rim_gap"] },
    Section { id: "texture", title: "Texture",
        main: &["Texture", "Tire_tread", "Pattern_size", "Pattern_depth", "Pattern_seed", "Groove_pitch", "Groove_depth"],
        more: &["Pattern_gap", "Pattern_bevel", "Texture_margin", "Texture_ends", "Texture_front", "Texture_back", "Texture_lid_top"] },
    Section { id: "text", title: "Text",
        main: &["Lid_text", "Text_face", "Text_style", "Text_position", "Text_font", "Text_size", "Text_rotation"],
        more: &["Text_depth", "Text_margin"] },
    Section { id: "logo", title: "Lid logo", main: &["Logo", "Logo_style", "Logo_position", "Logo_width", "Logo_rotation"],
        more: &["Logo_depth", "Logo_margin"] },
    Section { id: "inside", title: "Inside",
        main: &["Include_tray", "Tray_columns", "Tray_rows", "Tray_merges", "Dividers_on", "Dividers_x", "Dividers_y",
            "Include_insert", "Items", "Pockets"],
        more: &["Divider_thickness", "Divider_height", "Insert_height", "Insert_clearance", "Insert_finger_notches", "Tray_wall", "Tray_floor"] },
    Section { id: "hardware", title: "Hardware fit",
        main: &["Pivot_bore", "Head_bore", "Head_depth", "Nut_flats", "Nut_depth", "Knuckle_radius", "Joint_gap", "Swing_gap"], more: &[] },
    Section { id: "quality", title: "Quality", main: &["Resolution"], more: &[] },
];
/// Options that belong to the switch above them.
pub const SUB: &[&str] = &["Tray_columns", "Tray_rows", "Tray_merges", "Dividers_x", "Dividers_y", "Items", "Pockets"];

pub fn label(name: &str) -> String {
    match name {
        "Inner_width" => "Inside width", "Inner_depth" => "Inside depth", "Inner_height" => "Inside height",
        "Dividers_on" => "Built-in dividers", "Dividers_x" => "Dividers across the width", "Dividers_y" => "Dividers across the depth",
        "Include_insert" => "Insert with pockets", "Include_tray" => "Lift-out divider tray",
        "Tray_columns" => "Columns", "Tray_rows" => "Rows", "Tray_wall" => "Tray wall thickness", "Tray_floor" => "Tray floor thickness",
        "Insert_clearance" => "Gap to the base wall", "Texture_ends" => "Pattern on ends", "Texture_front" => "Pattern on front",
        "Texture_back" => "Pattern on back", "Texture_lid_top" => "Pattern on lid top", "Lid_text" => "Text",
        "Text_position" | "Logo_position" => "Position", "Text_style" | "Logo_style" => "Style", "Text_font" => "Font",
        "Text_size" => "Letter height", "Text_depth" | "Logo_depth" => "Depth", "Text_margin" | "Logo_margin" => "Distance from edge",
        "Text_face" => "Face", "Text_rotation" | "Logo_rotation" => "Rotation", "Logo_width" => "Width", "Include_latch" => "Latch",
        "Pin_clearance" => "Pin looseness", "Pattern_gap" => "Gap between cells", "Pattern_bevel" => "Sloped sides",
        "Pattern_seed" => "Layout number",
        _ => return cap(&name.replace('_', " ").to_lowercase()),
    }.into()
}
pub fn unit(name: &str) -> &'static str {
    match name {
        "Dividers_x" | "Dividers_y" | "Tray_columns" | "Tray_rows" | "Resolution" | "Hinge_count" | "Latch_count" | "Pattern_seed" => "",
        "Text_rotation" | "Logo_rotation" => "°",
        _ => "mm",
    }
}
pub fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// A picture chosen for the lid.
#[derive(Clone, Debug, PartialEq)]
pub struct LogoPick {
    pub name: String,
    pub data: Arc<Vec<u8>>,
    pub traced: bool,
    pub threshold: f64,
    pub invert: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub vals: Vals,
    pub dividers_on: bool,
    pub items: Vec<Item>,
    pub gap: f64,
    pub logo: Option<LogoPick>,
    pub open: f64,
}
impl Default for Settings {
    fn default() -> Self {
        let mut s = Settings { vals: params::defaults(), dividers_on: false, items: Vec::new(), gap: 0.4, logo: None, open: 0.0 };
        s.set_pockets(&s.pockets()); // written as they are after an edit, so the two compare equal
        s
    }
}

impl Settings {
    pub fn num(&self, n: &str) -> f64 {
        self.vals.get(n).and_then(Value::as_f64).unwrap_or(0.0)
    }
    pub fn flag(&self, n: &str) -> bool {
        self.vals.get(n).and_then(Value::as_bool).unwrap_or(false)
    }
    pub fn str(&self, n: &str) -> &str {
        self.vals.get(n).and_then(Value::as_str).unwrap_or("")
    }
    pub fn set(&mut self, n: &str, v: impl Into<Value>) {
        self.vals.insert(n.into(), v.into());
    }
    pub fn pockets(&self) -> Vec<Pocket> {
        params::pockets(&self.vals)
    }
    pub fn set_pockets(&mut self, p: &[Pocket]) {
        self.set("Pockets", p.iter().map(|p| p.to_json()).collect::<Vec<_>>());
    }
    pub fn tray(&self) -> Vec<tray::Shape> {
        tray::pockets(self.num("Tray_columns") as i64, self.num("Tray_rows") as i64, &params::merges(&self.vals))
    }
    pub fn set_tray(&mut self, p: &[tray::Shape]) {
        self.set("Tray_merges", json!(tray::merges(p)));
    }
    pub fn press(&self) -> bool { self.str("Lid_style") == "press-fit" }
    pub fn latch(&self) -> bool { self.flag("Include_latch") && !self.press() }
    pub fn tray_on(&self) -> bool { self.flag("Include_tray") }
    pub fn insert_on(&self) -> bool { self.flag("Include_insert") && !self.tray_on() }
    pub fn dividers(&self) -> bool { self.dividers_on && !self.tray_on() }
    pub fn has_text(&self) -> bool { !self.str("Lid_text").trim().is_empty() }
    fn top_text(&self) -> bool { self.has_text() && self.str("Text_face") == "lid top" }

    /// Is this option any use with the others as they are?
    pub fn shown(&self, name: &str) -> bool {
        let tex = self.str("Texture");
        let cells = tex != "none" && tex != "grooves";
        let count = self.num("Dividers_x") + self.num("Dividers_y") > 0.0;
        match name {
            "Tray_columns" | "Tray_rows" | "Tray_merges" | "Tray_wall" | "Tray_floor" => self.tray_on(),
            "Dividers_on" | "Include_insert" => !self.tray_on(),
            "Dividers_x" | "Dividers_y" => self.dividers(),
            "Divider_thickness" | "Divider_height" => self.dividers() && count,
            "Insert_height" | "Insert_finger_notches" | "Items" | "Pockets" => self.insert_on(),
            "Insert_clearance" => self.insert_on() || self.tray_on(),
            "Pattern_size" | "Pattern_gap" | "Pattern_depth" | "Texture_ends" | "Texture_front" | "Texture_back" | "Texture_lid_top" | "Texture_margin" => cells,
            "Pattern_bevel" => matches!(tex, "honeycomb" | "diamond" | "basket weave" | "chevron" | "tread plate" | "tire tracks" | "voronoi"),
            "Pattern_seed" => matches!(tex, "voronoi" | "topographic"),
            "Tire_tread" => tex == "tire tracks",
            "Groove_pitch" | "Groove_depth" => tex == "grooves",
            "Printed_pins" | "Include_latch" | "Hinge_count" | "Hinge_screw_length" | "Knuckle_rounding" => !self.press(),
            "Pin_clearance" => !self.press() && self.flag("Printed_pins"),
            "Snap_bead" => self.press(),
            "Text_face" | "Text_style" | "Text_size" | "Text_font" | "Text_rotation" | "Text_depth" => self.has_text(),
            "Text_position" => self.top_text(),
            "Text_margin" => self.top_text() && self.str("Text_position") != "center",
            "Logo_rotation" | "Logo_style" | "Logo_position" | "Logo_width" | "Logo_depth" => self.logo.is_some(),
            "Logo_margin" => self.logo.is_some() && self.str("Logo_position") != "center",
            "Latch_count" | "Latch_screw_length" | "Latch_drop" | "Latch_preload" | "Latch_snap" | "Latch_rounding" => self.latch(),
            _ => true,
        }
    }

    /// The line under an option. Some describe only the choice made.
    pub fn hint(&self, name: &str) -> String {
        let turned = |a: f64| if a == 0.0 { "Level.".to_string() } else { format!("Turned {}° {}.", a.abs(), if a > 0.0 { "anticlockwise" } else { "clockwise" }) };
        let corner = |p: &str| if p == "center" { "Centred on the lid top.".to_string() } else { format!("In the {p} corner, as seen from the front.") };
        let v = self.str(name);
        match name {
            "Dividers_on" => "Fixed walls, printed as part of the base.",
            "Include_tray" if self.tray_on() => "Drops into the base and lifts out by its walls. Built-in dividers and the insert are off while it is on.",
            "Include_tray" => "A thin-walled tray that lifts out, with pockets you can join into bigger ones.",
            "Texture" => match v {
                "none" => "Smooth walls and lid.",
                "grooves" => "Level grooves across the two end faces only.",
                "honeycomb" => "Sunken hexagons.",
                "diamond" => "Sunken diamonds.",
                "dots" => "Round dimples.",
                "ribs" => "Rounded flutes running up the walls.",
                "triangles" => "Sunken three-sided pyramids that catch the light.",
                "basket weave" => "Blocks of three bars, alternating direction.",
                "chevron" => "Zigzag grooves.",
                "tread plate" => "Raised lozenges, like a metal toolbox. The lid top may print a little rough.",
                "tire tracks" => "Off-road tire tracks. A bigger pattern size gives fewer, wider tracks.",
                "voronoi" => "Irregular cells, like cracked stone.",
                "topographic" => "Flowing contour lines, like a map.",
                _ => "",
            },
            "Tire_tread" => match v {
                "mud terrain" => "Long hooked lugs that lock together.",
                "rock crawler" => "Chunky, uneven blocks.",
                "tractor" => "Long bars in a V.",
                "all terrain" => "Interlocked slanted bricks.",
                "sawtooth" => "Wavy blades either side of a blocky centre.",
                "rally" => "Arrows down the middle, square blocks at the edges.",
                _ => "",
            },
            "Pattern_size" => match self.str("Texture") {
                "honeycomb" => "Across the flats of one cell",
                "diamond" => "Corner to corner",
                "dots" => "Width of one dot",
                "ribs" => "Width of one rib",
                _ => "Scales the whole pattern",
            },
            "Lid_style" if self.press() => "A separate lid that clicks shut over a bead round the lip.",
            "Lid_style" => "The lid swings on pin hinges along the back.",
            "Include_latch" if self.flag(name) => "A latch on the front holds the lid shut.",
            "Include_latch" => "No latch: the lid rests shut on its lip.",
            "Printed_pins" if self.flag(name) => "Snap-in pins, cut to length. The hex head sits in the nut pocket, so no screws or nuts.",
            "Printed_pins" => "Off: use M3 screws and nuts.",
            "Text_style" => match v {
                "embossed" => "Raised letters in a shallow recess. The lid still prints top-down, no supports.",
                "engraved" => "Letters cut into the surface.",
                _ => "Letters cut in and filled by a separate part. Print it in a second colour.",
            },
            "Logo_style" => match v {
                "embossed" => "Raised in a shallow recess. The lid still prints top-down, no supports.",
                "engraved" => "Cut into the lid top.",
                _ => "Cut in and filled by a separate Inlay part. Print it in a second colour.",
            },
            "Text_face" => return match v {
                "lid top" => "On top of the lid.".into(),
                f => format!("Centred on the base's {f}{}", if f.contains("end") { "." } else { " wall." }),
            },
            "Text_rotation" | "Logo_rotation" => return turned(self.num(name)),
            "Text_position" | "Logo_position" => return corner(v),
            "Lid_text" => return self.missing_letters().map(|m| format!("The built-in fonts have no {m}. It is left out.")).unwrap_or_default(),
            _ => return params::find(name).map(|p| p.caption.clone()).unwrap_or_default(),
        }.into()
    }
    fn missing_letters(&self) -> Option<String> {
        let face = rustybuzz::Face::from_slice(crate::text::font(self.str("Text_font")), 0)?;
        let m: String = self.str("Lid_text").chars().filter(|c| !c.is_control() && face.glyph_index(*c).is_none()).collect();
        (!m.is_empty()).then_some(m)
    }

    /// The line on the right of a section's title.
    pub fn summary(&self, section: &str, item_pockets: usize) -> String {
        let n = |x: &str| crate::solid::g6(self.num(x));
        match section {
            "size" => format!("{} × {} × {} mm inside", n("Inner_width"), n("Inner_depth"), n("Inner_height")),
            "lid" => if self.press() { "Press-fit" } else if self.latch() { "Hinged, latch" } else { "Hinged, no latch" }.into(),
            "walls" => format!("{} mm wall · {} mm corners", n("Wall"), n("Corner_radius")),
            "texture" => cap(self.str("Texture")),
            "text" if self.has_text() => format!("“{}” · {} · {}", self.str("Lid_text").trim(), self.str("Text_face"), self.str("Text_style")),
            "logo" if self.logo.is_some() => format!("{} · {}", self.logo.as_ref().unwrap().name, self.str("Logo_style")),
            "text" | "logo" => "None".into(),
            "inside" if self.tray_on() => format!("Lift-out tray, {} pockets", self.tray().len()),
            "inside" => {
                let d = self.num("Dividers_x") + self.num("Dividers_y");
                let mut out = Vec::new();
                if self.dividers() && d > 0.0 { out.push(format!("{d} dividers")); }
                if self.insert_on() { out.push(format!("insert, {} pockets", self.pockets().len() + item_pockets)); }
                if out.is_empty() { "Empty".into() } else { cap(&out.join(" · ")) }
            }
            "quality" => format!("{} segments per circle", n("Resolution")),
            _ => String::new(),
        }
    }

    /// The model's settings, with switched-off options left out and item pockets added.
    pub fn for_model(&self, placed: &[Pocket]) -> Vals {
        let mut v = self.vals.clone();
        if !self.dividers() {
            v.insert("Dividers_x".into(), json!(0));
            v.insert("Dividers_y".into(), json!(0));
        }
        if self.insert_on() {
            v.insert("Pockets".into(), self.pockets().iter().chain(placed).map(|p| p.to_json()).collect::<Vec<_>>().into());
        }
        let face = rustybuzz::Face::from_slice(crate::text::font(self.str("Text_font")), 0);
        let text: String = self.str("Lid_text").trim().chars().filter(|c| !c.is_control() && face.as_ref().is_some_and(|f| f.glyph_index(*c).is_some())).collect();
        v.insert("Lid_text".into(), text.into());
        v
    }

    // ----------------------------------------------------------- saving ---
    pub fn save(&self, folder: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        let logo = keep_logo(self.logo.as_ref(), folder, "logo-")?;
        let all = json!({"values": self.vals, "dividers_on": self.dividers_on, "gap": self.gap, "open": self.open, "logo": logo,
            "items": self.items.iter().map(|i| json!([i.id, i.n, if i.up { "up" } else { "flat" }])).collect::<Vec<_>>()});
        // Written beside it first, so a crash cannot leave half a file.
        let tmp = folder.join("settings.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&all)?)?;
        std::fs::rename(tmp, folder.join("settings.json"))?;
        drop_logos(&logo, folder, "logo-")
    }
    /// What was saved; anything missing or not valid keeps its starting value.
    pub fn load(folder: &std::path::Path) -> Self {
        let mut s = Settings::default();
        let Some(j) = std::fs::read(folder.join("settings.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return s };
        for p in params::all() {
            let v = &j["values"][&p.name];
            let ok = match &p.kind {
                Kind::Bool => v.is_boolean(),
                Kind::Text => v.as_str().is_some_and(|t| t.chars().count() <= 40),
                Kind::Choice(c) => v.as_str().is_some_and(|t| c.iter().any(|x| x == t)),
                Kind::NumChoice(c) => v.as_f64().is_some_and(|t| c.iter().any(|x| x.0 == t)),
                Kind::Num { min, max, .. } => v.as_f64().is_some_and(|t| min.is_none_or(|m| t >= m) && max.is_none_or(|m| t <= m)),
            };
            if ok { s.set(&p.name, v.clone()); }
        }
        for list in ["Pockets", "Tray_merges"] {
            if j["values"][list].is_array() { s.set(list, j["values"][list].clone()); }
        }
        // Rewritten from what could be read, so nothing odd is carried along.
        s.set_pockets(&s.pockets());
        s.set_tray(&s.tray());
        s.dividers_on = j["dividers_on"] == true;
        s.gap = j["gap"].as_f64().filter(|g| (0.1..=1.5).contains(g)).unwrap_or(s.gap);
        s.open = j["open"].as_f64().filter(|o| (0.0..=180.0).contains(o)).unwrap_or(0.0);
        for i in j["items"].as_array().into_iter().flatten() {
            if let (Some(id), Some(n), Some(way)) = (i[0].as_str(), i[1].as_u64(), i[2].as_str()) {
                if items::thing(id).is_some() && (1..=99).contains(&n) { s.items.push(Item { id: id.into(), n: n as usize, up: way == "up" }); }
            }
        }
        s.logo = find_logo(&j["logo"], folder, "logo-");
        s
    }
    pub fn p(&self) -> P {
        P::new(&self.vals)
    }
}
/// Puts a logo's file in the folder; what to write in the settings to find it again.
pub fn keep_logo(l: Option<&LogoPick>, folder: &std::path::Path, start: &str) -> std::io::Result<Value> {
    let Some(l) = l else { return Ok(Value::Null) };
    let file = format!("{start}{:016x}", hash(&l.data));
    if !folder.join(&file).exists() { std::fs::write(folder.join(&file), l.data.as_slice())?; }
    Ok(json!({"name": l.name, "file": file, "threshold": l.threshold, "invert": l.invert}))
}
/// Removes logo files that are no longer in use.
pub fn drop_logos(logo: &Value, folder: &std::path::Path, start: &str) -> std::io::Result<()> {
    let keep = logo["file"].as_str().unwrap_or("");
    for f in std::fs::read_dir(folder)?.flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.starts_with(start) && n != keep { let _ = std::fs::remove_file(f.path()); }
    }
    Ok(())
}
pub fn find_logo(l: &Value, folder: &std::path::Path, start: &str) -> Option<LogoPick> {
    let file = l["file"].as_str().filter(|f| f.starts_with(start) && !f.contains(['/', '\\', '.']))?;
    let mut pick = LogoPick::new(l["name"].as_str()?, std::fs::read(folder.join(file)).ok()?).ok()?;
    pick.threshold = l["threshold"].as_f64().unwrap_or(0.5).clamp(0.05, 0.95);
    pick.invert = l["invert"] == true;
    Some(pick)
}
impl LogoPick {
    pub fn new(name: &str, data: Vec<u8>) -> Result<Self, String> {
        crate::logo::check(&data)?;
        Ok(LogoPick { name: name.into(), traced: !crate::logo::is_svg(&data), data: data.into(), threshold: 0.5, invert: false })
    }
}
fn hash(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}
/// The app's own folder. Apart from the first version's, which it leaves alone.
pub fn folder() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("CaseStudio2")
}
/// Ready-made sizes: name, then width, depth, height.
pub fn presets() -> Vec<(String, [f64; 3])> {
    let line = params::SCAD.lines().find(|l| l.starts_with("Preset = ")).unwrap_or("");
    let list = line.split_once('[').map_or("", |l| l.1).trim_end_matches(']');
    list.split(',').filter_map(|o| {
        let (name, size) = o.split_once(':')?.1.trim().rsplit_once(' ')?;
        let n: Vec<f64> = size.split('x').filter_map(|x| x.parse().ok()).collect();
        let n: [f64; 3] = n.try_into().ok()?;
        Some((format!("{name}  {} × {} × {} mm", n[0], n[1], n[2]), n))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_setting_has_a_place() {
        let mut listed: Vec<&str> = SECTIONS.iter().flat_map(|s| s.main.iter().chain(s.more)).copied().collect();
        for p in params::all() { assert!(listed.contains(&p.name.as_str()), "{} is in no section", p.name); }
        listed.retain(|n| params::find(n).is_none());
        assert_eq!(listed, ["Logo", "Tray_merges", "Dividers_on", "Items", "Pockets"]);
        assert_eq!(presets().len(), 4);
    }
    #[test]
    fn saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("cs-save-{}", std::process::id()));
        let mut s = Settings::default();
        s.set("Texture", "voronoi");
        s.set("Inner_width", 143.0);
        s.set("Lid_text", "Größe “7”");
        s.items.push(Item { id: "aa".into(), n: 9, up: true });
        s.set_tray(&tray::join(&s.tray(), &[(0, 0), (1, 0), (1, 1)]));
        s.logo = Some(LogoPick::new("a.svg", b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'><path d='M0 0H9V5H0Z'/></svg>".to_vec()).unwrap());
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).summary("inside", 0), s.summary("inside", 0));
        let back = Settings::load(&dir);
        assert_eq!((back.items.clone(), back.logo.clone(), back.for_model(&[])), (s.items.clone(), s.logo.clone(), s.for_model(&[])));
        // Nonsense in the file falls back to the starting values.
        std::fs::write(dir.join("settings.json"), r#"{"values":{"Texture":"mud","Inner_width":9e9,"Wall":"x","Pockets":[1,["rect"]]},"items":[["zz",1,"up"]],"logo":{"name":"a","file":"..\\x"}}"#).unwrap();
        let odd = Settings::load(&dir);
        assert_eq!((odd.num("Inner_width"), odd.str("Texture"), odd.items.len(), odd.logo.is_none()), (120.0, Settings::default().str("Texture"), 0, true));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
