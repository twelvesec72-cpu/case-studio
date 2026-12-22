//! The settings. Names, limits, choices and captions are read from the
//! Customizer comments of the embedded `hinged_case.scad`, so that file stays
//! the one place they are described.
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

pub const SCAD: &str = include_str!("../../hinged_case.scad");
pub type Vals = Map<String, Value>;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Bool,
    Num { min: Option<f64>, max: Option<f64>, step: f64 },
    NumChoice(Vec<(f64, String)>),
    Text,
    Choice(Vec<String>),
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub group: String,
    pub caption: String,
    pub kind: Kind,
    pub initial: Value,
}

fn parse() -> (Vec<Param>, Value, Value) {
    let (mut out, mut group, mut caption) = (Vec::new(), String::new(), String::new());
    let (mut pockets, mut merges) = (json!([]), json!([]));
    for line in SCAD.lines() {
        let line = line.trim_end();
        if let Some(g) = line.strip_prefix("/* [").and_then(|r| r.strip_suffix("] */")) {
            if g == "Hidden" {
                break;
            }
            group = g.to_string();
            caption.clear();
            continue;
        }
        if let Some(c) = line.strip_prefix("//") {
            caption = c.trim().to_string();
            continue;
        }
        let Some((name, rest)) = line.split_once(" = ") else {
            caption.clear();
            continue;
        };
        let Some((lit, note)) = split_value(rest) else { continue };
        let cap = std::mem::take(&mut caption);
        if name == "Pockets" || name == "Tray_merges" {
            let v = serde_json::from_str(lit).expect("list in the .scad");
            if name == "Pockets" { pockets = v } else { merges = v }
            continue;
        }
        if ["Part", "Open_angle", "Latch_angle", "Logo_file", "Logo_aspect", "Preset"].contains(&name) || group.is_empty() {
            continue;
        }
        let note = note.trim().trim_start_matches("//").trim();
        let list = note.strip_prefix('[').and_then(|n| n.strip_suffix(']'));
        let (kind, initial) = if lit == "true" || lit == "false" {
            (Kind::Bool, json!(lit == "true"))
        } else if let Some(s) = lit.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            match list {
                Some(l) => (Kind::Choice(l.split(',').map(|s| s.trim().to_string()).collect()), json!(s)),
                None => (Kind::Text, json!(s)),
            }
        } else {
            let v: f64 = lit.parse().expect("number in the .scad");
            let l = list.unwrap_or("");
            let kind = if l.contains(',') {
                Kind::NumChoice(l.split(',').map(|o| {
                    let (a, b) = o.split_once(':').unwrap_or((o, o));
                    (a.trim().parse().unwrap(), b.trim().to_string())
                }).collect())
            } else {
                let n: Vec<f64> = l.split(':').filter_map(|x| x.trim().parse().ok()).collect();
                match n[..] {
                    [a, b] => Kind::Num { min: Some(a), max: Some(b), step: 1.0 },
                    [a, s, b] => Kind::Num { min: Some(a), max: Some(b), step: s },
                    _ => Kind::Num { min: None, max: None, step: 1.0 },
                }
            };
            (kind, json!(v))
        };
        out.push(Param { name: name.to_string(), group: group.clone(), caption: cap, kind, initial });
    }
    (out, pockets, merges)
}

/// `value; // note`, minding semicolons inside a string.
fn split_value(rest: &str) -> Option<(&str, &str)> {
    let mut quoted = false;
    for (i, c) in rest.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => return Some((&rest[..i], &rest[i + 1..])),
            _ => {}
        }
    }
    None
}

fn meta() -> &'static (Vec<Param>, Value, Value) {
    static M: OnceLock<(Vec<Param>, Value, Value)> = OnceLock::new();
    M.get_or_init(parse)
}
pub fn all() -> &'static [Param] {
    &meta().0
}
pub fn find(name: &str) -> Option<&'static Param> {
    all().iter().find(|p| p.name == name)
}
/// Every model setting at its starting value.
pub fn defaults() -> Vals {
    let m = meta();
    let mut v: Vals = m.0.iter().map(|p| (p.name.clone(), p.initial.clone())).collect();
    v.insert("Pockets".into(), m.1.clone());
    v.insert("Tray_merges".into(), m.2.clone());
    v
}

/// One insert pocket: circle?, then x, y, width, depth, cut, corner radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pocket {
    pub circle: bool,
    pub v: [f64; 6],
}
impl Pocket {
    pub fn from_json(j: &Value) -> Option<Self> {
        let a = j.as_array().filter(|a| a.len() == 7)?;
        let circle = match a[0].as_str()? {
            "rect" => false,
            "circle" => true,
            _ => return None,
        };
        let mut v = [0.0; 6];
        for (k, x) in v.iter_mut().enumerate() {
            *x = a[k + 1].as_f64()?;
        }
        Some(Pocket { circle, v })
    }
    pub fn to_json(self) -> Value {
        let v = self.v;
        json!([if self.circle { "circle" } else { "rect" }, v[0], v[1], v[2], v[3], v[4], v[5]])
    }
}
pub fn pockets(v: &Vals) -> Vec<Pocket> {
    v.get("Pockets").and_then(Value::as_array).into_iter().flatten().filter_map(Pocket::from_json).collect()
}
pub fn merges(v: &Vals) -> Vec<Vec<i64>> {
    v.get("Tray_merges").and_then(Value::as_array).into_iter().flatten().filter_map(|m| {
        let m: Option<Vec<i64>> = m.as_array()?.iter().map(Value::as_i64).collect();
        m.filter(|m| m.len() >= 4 && m.len() % 4 == 0 && m.iter().all(|x| (0..=100).contains(x)))
    }).collect()
}

macro_rules! settings {
    (num: $($n:ident)*; bool: $($b:ident)*; text: $($t:ident)*;) => {
        /// The settings as plain fields, named as in the .scad.
        #[allow(non_snake_case)]
        #[derive(Clone, Debug)]
        pub struct P { $(pub $n: f64,)* $(pub $b: bool,)* $(pub $t: String,)* pub Pockets: Vec<Pocket>, pub Tray_merges: Vec<Vec<i64>> }
        impl P {
            pub fn new(v: &Vals) -> Self {
                let first = |n: &str| find(n).map(|p| p.initial.clone()).unwrap_or(Value::Null);
                P {
                    $($n: v.get(stringify!($n)).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or_else(|| first(stringify!($n)).as_f64().unwrap()),)*
                    $($b: v.get(stringify!($b)).and_then(Value::as_bool).unwrap_or_else(|| first(stringify!($b)).as_bool().unwrap()),)*
                    $($t: v.get(stringify!($t)).and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| first(stringify!($t)).as_str().unwrap().to_string()),)*
                    Pockets: pockets(v), Tray_merges: merges(v),
                }
            }
        }
        #[cfg(test)]
        pub const NAMES: &[&str] = &[$(stringify!($n),)* $(stringify!($b),)* $(stringify!($t),)*];
    };
}
settings! {
    num: Inner_width Inner_depth Inner_height Lid_height Wall Floor_thickness Lid_top_thickness Corner_radius Edge_chamfer
        Lip_height Lip_thickness Rim_gap Snap_bead Hinge_count Hinge_screw_length Knuckle_rounding Pin_clearance
        Latch_count Latch_screw_length Latch_drop Latch_preload Latch_snap Latch_rounding Dividers_x Dividers_y
        Divider_thickness Divider_height Insert_height Insert_clearance Tray_columns Tray_rows Tray_wall Tray_floor
        Texture_margin Pattern_size Pattern_gap Pattern_depth Pattern_seed Groove_pitch Groove_depth
        Text_size Text_rotation Text_depth Text_margin Logo_width Logo_rotation Logo_depth Logo_margin
        Pivot_bore Head_bore Head_depth Nut_flats Nut_depth Knuckle_radius Joint_gap Swing_gap Resolution;
    bool: Printed_pins Include_latch Include_insert Insert_finger_notches Include_tray
        Texture_ends Texture_front Texture_lid_top Pattern_bevel;
    text: Lid_style Texture Tire_tread Texture_back Lid_text Text_face Text_position Text_style Text_font
        Logo_position Logo_style;
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every setting in the .scad is one the Rust model reads, and the reverse.
    #[test]
    fn same_settings_as_the_scad() {
        let mut a: Vec<&str> = all().iter().map(|p| p.name.as_str()).collect();
        let mut b = NAMES.to_vec();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }
}
