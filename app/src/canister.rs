//! Round screw-top canisters, standing on z = 0 about the z axis.
//!
//! Both threads come from one tooth shape, 45 degrees on either side, so they
//! print without supports: the body upright and the lid on its top. The lid is
//! as wide as the body and closes against its shoulder.
use crate::limits::{self, Note};
use crate::model::Logo;
use crate::params::{self, P};
use crate::solid::*;
use crate::{stl, text, texture};
use crate::bins::TEXTURES;
use serde_json::json;
use std::io::Write;
use std::sync::Arc;

/// Name, title, and what the container and the lid look like.
pub const STYLES: [(&str, &str, [&str; 2]); 6] = [
    ("oil drum", "Oil drum", ["Rolled hoops round it, like a 55-gallon drum.", "Fine flutes all the way round."]),
    ("grease tin", "Grease tin", ["Heavy rims top and bottom.", "Broad flutes to grip with greasy hands."]),
    ("fuel cap", "Fuel cap", ["A stout foot and a slim rim.", "Big lugs, like an old filler cap."]),
    ("piston", "Piston", ["Ring grooves near the top.", "Straight-sided, with a fine knurl."]),
    ("deco", "Art deco", ["Stepped rims.", "Speed lines in threes, and a stepped top."]),
    ("plain", "Plain", ["Smooth and straight.", "Shallow flutes, and no lines on top."]),
];
pub const FLOOR: f64 = 2.4;
/// Lid top.
const TOP: f64 = 2.8;
/// Room above the neck when the lid is down.
const HEAD: f64 = 0.4;
/// How deep textures, grooves and lettering go. The walls are this much thicker.
const D: f64 = 0.8;
/// How far hoops and rims stand out.
const E: f64 = 1.2;
/// What is cut away round raised lettering.
const PAD: f64 = 1.2;

settings! { Can
    num {
        inside = 50.0, 25.0, 150.0; depth = 45.0, 15.0, 200.0; wall = 2.0, 1.6, 4.0; pitch = 4.0, 3.0, 6.0; turns = 2.0, 1.5, 4.0; gap = 0.35, 0.15, 0.8;
        pattern_size = 5.0, 3.0, 14.0; letters = 10.0, 4.0, 40.0; logo_size = 26.0, 8.0, 150.0;
    }
    flag { straight = false; lid_texture = false; }
    pick {
        style = "oil drum", STYLES.map(|s| s.0); lid_style = "match", ["match", "oil drum", "grease tin", "fuel cap", "piston", "deco", "plain"]; texture = "diamond", TEXTURES;
        place = "centre", ["centre", "edge"]; mark = "raised", ["raised", "engraved", "inlay"];
        font = "Sans Bold", ["Sans Bold", "Sans", "Serif Bold", "Mono Bold"];
    }
    text { words = "Screws"; words2 = ""; }
}
impl Can {
    fn tidy(&mut self) {}
    pub fn check(&self) -> Result<(), String> { Jar::new(self.clone(), None).check() }
    /// Puts right what does not work, after a change from `old`, which did.
    pub fn settle(&mut self, old: &Can) -> Option<Note> {
        let msg = self.check().err()?;
        if let Some(n) = self.one_number(old).filter(|_| old.check().is_ok()) {
            let with = |x| { let mut c = old.clone(); c.set_num(n, x); c.check() };
            let (v, text) = limits::nearest(self.num(n), old.num(n), Can::range(n), 2, if n == "turns" { " turns" } else { " mm" }, with);
            self.set_num(n, v);
            return text.map(|text| Note { name: Some(n.into()), text });
        }
        self.depth = Jar::new(self.clone(), None).shallowest().ceil();
        Some(Note { name: None, text: format!("{} “Inside depth” is now {} mm.", limits::why(&msg), g6(self.depth)) })
    }
    /// The lid's style. Styles only change the outside, so any lid fits any
    /// container of the same width, wall and thread.
    pub fn lid(&self) -> &str { if self.lid_style == "match" { &self.style } else { &self.lid_style } }
}
fn proud(style: &str) -> f64 { if matches!(style, "piston" | "plain") { 0.0 } else { E } }

/// A canister to make: its settings, and the logo's outline.
#[derive(Clone)]
pub struct Jar { pub c: Can, pub logo: Option<Arc<Logo>> }
/// What goes on the lid, and what is left for a texture.
struct Face { art: X, text_k: f64, logo_k: f64, texture_r: f64, keep: Vec<texture::Box4> }

fn turn(x: &X, n: usize) -> M { M::revolve(x, n as i32, 360.0) }
fn rect(r: f64, z0: f64, z1: f64) -> X { square(0.0, z0, r, z1 - z0) }
/// A screw: `root` and `crest` are its radii. Right-handed, and in step with
/// every other one that starts at the same height.
fn screw(root: f64, crest: f64, pitch: f64, z: f64, h: f64, n: usize) -> M {
    // Lines that wind round with the thread, four to a turn: the edges of the
    // crest and of the root. The slopes between them are 45 degrees.
    const LINES: [(f64, bool); 4] = [(0.0, true), (0.2, true), (0.5, false), (0.7, false)];
    let rows = 4 * ((h / pitch).ceil() as usize + 1);
    let at = |row: usize, i: usize| {
        let (up, out) = LINES[row % 4];
        let (r, f) = (if out { crest } else { root }, i as f64 / n as f64);
        [r * cosd(360.0 * f), r * sind(360.0 * f), z + pitch * ((row / 4) as f64 - 1.0 + up + f)]
    };
    // Once round, a line has become the one four rows up. The first column holds those too.
    let mut pts: Vec<[f64; 3]> = (0..=rows + 4).map(|k| at(k, 0)).collect();
    for i in 1..n { pts.extend((0..=rows).map(|k| at(k, i))); }
    let id = |row: usize, i: usize| if i == 0 { row } else if i == n { row + 4 } else { rows + 5 + (i - 1) * (rows + 1) + row } as u32;
    let (low, top) = (pts.len() as u32, pts.len() as u32 + 1);
    pts.extend([[0.0, 0.0, z - pitch], [0.0, 0.0, z + pitch * (rows / 4) as f64]]);
    let mut t = Vec::with_capacity(2 * n * (rows + 1) + 8);
    for i in 0..n {
        for k in 0..rows { t.extend([[id(k, i), id(k, i + 1), id(k + 1, i + 1)], [id(k, i), id(k + 1, i + 1), id(k + 1, i)]]); }
        t.extend([[low, id(0, i + 1), id(0, i)], [top, id(rows, i), id(rows, i + 1)]]);
    }
    for k in 0..4 { t.extend([[low, id(k, 0), id(k + 1, 0)], [top, id(rows - 3 + k, n), id(rows - 4 + k, n)]]); }
    mesh(&pts, &t).trim_by_plane([0.0, 0.0, 1.0], z).trim_by_plane([0.0, 0.0, -1.0], -z - h)
}

impl Jar {
    pub fn new(c: Can, logo: Option<Arc<Logo>>) -> Self { Jar { c, logo } }

    // ------------------------------------------------------------ sizes ---
    fn tooth(&self) -> f64 { 0.3 * self.c.pitch }
    fn bore(&self) -> f64 { self.c.inside / 2.0 }
    /// The bottom of the neck's thread, and the top of it.
    fn root(&self) -> f64 { self.bore() + self.c.wall }
    fn crest(&self) -> f64 { self.root() + self.tooth() }
    /// The inside of the lid, which is as wide as the body can be hollowed out.
    fn hollow(&self) -> f64 { self.crest() + self.c.gap }
    /// The plain outside of body and lid.
    pub fn outer(&self) -> f64 { self.hollow() + self.c.wall + D }
    fn neck(&self) -> f64 { self.c.turns * self.c.pitch + 1.5 }
    /// Where the lid lands.
    pub fn shoulder(&self) -> f64 { FLOOR + self.c.depth - self.neck() }
    fn lid_high(&self) -> f64 { self.neck() + HEAD + TOP }
    /// Corners to a full circle: also a multiple of 8, so that circles meet the axes.
    fn n(&self) -> usize { if self.outer() < 45.0 { 160 } else { 240 } }
    fn proud(&self) -> f64 { proud(&self.c.style) }
    fn lid_proud(&self) -> f64 { proud(self.c.lid()) }
    /// Width over everything, and height with the lid on.
    pub fn size(&self) -> [f64; 2] { [2.0 * self.lid_outline(self.n()).bounds_far().max(self.outer() + self.proud()), self.shoulder() + self.lid_high()] }
    /// What it holds, in millilitres, below the lid.
    pub fn holds(&self) -> f64 { self.cavity(self.n()).intersection(&cylinder(self.outer(), self.shoulder() + self.neck(), 64)).volume() / 1000.0 }
    fn shallowest(&self) -> f64 { self.neck() + 9.0 }
    pub fn check(&self) -> Result<(), String> {
        let low = self.shallowest();
        if self.c.depth < low - 1e-9 { return Err(format!("This is too shallow for its thread. Raise “Inside depth” to {} mm, or lower “Thread length”.", g6(low))); }
        Ok(())
    }

    // ------------------------------------------------------------- body ---
    /// A band from z0 to z1 standing out by e, sloping back at 45 degrees where asked.
    fn hoop(&self, z0: f64, z1: f64, e: f64, below: bool, above: bool) -> X {
        let r = self.outer();
        poly(&[[r - 1.0, z0], [r, z0], [r + e, z0 + if below { e } else { 0.0 }], [r + e, z1 - if above { e } else { 0.0 }], [r, z1], [r - 1.0, z1]])
    }
    /// A rolled hoop: a shallow arc, no steeper underneath than 45 degrees.
    fn roll(&self, zc: f64, e: f64) -> X {
        let (r, a) = (self.outer(), e / (1.0 - cosd(45.0)));
        let mut p = vec![[r - 1.0, zc - a * sind(45.0)]];
        p.extend((-6..=6).map(|i| 7.5 * i as f64).map(|t| [r + a * (cosd(t) - cosd(45.0)), zc + a * sind(t)]));
        p.push([r - 1.0, zc + a * sind(45.0)]);
        poly(&p)
    }
    /// The body's outside as a profile, and where on it a texture can go.
    fn skin(&self) -> (X, Vec<(f64, f64)>) {
        let (r, h) = (self.outer(), self.shoulder());
        let mut x = vec![rect(r, 0.0, h)];
        let mut cut = vec![];
        let foot = |high: f64, e: f64| self.hoop(0.0, high, e, false, true);
        let rim = |high: f64, e: f64| self.hoop(h - high, h, e, true, false);
        let free = match self.c.style.as_str() {
            "oil drum" => {
                x.extend([foot(4.0, E), rim(4.0, E)]);
                // Hoops at the thirds like the real thing. On a short one that would leave
                // no room for a texture, so there they are smaller and sit by the rims.
                let (at, e) = if h > 72.0 { (vec![h / 3.0, h * 2.0 / 3.0], E) } else if h > 24.0 { (vec![6.7, h - 6.7], 0.9) } else { (vec![], 0.0) };
                x.extend(at.iter().map(|z| self.roll(*z, e)));
                let half = e * sind(45.0) / (1.0 - cosd(45.0));
                match at[..] {
                    [] => vec![(4.0, h - 4.0)],
                    [a, b] if h > 72.0 => vec![(4.0, a - half), (a + half, b - half), (b + half, h - 4.0)],
                    _ => vec![(at[0] + half, at[1] - half)],
                }
            }
            "grease tin" => { x.extend([foot(6.0, E), rim(6.0, E)]); vec![(6.0, h - 6.0)] }
            "fuel cap" => { x.extend([foot((h * 0.3).min(12.0), E), rim(4.0, E)]); vec![((h * 0.3).min(12.0), h - 4.0)] }
            "piston" => {
                let n = if h > 30.0 { 3 } else { 1 };
                for i in 0..n {
                    let z = h - 4.0 - 4.4 * i as f64;
                    // Sloped roof, flat floor.
                    cut.push(poly(&[[r - D, z - 2.0], [r + 1.0, z - 2.0], [r + 1.0, z + D + 1.0], [r, z + D], [r - D, z]]));
                }
                vec![(2.0, h - 4.0 - 4.4 * (n - 1) as f64 - 2.0)]
            }
            "deco" => {
                x.extend([foot(3.5, E), foot(6.0, E / 2.0), rim(3.5, E), rim(6.0, E / 2.0)]);
                vec![(6.0, h - 6.0)]
            }
            _ => vec![(1.5, h - 1.5)],
        };
        let far = r + E + 1.0;
        // Edges broken: the foot for the bed, and a fine line where the lid meets.
        let all = poly(&[[0.0, 0.0], [r + self.proud() - 0.6, 0.0], [r + self.proud(), 0.6], [far, 0.6], [far, h - 0.4], [r + self.proud(), h - 0.4], [r + self.proud() - 0.4, h], [0.0, h]]);
        (X::batch_union(&x).difference(&X::batch_union(&cut)).intersection(&all), free)
    }
    fn cavity(&self, n: usize) -> M {
        let (b, h, top) = (self.bore(), self.shoulder(), self.shoulder() + self.neck());
        let mut x = rect(b, FLOOR, top + 1.0);
        // Wider below the neck, closing in at 45 degrees under it.
        let end = h - self.c.wall;
        let r = if self.c.straight { b } else { self.hollow().min(b + (end - FLOOR - 2.0).max(0.0)) };
        if r > b + 0.1 { x = x.union(&poly(&[[0.0, FLOOR], [r, FLOOR], [r, end - (r - b)], [b, end], [0.0, end]])); }
        // The corner at the bottom slopes, for wiping out.
        let c = 2.0;
        x = x.difference(&poly(&[[r - c, FLOOR - 0.01], [r + 1.0, FLOOR - 0.01], [r + 1.0, FLOOR + c + 1.0]]));
        let lip = poly(&[[0.0, top - 0.6], [b, top - 0.6], [b + 1.6, top + 1.0], [0.0, top + 1.0]]);
        turn(&x.union(&lip), n)
    }
    /// The neck, reaching a little way into the body.
    fn thread(&self) -> M {
        let (h, top, t) = (self.shoulder(), self.shoulder() + self.neck(), self.tooth());
        let (root, crest) = (self.root(), self.crest());
        // The thread fades out at the top, to start easily.
        let shape = poly(&[[0.0, h - 0.5], [crest + 1.0, h - 0.5], [crest + 1.0, top - t - 1.0], [root, top], [0.0, top]]);
        screw(root, crest, self.c.pitch, h - 0.5, self.neck() + 0.5, self.n()).intersection(&turn(&shape, self.n()))
    }
    fn pattern(&self) -> Option<P> {
        if self.c.texture == "none" { return None; }
        let mut v = params::defaults();
        for (k, x) in [("Texture", json!(self.c.texture)), ("Pattern_size", json!(self.c.pattern_size)), ("Pattern_depth", json!(D))] { v.insert(k.into(), x); }
        Some(P::new(&v))
    }
    /// V-shaped rings cut into the outside.
    fn rings(&self, z0: f64, z1: f64) -> Vec<M> {
        let (r, s) = (self.outer(), self.c.pattern_size.max(2.4));
        let n = ((z1 - z0) / s).floor() as i64;
        let x: Vec<X> = (0..n).map(|k| (z0 + z1) / 2.0 + (k as f64 - (n - 1) as f64 / 2.0) * s)
            .map(|z| poly(&[[r - D, z], [r + 0.2, z - D - 0.2], [r + 0.2, z + D + 0.2]])).collect();
        if x.is_empty() { vec![] } else { vec![turn(&X::batch_union(&x), self.n())] }
    }
    pub fn body(&self) -> M {
        let (skin, free) = self.skin();
        let mut tools = vec![self.cavity(self.n())];
        if let Some(p) = self.pattern() {
            for (i, (a, b)) in free.into_iter().map(|(a, b)| (a + 1.2, b - 1.2)).enumerate() {
                if self.c.texture == "grooves" { tools.extend(self.rings(a, b)); continue; }
                tools.extend(texture::wrapped(&p, self.outer(), b - a, i as i64 + 1).into_iter().map(|m| m.translate(0.0, 0.0, (a + b) / 2.0)));
            }
        }
        cut(turn(&skin, self.n()).union(&self.thread()), tools)
    }

    // -------------------------------------------------------------- lid ---
    /// The lid from above: round, with something to grip.
    fn lid_outline(&self, n: usize) -> X {
        let r = self.outer() + self.lid_proud();
        let around = |pitch: f64| (std::f64::consts::TAU * r / pitch).round();
        // Hollows cut into the edge, by angle, depth and radius.
        let hollows = |at: Vec<f64>, deep: f64, q: f64| {
            let c = circle(q, 48).translate(r - deep + q, 0.0);
            let all: Vec<X> = at.into_iter().map(|a| c.rotate(a)).collect();
            circle(r, n).difference(&X::batch_union(&all))
        };
        let even = |k: f64| (0..k as i64).map(|i| 360.0 * i as f64 / k).collect::<Vec<_>>();
        match self.c.lid() {
            "oil drum" => hollows(even(around(4.2)), 0.9, 1.7),
            "grease tin" => hollows(even(around(12.0)), 1.5, 6.5),
            "piston" => hollows(even(around(2.8)), 0.7, 0.9),
            "deco" => {
                let k = around(19.0);
                hollows(even(k).into_iter().flat_map(|a| [-1.0, 0.0, 1.0].map(|i| a + (i * 3.1 / r).to_degrees())).collect(), 1.1, 1.3)
            }
            "fuel cap" => {
                let k = around(34.0).max(5.0);
                let lug = square(0.0, -5.5, r + 2.6, 11.0);
                let all: Vec<X> = even(k).into_iter().map(|a| lug.rotate(a)).collect();
                // Round the lugs, and the corners between them.
                let x = grow(&miter(&circle(r, n).union(&X::batch_union(&all)), -1.4), 1.4, 32);
                grow(&miter(&x, 2.0), -2.0, 32)
            }
            _ => hollows(even(around(9.0)), 0.7, 5.0),
        }
    }
    /// Radius of the flat top, inside the grip and the bevel.
    fn flat(&self) -> f64 {
        let r = self.outer() + self.lid_proud();
        r - match self.c.lid() { "oil drum" => 0.9, "grease tin" => 1.5, "deco" => 2.6, "fuel cap" => 0.0, _ => 0.7 } - 1.0
    }
    /// Radii of the lines round the top.
    fn lines(&self) -> Vec<f64> {
        let r = self.flat() - 1.8;
        match self.c.lid() { "plain" => vec![], "piston" | "deco" => vec![r, r - 2.2], _ => vec![r] }
    }
    /// How far out lettering can go.
    fn field(&self) -> f64 { self.lines().last().map_or(self.flat() - 1.5, |r| r - 2.2) }

    /// The words that can be drawn.
    fn say(&self, t: &str) -> String { text::drawable(t, &self.c.font) }
    /// Words along a circle: letters stand on it, or hang inside it along the bottom.
    fn arc(&self, t: &str, size: f64, field: f64, bottom: bool) -> (X, f64) {
        let all = text::letters(t, &self.c.font, size, 48.0);
        let long = all.last().map_or(0.0, |l| l.1 + l.2);
        // Capitals reach the edge of the field; along the bottom, the feet do.
        let base = if bottom { field - 0.25 * size } else { field - size };
        let x: Vec<X> = all.iter().filter(|l| !l.0.is_empty()).map(|(l, at, wide)| {
            let a = ((at + wide / 2.0 - long / 2.0) / base).to_degrees();
            let g = X::from_polygons_with_fill_rule(l, FillRule::NonZero);
            if bottom { g.translate(-wide / 2.0, -base).rotate(a) } else { g.translate(-wide / 2.0, base).rotate(-a) }
        }).collect();
        (if x.is_empty() { X::empty() } else { X::batch_union(&x) }, (long / base).to_degrees())
    }
    fn face(&self) -> Face {
        let c = &self.c;
        let pad = if c.mark == "raised" { PAD } else { 0.0 };
        let field = self.field() - pad;
        let (a, b) = (self.say(&c.words), if c.place == "edge" { self.say(&c.words2) } else { String::new() });
        let mut f = Face { art: X::empty(), text_k: 1.0, logo_k: 1.0, texture_r: self.field(), keep: vec![] };
        let logo = |w: f64| self.logo.as_ref().map(|l| X::from_polygons_with_fill_rule(&l.loops, FillRule::NonZero).scale(w, w));
        let tall = self.logo.as_ref().map_or(0.0, |l| l.aspect * c.logo_size);
        let edge = c.place == "edge" && !(a.is_empty() && b.is_empty());
        let mut parts = vec![];
        let mut boxes = |w: f64, h: f64, y: f64| f.keep.push([0.0, y, w / 2.0 + pad + 1.0, h / 2.0 + pad + 1.0]);
        if edge {
            // As big as asked, unless it runs too far round or fills the lid.
            let most = if b.is_empty() { 300.0 } else { 160.0 };
            let mut size = c.letters.min(field * 0.45);
            while size > 1.5 && [(&a, false), (&b, true)].iter().any(|(t, low)| self.arc(t, size, field, *low).1 > most) { size *= 0.97; }
            f.text_k = size / c.letters;
            parts.extend([self.arc(&a, size, field, false).0, self.arc(&b, size, field, true).0]);
            f.texture_r = field - 1.3 * size - pad - 1.0;
            if let Some(l) = &self.logo {
                let k = ((f.texture_r - 0.5) / (c.logo_size / 2.0).hypot(l.aspect * c.logo_size / 2.0)).min(1.0);
                f.logo_k = k;
                parts.extend(logo(c.logo_size * k));
                boxes(c.logo_size * k, tall * k, 0.0);
            }
        } else {
            let (l, t) = text::shape(&a, &c.font, c.letters, 48.0);
            let words = X::from_polygons_with_fill_rule(&l, FillRule::NonZero).translate(-t[0] - t[2] / 2.0, -t[1] - t[3] / 2.0);
            // The logo over the words, the pair centred, then scaled to fit the circle.
            let has = [self.logo.is_some(), t[2] > 0.0];
            let gap = if has == [true, true] { 0.35 * c.letters + 1.0 } else { 0.0 };
            let (lw, high) = (if has[0] { c.logo_size } else { 0.0 }, tall + gap + t[3]);
            // Shifted to where the circle holds the most.
            let reach = |y: f64| (lw / 2.0).hypot(high / 2.0 + y).max(if has[0] { (lw / 2.0).hypot(high / 2.0 - tall + y) } else { 0.0 })
                .max(if has[1] { (t[2] / 2.0).hypot(high / 2.0 - y).max((t[2] / 2.0).hypot(high / 2.0 - t[3] - y)) } else { 0.0 });
            let y = if has == [true, true] { (-40..=40).map(|i| i as f64 / 80.0 * high).min_by(|p, q| (reach(*p) + 0.02 * p.abs()).total_cmp(&(reach(*q) + 0.02 * q.abs()))).unwrap() } else { 0.0 };
            let k = if has == [false, false] { 1.0 } else { (field / reach(y)).min(1.0) };
            (f.text_k, f.logo_k) = (k, k);
            let (ly, ty) = ((high / 2.0 - tall / 2.0 + y) * k, (-high / 2.0 + t[3] / 2.0 + y) * k);
            if has[1] { parts.push(words.scale(k, k).translate(0.0, ty)); boxes(t[2] * k, t[3] * k, ty); }
            if let Some(x) = logo(lw * k) { parts.push(x.translate(0.0, ly)); boxes(lw * k, tall * k, ly); }
        }
        parts.retain(|x| !x.is_empty());
        if !parts.is_empty() { f.art = X::batch_union(&parts); }
        f
    }
    /// What had to be made smaller to fit the lid.
    pub fn shrunk(&self) -> (bool, bool) {
        let f = self.face();
        (f.text_k < 0.995 && !(self.say(&self.c.words).is_empty() && self.say(&self.c.words2).is_empty()), f.logo_k < 0.995 && self.logo.is_some())
    }
    pub fn marked(&self) -> bool { !self.face().art.is_empty() }
    /// The thread inside a lid whose rim is at z = 0, `deep` up from it.
    fn lid_thread(&self, deep: f64) -> M {
        let (root, crest, t) = (self.root() + self.c.gap, self.crest() + self.c.gap, self.tooth());
        // Starts as far below the shoulder as the neck's, to stay in step.
        let lead = poly(&[[0.0, -1.0], [crest + 0.6 + 1.0, -1.0], [crest + 0.6 - t - 0.6, t + 0.6], [0.0, t + 0.6]]);
        screw(root, crest, self.c.pitch, -0.5, deep + 0.5, self.n()).union(&turn(&lead, self.n()))
    }
    /// The lid with its rim at z = 0, top up.
    pub fn lid(&self) -> M {
        let (h, r, n) = (self.lid_high(), self.lid_outline(self.n()).bounds_far(), self.n());
        let step = if self.c.lid() == "deco" { 1.5 } else { 0.0 };
        // Top edge at 45 degrees, since that is what stands on the bed.
        let shape = poly(&[[0.0, 0.0], [r - 0.4, 0.0], [r, 0.4], [r, h - 1.0 - step], [r - step, h - 1.0], [r - step - 1.0, h], [0.0, h]]);
        let mut tools = vec![self.lid_thread(self.neck() + HEAD)];
        let lines: Vec<X> = self.lines().iter().map(|r| poly(&[[r - 0.8, h + 0.1], [r - 0.1, h - 0.6], [r + 0.1, h - 0.6], [r + 0.8, h + 0.1]])).collect();
        if !lines.is_empty() { tools.push(turn(&X::batch_union(&lines), n)); }
        let f = self.face();
        if self.c.lid_texture { tools.extend(self.lid_pattern(&f)); }
        if !f.art.is_empty() {
            let x = if self.c.mark == "raised" { grow(&f.art, PAD, 48).difference(&f.art) } else { f.art };
            tools.push(extrude(&x, D + 0.5).translate(0.0, 0.0, h - D));
        }
        cut(extrude(&self.lid_outline(n), h).intersection(&turn(&shape, n)), tools)
    }
    fn lid_pattern(&self, f: &Face) -> Option<M> {
        let (p, r, h) = (self.pattern()?, f.texture_r, self.lid_high());
        if r < 5.0 { return None; }
        if self.c.texture == "grooves" {
            // Rings, like a record.
            let s = self.c.pattern_size.max(2.4);
            let x: Vec<X> = (1..).map(|i| r - i as f64 * s + s / 2.0).take_while(|q| *q > 1.5).map(|q| poly(&[[q, h - D], [q + D + 0.2, h + 0.2], [q - D - 0.2, h + 0.2]])).collect();
            let boxes = f.keep.iter().map(|b| M::cube(2.0 * b[2], 2.0 * b[3], 6.0, true).translate(b[0], b[1], h)).collect();
            return (!x.is_empty()).then(|| cut(turn(&X::batch_union(&x), self.n()), boxes));
        }
        let a = texture::panel(&p, true, 9, 2.0 * r, 2.0 * r, r - 0.05, 0.0, f.keep.clone());
        a.on.then(|| texture::cutter(&p, &a).translate(0.0, 0.0, h))
    }

    // ----------------------------------------------------------- output ---
    pub fn parts(&self) -> Vec<&'static str> {
        let mut p = vec!["body", "lid"];
        if self.c.mark == "inlay" && self.marked() { p.push("inlay"); }
        p
    }
    /// A part with the lid screwed down.
    pub fn placed(&self, part: &str) -> M {
        match part {
            "body" => self.body(),
            "lid" => self.lid().translate(0.0, 0.0, self.shoulder()),
            "inlay" => extrude(&self.face().art, D).translate(0.0, 0.0, self.shoulder() + self.lid_high() - D),
            // Just the thread: a ring of the body, and one of the lid.
            "test neck" => {
                let h = self.shoulder();
                let ring = cylinder(self.outer(), 2.0, self.n()).translate(0.0, 0.0, h - 2.0).union(&self.thread().trim_by_plane([0.0, 0.0, 1.0], h - 0.5));
                ring.difference(&cylinder(self.bore(), self.neck() + 9.0, self.n()).translate(0.0, 0.0, h - 4.0))
            }
            "test lid" => extrude(&self.lid_outline(self.n()), self.neck()).difference(&self.lid_thread(self.neck() + 1.0)).translate(0.0, 0.0, self.shoulder()),
            _ => M::empty(),
        }
    }
    /// The way it prints. The lid lies on its top.
    pub fn printed(&self, part: &str) -> M {
        let m = self.placed(part);
        match part {
            "lid" | "inlay" => m.translate(0.0, 0.0, -self.shoulder() - self.lid_high()).rotate(180.0, 0.0, 0.0),
            "test neck" => m.translate(0.0, 0.0, 2.0 - self.shoulder()),
            "test lid" => m.translate(0.0, 0.0, -self.shoulder()),
            _ => m,
        }
    }
    pub fn tag(&self) -> String { format!("{}x{}", g6(self.c.inside), g6(self.c.depth)) }
    pub fn stl(&self, part: &str) -> Result<Vec<u8>, String> {
        self.check()?;
        let s = self.printed(part);
        if s.status().is_err() || s.is_empty() { return Err(format!("These settings make no {part}.")); }
        Ok(stl::tris(&s).stl())
    }
    pub fn zip(&self, test: bool) -> Result<Vec<u8>, String> {
        self.check()?;
        let [w, h] = self.size().map(|x| g6((x * 10.0).round() / 10.0));
        let c = &self.c;
        let (head, parts) = if test { (format!("Thread test for a canister {} mm wide inside. Print both rings and screw them together.", g6(c.inside)), vec!["test neck", "test lid"]) }
            else { (format!("Screw-top canister, {} mm wide and {} mm deep inside; {w} mm across and {h} mm high with the lid on.", g6(c.inside), g6(c.depth)), self.parts()) };
        let mut t = vec![head, String::new(), "Each file is already turned the way it prints, with no supports:".into()];
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for p in parts {
            let name = format!("{}.stl", p.replace(' ', "_"));
            z.start_file(&name, opt).map_err(|e| e.to_string())?;
            z.write_all(&self.stl(p)?).map_err(|e| e.to_string())?;
            t.push(format!("  {name:<16} {}", match p {
                "lid" => "top down",
                "inlay" => "the lettering, in its own filament: load it together with the lid, as one object",
                "test neck" | "test lid" => "flat side down",
                _ => "upright",
            }));
        }
        t.extend([String::new(), "Layers of 0.2 mm or finer suit the thread. It should turn freely right down to the shoulder.".into(),
            "Any lid fits any container made with the same inside width, wall and thread settings.".into(),
            format!("Too tight or too loose? Change Thread gap (now {} mm) and print {} again.", g6(c.gap), if test { "the test" } else { "the lid" })]);
        z.start_file("README.txt", opt).map_err(|e| e.to_string())?;
        z.write_all((t.join("\r\n") + "\r\n").as_bytes()).map_err(|e| e.to_string())?;
        Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
    }
}
trait Far { fn bounds_far(&self) -> f64; }
impl Far for X {
    fn bounds_far(&self) -> f64 { self.to_polygons().iter().flatten().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max) }
}
