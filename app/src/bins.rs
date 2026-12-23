//! Stackable bins. Every bin covers whole squares of one grid, UNIT mm a side,
//! with its front left corner on the origin, front at y = 0.
//!
//! Stacking: lugs stand on the top edges every UNIT / 2, always the same
//! distance from a grid line, and the underside has sockets for them along all
//! four sides of every square it covers. So it makes no difference how the
//! squares below are divided into bins.
use crate::limits::{self, Note};
use crate::params::{self, P};
use crate::solid::*;
use crate::{stl, text, texture};
use serde_json::json;
use std::io::Write;

#[path = "bin_styles.rs"]
mod styles;
pub use styles::{DESIGNS, STYLES};
#[path = "bin_mount.rs"]
mod mount;
pub use mount::{LIFT, STRIP_DOWN};

pub const UNIT: f64 = 40.0;
/// Half the gap between neighbours.
const GAP: f64 = 0.25;
/// Width of the flat top edge, and thickness of the front wall.
const BAND: f64 = 5.0;
/// Lug middles are this far from the grid line.
const LINE: f64 = GAP + BAND / 2.0;
const CORNER: f64 = 5.0;
const FLOOR: f64 = 3.6;
const LUG: [f64; 3] = [8.0, 2.4, 2.0]; // long, wide, high
const LUG_TOP: f64 = 0.6; // drawn in on every side by the top
/// Where along each square's side the lugs are.
const LUGS: [f64; 2] = [UNIT / 4.0, UNIT * 0.75];
/// The sides of a deep, open-fronted bin reach full height this far back.
const FULL: f64 = 23.5;
/// Middle of a foot, from the grid lines at its corner.
const FOOT: f64 = 12.5;
pub const FOOT_HIGH: f64 = 1.5;
/// The nameplate: lip in front of it, and its own thickness.
const PLATE_IN: f64 = 1.0;
pub const PLATE_T: f64 = 1.8;
const LETTER: f64 = 0.6;
const FN: usize = 48;

pub const TEXTURES: [&str; 13] = ["none", "grooves", "honeycomb", "diamond", "dots", "ribs", "triangles", "basket weave", "chevron", "tread plate", "tire tracks", "voronoi", "topographic"];
settings! { Bin
    num {
        wide = 2.0, 1.0, 6.0; deep = 2.0, 1.0, 6.0; height = 50.0, 25.0, 150.0; front_height = 22.0, 12.0, 100.0; wall = 2.0, 1.6, 3.0;
        pattern_size = 5.0, 3.0, 14.0; plate_height = 14.0, 8.0, 30.0; letters = 7.0, 4.0, 24.0;
        mat_thick = 1.6, 1.0, 4.0; stack_gap = 0.25, 0.1, 0.5; plate_gap = 0.2, 0.05, 0.5; mat_gap = 0.4, 0.1, 1.0;
        scoop_size = 16.0, 5.0, 40.0; rail = 2.0, 1.0, 6.0; screw = 4.2, 3.0, 5.0;
    }
    flag { scoop = false; mat = true; mat_ribs = true; feet = true; }
    pick {
        plate_design = "match", DESIGNS.map(|s| s.0);
        style = "stamped", STYLES.map(|s| s.0);
        front = "open", ["open", "closed"]; mount = "none", ["none", "cleat", "screws"]; support = "rib", ["none", "rib", "full"];
        plate = "slide", ["slide", "built", "none"]; letter_style = "raised", ["raised", "engraved", "inlay"];
        font = "Sans Bold", ["Sans Bold", "Sans", "Serif Bold", "Mono Bold"]; texture = "honeycomb", TEXTURES;
    }
    text { names = "Washers"; }
}

/// A rectangle with its corners cut off.
fn octagon(x0: f64, y0: f64, x1: f64, y1: f64, front: f64, back: f64) -> X {
    let (a, b) = (front.max(0.3), back.max(0.3));
    poly(&[[x0 + a, y0], [x1 - a, y0], [x1, y0 + a], [x1, y1 - b], [x1 - b, y1], [x0 + b, y1], [x0, y1 - b], [x0, y0 + a]])
}
fn slab(x: &X, z: f64, h: f64) -> M { extrude(x, h).translate(0.0, 0.0, z) }
/// A block whose top is `by` smaller all round, or larger if that is negative.
fn wedge(long: f64, wide: f64, by: f64, z: f64, h: f64) -> M {
    let mut pts = Vec::new();
    for (x, y, z) in [(long, wide, z), (long - 2.0 * by, wide - 2.0 * by, z + h)] {
        for (a, b) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { pts.push([a * x / 2.0, b * y / 2.0, z]); }
    }
    M::hull_pts(&pts)
}
/// A round peg from (height, radius) steps.
fn turned(p: &[(f64, f64)], x: f64, y: f64) -> M {
    let parts: Vec<M> = p.windows(2).map(|w| {
        let pts: Vec<[f64; 3]> = w.iter().flat_map(|(z, r)| circle_pts(*r, FN).into_iter().map(move |q| [q[0], q[1], *z])).collect();
        M::hull_pts(&pts)
    }).collect();
    union(&parts).translate(x, y, 0.0)
}

impl Bin {
    fn tidy(&mut self) { (self.wide, self.deep, self.rail) = (self.wide.round(), self.deep.round(), self.rail.round()); }
    fn w(&self) -> f64 { self.wide * UNIT }
    fn d(&self) -> f64 { self.deep * UNIT }
    pub fn open(&self) -> bool { self.front == "open" }
    fn front_top(&self) -> f64 { if self.open() { self.front_height } else { self.height } }
    /// Where the sides reach full height.
    fn full_from(&self) -> f64 { if !self.open() { 0.0 } else if self.deep > 1.0 { FULL } else { GAP + BAND } }
    /// Where the supports for smaller bins start.
    fn rib_from(&self) -> f64 {
        if self.support == "full" || !self.open() || self.deep <= 1.0 { return GAP + BAND - EPS; }
        // The lug nearest the middle, so that a bin resting on it cannot tip.
        let steps = ((self.d() / 2.0 - LUGS[0]) / (UNIT / 2.0)).floor();
        LUGS[0] + steps * UNIT / 2.0 - LUG[0] / 2.0 - 1.0
    }
    pub fn supported(&self) -> bool { self.support != "none" && self.wide > 1.0 }
    pub fn check(&self) -> Result<(), String> {
        let low = 4.0 + if self.plate == "none" { 4.0 } else { self.plate_height };
        if self.front_top() < low { return Err(format!("The front is too low for its nameplate. Raise “Front height” to {} mm, or lower “Nameplate height”.", g6(low))); }
        if self.open() && self.height < self.front_height + 8.0 { return Err(format!("The sides must be at least 8 mm taller than the front. Raise “Height” to {} mm, or lower “Front height”.", g6(self.front_height + 8.0))); }
        self.check_mount()
    }
    /// Puts right what does not work, after a change from `old`, which did.
    pub fn settle(&mut self, old: &Bin) -> Option<Note> {
        let msg = self.check().err()?;
        if let Some(n) = self.one_number(old).filter(|_| old.check().is_ok()) {
            let with = |x| { let mut b = old.clone(); b.set_num(n, x); b.check() };
            let (v, text) = limits::nearest(self.num(n), old.num(n), Bin::range(n), 2, " mm", with);
            self.set_num(n, v);
            return text.map(|text| Note { name: Some(n.into()), text });
        }
        let before = self.clone();
        let mut did = Vec::new();
        if self.screws() && !self.open() {
            // Whichever was chosen last stays.
            if old.screws() { self.mount = "none".into(); did.push("The screw holes are off.".into()); } else { self.front = "open".into(); did.push("The front is now open.".to_string()); }
        }
        let low = 4.0 + if self.plate == "none" { 4.0 } else { self.plate_height };
        if self.open() { self.front_height = self.front_height.max(low); }
        self.height = self.height.max(self.lowest().max(if self.open() { 0.0 } else { low }).ceil());
        for (n, t) in [("front_height", "Front height"), ("height", "Height")] {
            if self.num(n) != before.num(n) { did.push(format!("“{t}” is now {} mm.", g6(self.num(n)))); }
        }
        Some(Note { name: None, text: format!("{} {}", limits::why(&msg), did.join(" ")) })
    }
    /// The names, one for each plate.
    pub fn labels(&self) -> Vec<String> {
        let all: Vec<String> = self.names.split(',').map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
        if self.plate == "built" { all.into_iter().take(1).collect() } else { all }
    }
    /// What is inside the walls, `t` thick at the sides and back.
    fn inside(&self, t: f64, less: f64) -> X {
        let c = CORNER + (t + less) * std::f64::consts::SQRT_2;
        let (s, f, b) = (t + less, BAND + less, t.max(self.back()) + less);
        octagon(GAP + s, GAP + f, self.w() - GAP - s, self.d() - GAP - b, c - s - f, c - s - b)
    }

    // -------------------------------------------------------- stacking ---
    /// Lug middles on the grid, and whether they run along y.
    fn lugs(&self) -> Vec<(f64, f64, bool)> {
        let mut out = Vec::new();
        let along = |n: f64| (0..n as i64).flat_map(|k| LUGS.map(|l| k as f64 * UNIT + l));
        let half = LUG[0] / 2.0;
        for y in along(self.deep) {
            if y - half >= self.full_from() { out.extend([(LINE, y, true), (self.w() - LINE, y, true)]); }
            if self.supported() && y - half >= self.rib_from().max(self.full_from()) {
                for i in 1..self.wide as i64 { out.extend([-LINE, LINE].map(|o| (i as f64 * UNIT + o, y, true))); }
            }
        }
        for x in along(self.wide) {
            out.push((x, self.d() - LINE, false));
            // A nameplate slides out through the front's top edge.
            if !self.open() && self.plate != "slide" { out.push((x, LINE, false)); }
        }
        out
    }
    fn put(m: &M, (x, y, turn): (f64, f64, bool)) -> M { if turn { m.rotate(0.0, 0.0, 90.0) } else { m.clone() }.translate(x, y, 0.0) }
    fn sockets(&self) -> Vec<M> {
        let g = self.stack_gap;
        let one = union(&[wedge(LUG[0] + 2.0 * g, LUG[1] + 2.0 * g, LUG_TOP, 0.0, LUG[2]).translate(0.0, 0.0, 0.0),
            wedge(LUG[0] + 2.0 * g + 0.02, LUG[1] + 2.0 * g + 0.02, 0.0, -1.0, 1.0 + EPS),
            wedge(LUG[0] + 2.0 * g - 2.0 * LUG_TOP, LUG[1] + 2.0 * g - 2.0 * LUG_TOP, 0.0, LUG[2] - EPS, 0.3)]);
        let mut out = Vec::new();
        for i in 0..self.wide as i64 { for j in 0..self.deep as i64 {
            let (x, y) = (i as f64 * UNIT, j as f64 * UNIT);
            for l in LUGS {
                for o in [LINE, UNIT - LINE] { out.extend([Self::put(&one, (x + o, y + l, true)), Self::put(&one, (x + l, y + o, false))]); }
            }
        } }
        out
    }

    // -------------------------------------------------------- nameplate ---
    /// Half the width that shows, and the plate's foot.
    fn plate_half(&self) -> f64 { (self.w() - 2.0 * GAP) / 2.0 - CORNER - 3.4 }
    /// Height of the nameplate, or of the panel for a built-in name.
    fn plate_tall(&self) -> f64 { self.plate_height - if self.plate == "built" { 1.6 } else { 0.2 } }
    fn plate_z(&self) -> f64 { self.front_top() - self.plate_height }
    /// A profile in (x, depth behind the front face), standing from z up to z + h.
    fn front_prism(&self, p: &[V2], z: f64, h: f64) -> M {
        let q: Vec<V2> = p.iter().map(|q| [self.w() / 2.0 + q[0], GAP + q[1]]).collect();
        slab(&poly(&q), z, h)
    }
    /// A profile in (depth, z), run along x for `half` each way.
    fn front_bar(&self, p: &[V2], half: f64) -> M {
        let q: Vec<V2> = p.iter().map(|q| [GAP + q[0], q[1]]).collect();
        xprism(&poly(&q), self.w() / 2.0 - half, 2.0 * half)
    }
    fn plate_slot(&self) -> M {
        let (a, back) = (self.plate_half(), PLATE_IN + PLATE_T + 0.2);
        let e = a + back - 0.8;
        self.front_prism(&[[-a, -1.0], [a, -1.0], [a, 0.8], [e, back], [-e, back], [-a, 0.8]], self.plate_z(), self.plate_height + 5.0)
    }
    /// The plate as printed: on its back, from y = 0 up, x about the middle.
    fn blank(&self) -> M {
        let g = self.plate_gap * std::f64::consts::SQRT_2;
        let a = self.plate_half() + PLATE_IN - 0.8 - g;
        let h = self.plate_height - 0.2;
        let body = extrude(&poly(&[[-a - PLATE_T, 0.0], [a + PLATE_T, 0.0], [a, PLATE_T], [-a, PLATE_T]]), h).rotate(90.0, 0.0, 0.0).translate(0.0, h, 0.0);
        // A groove that clicks over the ridge in the slot.
        let z = self.plate_height - 4.1;
        body.difference(&xprism(&poly(&[[z - 0.75, -0.1], [z + 0.75, -0.1], [z, 0.6]]), -a - 5.0, 2.0 * a + 10.0))
    }
    /// Lettering about the origin, shrunk to fit the plate; how much, too.
    fn lettering(&self, name: &str) -> (X, f64) {
        let (loops, b) = text::shape(name, &self.font, self.letters, 48.0);
        if loops.is_empty() { return (X::empty(), 1.0); }
        let k = self.margins().iter().map(|(side, ends)| ((2.0 * self.plate_half() - side) / b[2]).min((self.plate_tall() - ends) / b[3])).fold(0.0, f64::max).min(1.0);
        (X::from_polygons_with_fill_rule(&loops, FillRule::NonZero).translate(-b[0] - b[2] / 2.0, -b[1] - b[3] / 2.0).scale(k, k), k)
    }
    /// How much there is of a plate's raised letters.
    pub fn lettering_volume(&self, name: &str) -> f64 { self.lettering(name).0.area() * LETTER }
    /// One plate and its letters, if those are a part of their own.
    pub fn nameplate(&self, name: &str) -> (M, M) {
        let art = self.lettering(name).0.translate(0.0, (self.plate_height - 0.2) / 2.0);
        // All that stands on the plate goes on as one flat shape. Joining border and
        // letters as separate solids of the same height can crash the engine.
        let trim = self.trim(self.plate_tall()).translate(0.0, self.plate_tall() / 2.0);
        let raised = self.letter_style == "raised";
        let up = if raised { trim.union(&art) } else { trim };
        let mut blank = self.blank();
        if !up.is_empty() { blank = blank.union(&slab(&up, PLATE_T - EPS, LETTER + EPS)); }
        let rivets = self.plate_rivets(self.plate_tall());
        if !rivets.is_empty() { blank = blank.union(&rivets.translate(0.0, (self.plate_height - 0.2) / 2.0, PLATE_T)); }
        if art.is_empty() || raised { return (blank, M::empty()); }
        let blank = blank.difference(&slab(&art, PLATE_T - LETTER, 2.0));
        (blank, if self.letter_style == "engraved" { M::empty() } else { slab(&art, PLATE_T - LETTER, LETTER) })
    }
    /// From the way a plate prints to its place in the bin.
    pub fn in_slot(&self, m: &M) -> M {
        m.rotate(90.0, 0.0, 0.0).translate(self.w() / 2.0, GAP + PLATE_IN + PLATE_T, self.plate_z() + 0.1)
    }
    /// Lettering on the front wall itself, `d` deep, its face `d0` behind the front.
    fn on_front(&self, art: &X, d0: f64, d: f64) -> M {
        slab(art, 0.0, d).rotate(90.0, 0.0, 0.0).translate(self.w() / 2.0, GAP + d0 + d, self.plate_z() + self.plate_tall() / 2.0)
    }

    /// All the lines of a built-in nameplate; rivets too, if they are flat.
    fn front_art(&self, dots: bool) -> X {
        let h = self.plate_tall();
        let art = self.labels().first().map(|n| self.lettering(n).0).unwrap_or_else(X::empty).union(&self.trim(h));
        if dots { art.union(&self.plate_dots(h)) } else { art }
    }

    // ------------------------------------------------------------- body ---
    /// Half the width of a support at the top: the edges of the two bins it stands in for.
    fn rib_profile(&self, x: f64, more: f64) -> X {
        let (t, top, h) = (self.wall / 2.0 + more, GAP + BAND + more, self.height);
        poly(&[[x - t, FLOOR - 1.0], [x + t, FLOOR - 1.0], [x + t, h - 1.2 - top + t], [x + top, h - 1.2], [x + top, h], [x - top, h], [x - top, h - 1.2], [x - t, h - 1.2 - top + t]])
    }
    pub fn has_mat(&self) -> bool { self.mat && !self.scoop }
    /// The scoop's radius: as asked, or as much as there is room for.
    pub fn scoop_radius(&self) -> f64 {
        let deep = self.d() - 2.0 * GAP - BAND - self.side().max(self.back());
        self.scoop_size.min(self.front_top() - if self.open() { 0.5 } else { 7.0 } - FLOOR).min(deep - 3.0)
    }
    /// Rounds the corner between the front and the floor.
    fn scoop_fill(&self) -> M {
        let (r, y, z) = (self.scoop_radius(), GAP + BAND, FLOOR);
        let mut p = vec![[y - 1.0, z + r], [y - 1.0, z - 1.0], [y + r, z - 1.0]];
        // From the floor up to the front, bulging towards the corner.
        p.extend((0..=32).map(|i| 90.0 * i as f64 / 32.0).map(|a| [y + r - r * sind(a), z + r - r * cosd(a)]));
        xprism(&poly(&p), GAP + 1.0, self.w() - 2.0 * GAP - 2.0)
    }
    /// What the open front takes away.
    fn opening(&self) -> M {
        let (f, h, y) = (self.front_height, self.height, self.full_from());
        let mut p = vec![[-5.0, f]];
        p.extend(self.edge());
        p.extend([[y, h + 9.0], [-5.0, h + 9.0]]);
        xprism(&poly(&p), -5.0, self.w() + 10.0)
    }
    pub fn body(&self) -> M {
        let (w, d, h, t) = (self.w(), self.d(), self.height, self.side());
        let outer = self.outline(0.0);
        let (low, high) = (self.inside(t, 0.0), self.inside(BAND, 0.0));
        let z = h - 1.2 - (BAND - t);
        let hollow = [slab(&low, FLOOR, z - FLOOR), hull(&[slab(&low, z - EPS, EPS), slab(&high, h - 1.2, EPS)]), slab(&high, h - 1.2, 9.0)];
        let mut body = cut(slab(&outer, 0.0, h), vec![union(&hollow)]);
        if self.supported() {
            let y = self.rib_from();
            let ribs: Vec<M> = (1..self.wide as i64).map(|i| extrude(&self.rib_profile(i as f64 * UNIT, 0.0), d - 1.0 - y).rotate(90.0, 0.0, 0.0).translate(0.0, d - 1.0, 0.0)).collect();
            body = body.union(&union(&ribs).intersection(&slab(&outer, 0.0, h)));
        }
        if self.scoop { body = body.union(&self.scoop_fill().intersection(&slab(&self.outline(0.5), 0.0, h))); }
        if self.open() { body = body.difference(&self.opening()); }
        let lug = wedge(LUG[0], LUG[1], LUG_TOP, 0.0, LUG[2]).union(&wedge(LUG[0], LUG[1], 0.0, -0.5, 0.5 + EPS)).translate(0.0, 0.0, h);
        let mut add = vec![body];
        add.extend(self.lugs().into_iter().map(|l| Self::put(&lug, l)));
        let mut cuts = self.sockets();
        if self.feet { cuts.extend(self.feet_at().into_iter().map(|(x, y)| turned(&[(-1.0, 4.0), (0.6, 4.0), (1.2, 4.6), (2.6, 4.6)], x, y))); }
        let (take, mut put) = self.details();
        cuts.extend(take);
        cuts.extend(self.mount_cuts());
        match self.plate.as_str() {
            "slide" => {
                cuts.push(self.plate_slot());
                // Room for a fingertip behind the plate's top edge.
                let tip = cylinder(6.0, BAND, FN).rotate(-90.0, 0.0, 0.0).translate(w / 2.0, GAP + 1.5, self.front_top() + 1.5);
                // Only out of the front: a support may stand right behind it.
                cuts.push(tip.intersection(&slab(&square(0.0, 0.0, w, GAP + BAND), 0.0, self.front_top() + 9.0)));
            }
            "built" => {
                let h = self.plate_tall();
                // Everything here is on an upright wall, so undersides slope.
                let front = |x: &X| styles::sink(&x.mirror(1.0, 0.0), LETTER).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 180.0).translate(w / 2.0, GAP, self.plate_z() + h / 2.0);
                match self.letter_style.as_str() {
                    "raised" => {
                        cuts.push(front(&square_c(2.0 * self.plate_half(), h).difference(&self.front_art(false))));
                        let rivets = self.plate_rivets(h);
                        if !rivets.is_empty() { put.push(rivets.rotate(90.0, 0.0, 0.0).translate(w / 2.0, GAP + LETTER, self.plate_z() + h / 2.0)); }
                    }
                    "engraved" => cuts.push(front(&self.front_art(true))),
                    // The other filament fills this and holds up its roof.
                    _ => { let art = self.front_art(true); if !art.is_empty() { cuts.push(self.on_front(&art, -1.0, 1.0 + LETTER)); } }
                }
            }
            _ => {}
        }
        let mut body = cut(union(&add), cuts);
        if !put.is_empty() { body = body.union(&union(&put)); }
        if self.plate == "slide" {
            // The ridge that the plate clicks over, either side of the finger notch.
            let (z, y) = (self.front_top() - 4.0, PLATE_IN + PLATE_T + 0.2);
            let ridge = self.front_bar(&[[y + 0.3, z - 0.7], [y, z - 0.4], [y - 0.4, z], [y, z + 0.4], [y + 0.3, z + 0.7]], self.plate_half() - 0.5);
            let notch = self.front_prism(&[[-7.0, 0.0], [7.0, 0.0], [7.0, 9.0], [-7.0, 9.0]], z - 2.0, 4.0);
            body = body.union(&ridge.difference(&notch));
        }
        body
    }
    fn patterns(&self) -> Vec<M> {
        if self.texture == "none" { return Vec::new(); }
        let mut v = params::defaults();
        // Grooves are cut the same way as the ribs of a case, as one bar per pitch.
        for (k, x) in [("Texture", json!(if self.texture == "grooves" { "chevron" } else { &self.texture })), ("Pattern_size", json!(self.pattern_size)), ("Pattern_depth", json!(0.6))] { v.insert(k.into(), x); }
        let p = P::new(&v);
        let (z0, z1) = (5.0, self.height - 3.0);
        let (y0, y1) = (self.full_from().max(CORNER + 1.0) + 2.0, self.d() - CORNER - 2.0);
        let (long, tall, zc) = (y1 - y0, z1 - z0, (z0 + z1) / 2.0);
        let cutter = |id: i64, l: f64| {
            if self.texture == "grooves" {
                let n = (tall / self.pattern_size).floor().max(1.0);
                let bar = |k: f64| xprism(&poly(&[[-0.02 - 0.6, 0.02], [0.02 + 0.6, 0.02], [0.0, -0.6]]), -l / 2.0, l).rotate(0.0, 0.0, 0.0).translate(0.0, (k - (n - 1.0) / 2.0) * self.pattern_size, 0.0);
                return union(&(0..n as i64).map(|k| bar(k as f64)).collect::<Vec<_>>());
            }
            let a = texture::panel(&p, true, id, l, tall, 1.0, zc, vec![]);
            if a.on { texture::cutter(&p, &a) } else { M::empty() }
        };
        let mut out = Vec::new();
        if long > 8.0 {
            let side = |id| cutter(id, long).rotate(90.0, 0.0, 90.0).translate(0.0, (y0 + y1) / 2.0, zc);
            out.push(side(1).translate(self.w() - GAP, 0.0, 0.0));
            out.push(side(2).mirror([1.0, 0.0, 0.0]).translate(GAP, 0.0, 0.0));
        }
        if self.mounted() { return out; }
        out.push(cutter(3, self.w() - 2.0 * CORNER - 4.0).rotate(90.0, 0.0, 180.0).translate(self.w() / 2.0, self.d() - GAP, zc));
        out
    }

    // ------------------------------------------------------ loose parts ---
    fn feet_at(&self) -> Vec<(f64, f64)> {
        let (w, d) = (self.w(), self.d());
        vec![(FOOT, FOOT), (w - FOOT, FOOT), (FOOT, d - FOOT), (w - FOOT, d - FOOT)]
    }
    /// A foot as printed, pad down, the plug that pushes into the bin on top.
    fn foot() -> M {
        let z = FOOT_HIGH;
        let plug = turned(&[(0.0, 5.0), (0.5, 5.5), (z, 5.5)], 0.0, 0.0).union(&turned(&[(z - EPS, 3.8), (z + 0.6, 3.8), (z + 1.2, 4.35), (z + 1.8, 4.35), (z + 2.4, 3.7)], 0.0, 0.0));
        // Split, so that it gives as it goes in.
        plug.difference(&M::cube(1.4, 12.0, 4.0, true).translate(0.0, 0.0, z + 0.6 + 2.0))
    }
    pub fn feet_placed(&self) -> M {
        let f = Self::foot().translate(0.0, 0.0, -FOOT_HIGH);
        union(&self.feet_at().iter().map(|(x, y)| f.translate(*x, *y, 0.0)).collect::<Vec<_>>())
    }
    /// The soft mat, as printed and as it lies: on the floor, z = 0 at its foot.
    pub fn mat_flat(&self) -> M {
        let mut x = self.inside(self.side(), self.mat_gap);
        if self.supported() {
            let t = self.wall / 2.0 + self.mat_gap;
            let y = if self.support == "full" || self.deep <= 1.0 || !self.open() { 0.0 } else { self.rib_from() - self.mat_gap };
            for i in 1..self.wide as i64 { x = x.difference(&square(i as f64 * UNIT - t, y, 2.0 * t, self.d() - y)); }
        }
        if !self.mat_ribs { return slab(&x, 0.0, self.mat_thick); }
        let base = (self.mat_thick - 0.6).max(0.6);
        let reach = self.w() + self.d();
        let n = (reach / 3.0).ceil() as i64;
        let bars: Vec<X> = (0..n).map(|k| square(-reach, k as f64 * 3.0, 2.0 * reach, 1.4).rotate(45.0).translate(self.w(), 0.0)
            .intersection(&square(-1.0, -1.0, self.w() + 2.0, self.d() + 2.0))).filter(|b| !b.is_empty()).collect();
        let border = x.difference(&miter(&x, -1.2));
        let top = X::batch_union(&bars).intersection(&x).union(&border);
        slab(&x, 0.0, base).union(&slab(&top, base - EPS, self.mat_thick - base + EPS))
    }

    // ----------------------------------------------------------- output ---
    /// Every part that these settings make, by name.
    pub fn parts(&self) -> Vec<&'static str> {
        let names = !self.labels().is_empty();
        let inlay = self.letter_style == "inlay" && names;
        [("bin", true), ("nameplates", self.plate == "slide"), ("letters", self.plate != "none" && inlay), ("mat", self.has_mat()), ("feet", self.feet), ("cleat", self.cleat())]
            .into_iter().filter(|p| p.1).map(|p| p.0).collect()
    }
    /// A part where it goes in the bin; only the first of the nameplates.
    pub fn placed(&self, part: &str) -> M {
        let first = self.labels().first().cloned().unwrap_or_default();
        match part {
            "bin" => self.body(),
            "nameplates" => self.in_slot(&self.nameplate(&first).0),
            "letters" if self.plate == "slide" => self.in_slot(&self.nameplate(&first).1),
            "letters" => self.on_front(&self.front_art(true), 0.0, LETTER),
            "mat" => self.mat_flat().translate(0.0, 0.0, FLOOR),
            "feet" => self.feet_placed(),
            "cleat" => self.strip_placed(),
            _ => M::empty(),
        }
    }
    /// A plate with raised letters as two colours: the plate, and all that stands on it.
    pub fn two_tone(&self) -> Option<[M; 2]> {
        if self.plate != "slide" || self.letter_style != "raised" { return None; }
        let art = self.labels().first().map(|n| self.lettering(n).0).unwrap_or_else(X::empty).translate(0.0, (self.plate_height - 0.2) / 2.0);
        let half = (self.plate_height - 0.2) / 2.0;
        let top = slab(&self.trim(self.plate_tall()).translate(0.0, half).union(&art), PLATE_T, LETTER);
        let rivets = self.plate_rivets(self.plate_tall());
        let top = if rivets.is_empty() { top } else { top.union(&rivets.translate(0.0, half, PLATE_T)) };
        (!top.is_empty()).then(|| [self.in_slot(&self.blank()), self.in_slot(&top)])
    }
    pub fn printed(&self, part: &str) -> M {
        match part {
            "nameplates" | "letters" if self.plate == "slide" => {
                let mut names = self.labels();
                if names.is_empty() { names.push(String::new()); }
                let step = self.plate_height + 4.0;
                union(&names.iter().enumerate().map(|(i, n)| {
                    let (plate, art) = self.nameplate(n);
                    if part == "letters" { art } else { plate }.translate(0.0, -(i as f64) * step, 0.0)
                }).collect::<Vec<_>>())
            }
            "bin" if self.cleat() => self.body().union(&self.fins()),
            "cleat" => self.strip(),
            "mat" => self.mat_flat(),
            "feet" => union(&(0..4).map(|i| Self::foot().translate((i % 2) as f64 * 14.0, (i / 2) as f64 * 14.0, 0.0)).collect::<Vec<_>>()),
            _ => self.placed(part),
        }
    }
    pub fn tag(&self) -> String { format!("{}x{}x{}", g6(self.wide), g6(self.deep), g6(self.height)) }
    pub fn size(&self) -> [f64; 3] { [self.w() - 2.0 * GAP, self.d() - 2.0 * GAP, self.height] }
    /// Names that had to be made smaller to fit.
    pub fn shrunk(&self) -> Vec<String> {
        if self.plate == "none" { return Vec::new(); }
        self.labels().into_iter().filter(|n| self.lettering(n).1 < 0.999).collect()
    }
    /// The smallest bin that proves the fits: print two and stack them.
    pub fn test_piece(&self) -> Bin {
        Bin { wide: 1.0, deep: 1.0, height: if self.cleat() { 40.0 } else { 30.0 }, front_height: 20.0, plate_height: self.plate_height.min(14.0), texture: "none".into(), front: "open".into(),
            rail: 1.0, mount: if self.cleat() { "cleat" } else { "none" }.into(),
            scoop: false, names: self.labels().first().cloned().unwrap_or_default(), ..self.clone() }
    }
    pub fn stl(&self, part: &str) -> Result<Vec<u8>, String> {
        self.check()?;
        let s = self.printed(part);
        if s.status().is_err() || s.is_empty() { return Err(format!("These settings make no {part}.")); }
        Ok(stl::tris(&s).stl())
    }
    pub fn zip(&self, test: bool) -> Result<Vec<u8>, String> {
        self.check()?;
        let [w, d, h] = self.size().map(g6);
        let mut t = vec![if test { "Stacking test. Print bin.stl twice and stack them.".to_string() } else { format!("Stackable bin, {w} x {d} x {h} mm ({} x {} squares of {UNIT} mm).", g6(self.wide), g6(self.deep)) },
            String::new(), "Each file is already turned the way it prints, with no supports:".into()];
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let parts = self.parts();
        for p in &parts {
            z.start_file(format!("{p}.stl"), opt).map_err(|e| e.to_string())?;
            z.write_all(&self.stl(p)?).map_err(|e| e.to_string())?;
            t.push(format!("  {:<16} {}", format!("{p}.stl"), match *p {
                "nameplates" => "face up. Slide each one down into the front until it clicks",
                "letters" => "the lettering, in its own filament: load it together with the part it belongs to, as one object",
                "mat" => "flexible filament (TPU). Lay it in the bin",
                "feet" => "flexible filament (TPU). Push the plugs into the four holes underneath",
                "cleat" => "on its back. Screw it to the wall, hook pointing up, and drop the bins on anywhere",
                _ => "upright",
            }));
        }
        t.extend([String::new(), format!("Any bin made with the same {UNIT} mm squares stacks on any other. A narrower bin"), "needs a support under its inner side: keep \"Support for smaller bins\" on for".into(),
            "the wider bin below it. Behind a sloped front, smaller bins go at the back.".into()]);
        if self.cleat() {
            t.extend([String::new(), "Before hanging: snap the thin fins out of the slot across the back of the bin with".into(),
                "pliers. They only hold up its lip while it prints. Trim any stubs flush.".into()]);
            t.extend([String::new(), format!("Hanging: the top of a bin comes {} mm above the bottom edge of its strip. Lift a bin {LIFT} mm to take it off.", g6(STRIP_DOWN)),
                "Bins go on at any position and slide along. Strips can be butted together. For rows that also stack, set the strips one bin height apart and hang the".into(),
                format!("bottom row first. Screws: {} mm, countersunk, into studs or wall anchors.", g6(self.screw - 0.2))]);
            if self.locks() { t.extend([String::new(), "Locking: slide the bin to its place, then drive a 3 x 6 mm (or #4 x 1/4 inch) countersunk screw through either".into(),
                "small hole inside the back, into the strip. One is enough. If one hole sits over a strip screw, use the other.".into(), "Not longer than that, or it reaches the wall.".into()]); }
        }
        if self.screws() { t.extend([String::new(), format!("Hanging: {} mm countersunk screws through the back, from inside the bin, into studs or wall anchors.", g6(self.screw - 0.2))]); }
        if test { t.extend([String::new(), format!("Too tight or too loose? Change Stacking gap (now {} mm), Nameplate gap (now {} mm)", g6(self.stack_gap), g6(self.plate_gap)), "and print the test again.".into()]); }
        z.start_file("README.txt", opt).map_err(|e| e.to_string())?;
        z.write_all((t.join("\r\n") + "\r\n").as_bytes()).map_err(|e| e.to_string())?;
        Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
    }
}
