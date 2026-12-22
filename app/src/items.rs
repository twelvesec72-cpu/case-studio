//! Ready-made pockets for common things, laid out automatically, and the
//! smallest case that holds them.
use crate::params::{Pocket, P};
use std::f64::consts::SQRT_2;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// a: diameter, b: length
    Cell,
    /// a: diameter, b: thickness
    Coin,
    /// a: width, b: height, t: thickness, as it stands in a slot
    Card,
}
pub struct Thing {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    a: f64,
    b: f64,
    t: f64,
}
const fn cell(id: &'static str, name: &'static str, a: f64, b: f64) -> Thing {
    Thing { id, name, kind: Kind::Cell, a, b, t: 0.0 }
}
const fn coin(id: &'static str, name: &'static str, a: f64, b: f64) -> Thing {
    Thing { id, name, kind: Kind::Coin, a, b, t: 0.0 }
}
const fn card(id: &'static str, name: &'static str, a: f64, b: f64, t: f64) -> Thing {
    Thing { id, name, kind: Kind::Card, a, b, t }
}
/// Sizes in mm.
pub static GROUPS: &[(&str, &[Thing])] = &[
    ("Batteries", &[
        cell("aaaa", "AAAA battery", 8.3, 42.5), cell("aaa", "AAA battery", 10.5, 44.5), cell("aa", "AA battery", 14.5, 50.5),
        cell("c", "C battery", 26.2, 50.0), cell("d", "D battery", 34.2, 61.5), card("9v", "9V battery", 26.5, 48.5, 17.5),
        cell("cr123a", "CR123A", 17.0, 34.5), cell("cr2", "CR2", 15.6, 27.0), cell("a23", "A23 (12V)", 10.3, 28.5), cell("a27", "A27 (12V)", 8.0, 28.2)]),
    ("Rechargeable cells", &[
        cell("14500", "14500", 14.0, 50.0), cell("16340", "16340", 16.0, 34.0), cell("18350", "18350", 18.0, 35.0),
        cell("18650", "18650", 18.0, 65.0), cell("21700", "21700", 21.0, 70.0), cell("26650", "26650", 26.0, 65.0)]),
    ("Coin cells", &[
        coin("lr41", "LR41", 7.9, 3.6), coin("lr44", "LR44", 11.6, 5.4), coin("sr626", "SR626", 6.8, 2.6),
        coin("cr1616", "CR1616", 16.0, 1.6), coin("cr1620", "CR1620", 16.0, 2.0), coin("cr2016", "CR2016", 20.0, 1.6),
        coin("cr2025", "CR2025", 20.0, 2.5), coin("cr2032", "CR2032", 20.0, 3.2), coin("cr2450", "CR2450", 24.5, 5.0)]),
    ("Memory cards", &[
        card("sd", "SD card", 24.0, 32.0, 2.1), card("microsd", "microSD card", 11.0, 15.0, 1.0), card("minisd", "miniSD card", 20.0, 21.5, 1.4),
        card("cf1", "CompactFlash Type I", 43.0, 36.0, 3.3), card("cf2", "CompactFlash Type II", 43.0, 36.0, 5.5),
        card("cfea", "CFexpress Type A", 20.0, 28.0, 2.8), card("cfeb", "CFexpress Type B / XQD", 29.8, 38.5, 3.8),
        card("ms", "Memory Stick", 21.5, 50.0, 2.8), card("msduo", "Memory Stick Duo", 20.0, 31.0, 1.6)]),
    ("Handheld games", &[
        card("switch", "Switch / Switch 2 game", 21.0, 31.0, 3.0), card("ds", "DS game", 33.0, 35.0, 3.8), card("3ds", "3DS game", 35.0, 35.0, 3.8),
        card("gb", "Game Boy / Color game", 57.0, 65.5, 9.0), card("gba", "Game Boy Advance game", 57.0, 35.0, 7.5)]),
];
pub fn thing(id: &str) -> Option<&'static Thing> {
    GROUPS.iter().flat_map(|g| g.1).find(|t| t.id == id)
}
impl Thing {
    /// What its two ways of sitting are called: up, then flat.
    pub fn ways(&self) -> [&'static str; 2] {
        match self.kind {
            Kind::Cell => ["Standing", "Lying"],
            Kind::Coin => ["On edge", "Flat"],
            Kind::Card => ["Upright", "Flat"],
        }
    }
}

/// So many of a thing, sitting one way.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub n: usize,
    pub up: bool,
}
impl Item {
    pub fn thing(&self) -> &'static Thing {
        thing(&self.id).expect("items are checked when they are added")
    }
}

const FLOOR: f64 = 1.2; // least plastic under a pocket
const WALL: f64 = 1.6; // and between two
const MAX_POCKETS: usize = 200;
type Box4 = [f64; 4]; // x0, y0, x1, y1

struct Space { ih: f64, above: f64, line: f64 }
/// The insert and the room above it.
fn space(p: &P) -> Space {
    let room = p.Inner_height - (p.Lid_height - p.Lid_top_thickness) - p.Lip_height - 0.5;
    let ih = if p.Insert_height > 0.0 { p.Insert_height.min(room) } else { room };
    Space { ih, above: p.Inner_height - 0.5 - ih, line: p.Inner_height - (p.Lid_height - p.Lid_top_thickness) - ih }
}

/// One item's pocket: its footprint, and the cuts in it measured from the
/// footprint's centre. Every item stands proud of the insert so it can be
/// gripped, or gets a scoop beside it.
#[derive(Clone, Debug)]
pub struct Shape {
    pub ok: bool,
    w: f64,
    d: f64,
    extra: f64,
    pub cuts: Vec<Pocket>,
    pub proud: f64,
}
pub fn shape(it: &Thing, up: bool, gap: f64, p: &P) -> Shape {
    let (a, b, t, g) = (it.a, it.b, it.t, gap);
    let s = space(p);
    let most = s.ih - FLOOR;
    let (w, d, tall, want, circle, mut scoop, mut extra) = if up {
        let tall = if it.kind == Kind::Coin { a } else { b };
        let w = a + 2.0 * g;
        let d = match it.kind { Kind::Cell => w, Kind::Coin => b + 2.0 * g, Kind::Card => t + 2.0 * g };
        (w, d, tall, tall * if it.kind == Kind::Coin { 0.6 } else { 2.0 / 3.0 }, it.kind == Kind::Cell, 0.0, 0.0)
    } else {
        let tall = match it.kind { Kind::Cell => a, Kind::Coin => b, Kind::Card => t };
        let circle = it.kind == Kind::Coin;
        let w = if circle { a } else { b } + 2.0 * g;
        let thin = it.kind != Kind::Cell && tall < 6.0;
        (w, if circle { w } else { a + 2.0 * g }, tall, if thin { tall + 0.3 } else { tall * 0.6 }, circle, if thin { (0.7 * w).min(16.0) } else { 0.0 }, 0.0)
    };
    if up && !circle { extra = 1.0; } // room for a fingertip between slots
    if scoop < 0.0 { scoop = 0.0; }
    // Sunk further where it would otherwise hit the lid.
    let cut = want.max(tall - s.above).min(most);
    let ok = cut >= want.min(tall / 3.0) && tall - cut <= s.above + 1e-6;
    let r = (w.min(d) / 4.0).min(1.0);
    let mut cuts = vec![Pocket { circle, v: [0.0, scoop / 4.0, w, d, cut, r] }];
    // The scoop bites into the front edge, a hair inside it: centred on the edge,
    // its corners all but meet the pocket's and leave slivers in the STL.
    if scoop > 0.0 {
        cuts.push(Pocket { circle: true, v: [0.0, scoop / 4.0 - d / 2.0 + 0.033 * scoop, scoop, scoop, (cut + 1.5).min(most), 0.0] });
    }
    Shape { ok, w, d: d + scoop / 2.0, extra, cuts, proud: (tall - cut).max(0.0) }
}
/// The inside height that would let it sit this way, if any would.
pub fn height_needed(it: &Thing, up: bool, gap: f64, p: &P) -> Option<f64> {
    let mut p = p.clone();
    (p.Inner_height.ceil() as i64..=250).map(|h| h as f64).find(|&h| {
        p.Inner_height = h;
        shape(it, up, gap, &p).ok
    })
}

fn hits(a: &Box4, b: &Box4) -> bool {
    a[0] < b[2] - 1e-6 && b[0] < a[2] - 1e-6 && a[1] < b[3] - 1e-6 && b[1] < a[3] - 1e-6
}
/// Cuts a box out of the list of (overlapping) free rectangles.
fn carve(free: &[Box4], b: &Box4) -> Vec<Box4> {
    let mut next: Vec<Box4> = Vec::with_capacity(free.len() + 4);
    for f in free {
        if !hits(f, b) { next.push(*f); continue; }
        if b[0] > f[0] { next.push([f[0], f[1], b[0], f[3]]); }
        if b[2] < f[2] { next.push([b[2], f[1], f[2], f[3]]); }
        if b[1] > f[1] { next.push([f[0], f[1], f[2], b[1]]); }
        if b[3] < f[3] { next.push([f[0], b[3], f[2], f[3]]); }
    }
    let keep = |i: usize| {
        let f = &next[i];
        !next.iter().enumerate().any(|(j, o)| j != i && o[0] <= f[0] && o[1] <= f[1] && o[2] >= f[2] && o[3] >= f[3] && (j < i || o != f))
    };
    (0..next.len()).filter(|&i| keep(i)).map(|i| next[i]).collect()
}

#[derive(Clone)]
struct Job { i: usize, n: usize, s: std::rc::Rc<Shape>, front: f64 }
#[derive(Clone)]
struct Put { i: usize, turn: bool, at: Box4 }

/// A finished layout: the pockets to cut, how many of each item found a place,
/// and how many that is in all.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Layout {
    pub pockets: Vec<Pocket>,
    pub counts: Vec<usize>,
    pub units: usize,
}

struct Floor { area: Box4, blocks: Vec<Box4>, start: Vec<Box4>, jobs: Vec<Job>, room: usize }
impl Floor {
    fn new(p: &P, items: &[Item], gap: f64) -> Self {
        let half = WALL / 2.0;
        let (w, d) = (p.Inner_width / 2.0, p.Inner_depth / 2.0);
        let line = space(p).line;
        // Clear of the insert's own edge and rounded corners, and of the lid's lip.
        let r = (p.Corner_radius - p.Wall - p.Insert_clearance).max(0.0);
        let corner = p.Insert_clearance + r - (r - WALL).max(0.0) / SQRT_2;
        let inset = (p.Insert_clearance + WALL).max(corner).max(p.Rim_gap + p.Lip_thickness + 0.6);
        let area = [-w + inset - half, -d + inset - half, w - inset + half, d - inset + half];
        let mut blocks: Vec<Box4> = p.Pockets.iter().map(|k| {
            let (x, y) = (k.v[0], k.v[1]);
            let (a, b) = (k.v[2] / 2.0 + half, if k.circle { k.v[2] } else { k.v[3] } / 2.0 + half);
            [x - a, y - b, x + a, y + b]
        }).collect();
        if p.Insert_finger_notches {
            for s in [-1.0, 1.0] { blocks.push([s * w - 9.0 - half, -9.0 - half, s * w + 9.0 + half, 9.0 + half]); }
        }
        let start = if area[2] > area[0] && area[3] > area[1] { blocks.iter().fold(vec![area], |f, b| carve(&f, b)) } else { vec![] };
        let jobs = items.iter().enumerate().map(|(i, it)| {
            let s = shape(it.thing(), it.up, gap, p);
            // A hinged lid's front lip swings inwards as it comes down past a tall item.
            let over = (s.proud - line).max(0.0);
            let swing = if p.Lid_style == "press-fit" { 0.0 } else { over * over / (2.0 * p.Inner_depth) };
            Job { i, n: if s.ok { it.n } else { 0 }, s: s.into(), front: area[1] + swing }
        }).collect();
        Floor { area, blocks, start, jobs, room: MAX_POCKETS.saturating_sub(p.Pockets.len()) }
    }
    fn run(free: &[Box4], job: &Job, turn: bool, n: usize, room: usize) -> (Vec<Put>, Vec<Box4>) {
        let s = &job.s;
        let w = if turn { s.d + s.extra } else { s.w } + WALL;
        let d = if turn { s.w } else { s.d + s.extra } + WALL;
        let (mut out, mut free) = (Vec::new(), free.to_vec());
        while out.len() < n && (out.len() + 1) * s.cuts.len() <= room {
            let mut best: Option<Box4> = None; // furthest back, then furthest left
            for f in &free {
                if f[2] - f[0] >= w - 1e-6 && f[3] - f[1].max(job.front) >= d - 1e-6
                    && best.is_none_or(|b| f[3] > b[3] + 1e-6 || (f[3] > b[3] - 1e-6 && f[0] < b[0])) { best = Some(*f); }
            }
            let Some(b) = best else { break };
            let at = [b[0], b[3] - d, b[0] + w, b[3]];
            out.push(Put { i: job.i, turn, at });
            free = carve(&free, &at);
        }
        (out, free)
    }
    fn attempt(&self, order: &[&Job], turns: usize) -> Vec<Put> {
        let (mut free, mut left, mut placed) = (self.start.clone(), self.room, Vec::new());
        for job in order {
            let way = job.i < 32 && turns >> job.i & 1 == 1;
            let each = job.s.cuts.len();
            let mut pick: Option<(Vec<Put>, Vec<Box4>)> = None;
            for turn in [way, !way] {
                // Each way round, then fill the gaps the other way.
                let (mut a, f) = Self::run(&free, job, turn, job.n, left);
                let (b, f) = Self::run(&f, job, !turn, job.n - a.len(), left - a.len() * each);
                a.extend(b);
                if pick.as_ref().is_none_or(|p| a.len() > p.0.len()) { pick = Some((a, f)); }
            }
            let (out, f) = pick.unwrap();
            left -= out.len() * each;
            placed.extend(out);
            free = f;
        }
        placed
    }
    fn tally(&self, placed: &[Put]) -> Vec<usize> {
        self.jobs.iter().map(|j| placed.iter().filter(|p| p.i == j.i).count()).collect()
    }
    /// Tries the items in the order given, then biggest and smallest first, each
    /// with every mix of directions, and keeps the one that serves them all best.
    fn best(&self, jobs: &[Job]) -> Vec<Put> {
        let wanted: usize = jobs.iter().map(|j| j.n).sum();
        let size = |j: &Job| j.s.w * j.s.d;
        let given: Vec<&Job> = jobs.iter().collect();
        let (mut big, mut small) = (given.clone(), given.clone());
        big.sort_by(|a, b| size(b).total_cmp(&size(a)));
        small.sort_by(|a, b| size(a).total_cmp(&size(b)));
        let (mut top, mut most) = (Vec::new(), -1.0);
        for order in [given, big, small] {
            for turns in 0..1 << jobs.len().min(4) {
                let got = self.attempt(&order, turns);
                let score: f64 = self.tally(&got).iter().fold(0.0, |s, &n| s + (n as f64).ln_1p());
                let all = got.len() == wanted;
                if score > most + 1e-9 { most = score; top = got.clone(); }
                if all { return got; }
            }
        }
        top
    }
    /// Does every item find a place?
    fn all_fit(&self) -> bool {
        let room = (self.area[2] - self.area[0]) * (self.area[3] - self.area[1]);
        !self.jobs.iter().any(|j| !j.s.ok) && !self.start.is_empty()
            && self.jobs.iter().map(|j| j.n as f64 * (j.s.w + WALL) * (j.s.d + j.s.extra + WALL)).sum::<f64>() <= room
            && self.best(&self.jobs).len() == self.jobs.iter().map(|j| j.n).sum::<usize>()
    }
}

fn round2(x: f64) -> f64 {
    (x * 100.0 + 0.5).floor() / 100.0
}
/// Lays the items out. `limit` caps the time spent squeezing in the last few.
pub fn layout(p: &P, items: &[Item], gap: f64, limit: Option<Duration>) -> Layout {
    if items.is_empty() {
        return Layout::default();
    }
    let f = Floor::new(p, items, gap);
    let mut placed = f.best(&f.jobs);
    // Where some were left out, see if one more squeezes in without losing any.
    let began = Instant::now();
    let mut again = f.jobs.len() > 1;
    while again {
        again = false;
        let have = f.tally(&placed);
        for short in 0..f.jobs.len() {
            if have[short] >= f.jobs[short].n || limit.is_some_and(|l| began.elapsed() > l) { continue; }
            let jobs: Vec<Job> = f.jobs.iter().enumerate().map(|(k, j)| Job { n: have[k] + (k == short) as usize, ..j.clone() }).collect();
            let got = f.best(&jobs);
            if got.len() > placed.len() { placed = got; again = true; break; }
        }
    }
    // Centre the whole arrangement where nothing is in the way.
    if !placed.is_empty() {
        let (lo, hi) = (|k: usize| placed.iter().map(|p| p.at[k]).fold(f64::MAX, f64::min), |k: usize| placed.iter().map(|p| p.at[k]).fold(f64::MIN, f64::max));
        let (dx, dy) = (-(lo(0) + hi(2)) / 2.0, -(lo(1) + hi(3)) / 2.0);
        for (x, y) in [(dx, dy), (dx, 0.0), (0.0, dy)] {
            let moved: Vec<Box4> = placed.iter().map(|p| [p.at[0] + x, p.at[1] + y, p.at[2] + x, p.at[3] + y]).collect();
            if moved.iter().zip(&placed).all(|(b, p)| b[0] >= f.area[0] - 1e-6 && b[2] <= f.area[2] + 1e-6 && b[3] <= f.area[3] + 1e-6
                && b[1] >= f.jobs[p.i].front - 1e-6 && !f.blocks.iter().any(|o| hits(o, b))) {
                for (p, b) in placed.iter_mut().zip(moved) { p.at = b; }
                break;
            }
        }
    }
    let mut out = Layout { counts: vec![0; items.len()], units: placed.len(), pockets: Vec::new() };
    for q in &placed {
        out.counts[q.i] += 1;
        let (cx, cy) = ((q.at[0] + q.at[2]) / 2.0, (q.at[1] + q.at[3]) / 2.0);
        for c in &f.jobs[q.i].s.cuts {
            let [x, y, w, d, cut, r] = c.v;
            let (x, y) = if q.turn { (cx - y, cy + x) } else { (cx + x, cy + y) };
            let v = if c.circle { [x, y, w, 0.0, cut, 0.0] } else if q.turn { [x, y, d, w, cut, r] } else { [x, y, w, d, cut, r] };
            out.pockets.push(Pocket { circle: c.circle, v: v.map(round2) });
        }
    }
    out
}

/// Inside width, depth and height, and the lid's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size { pub w: f64, pub d: f64, pub h: f64, pub lid: f64 }

/// The smallest case that holds every item, leaving room for hinge and latch.
pub fn fit_case(p: &P, items: &[Item], gap: f64, limit: Option<Duration>) -> Option<Size> {
    let press = p.Lid_style == "press-fit";
    let (hinged, latch) = (!press, p.Include_latch && !press);
    let stub = p.Knuckle_radius + p.Swing_gap;
    let web = p.Knuckle_radius * SQRT_2 + stub;
    let shapes = |u: &P| items.iter().map(|it| shape(it.thing(), it.up, gap, u)).collect::<Vec<_>>();

    // Height first: it does not depend on the footprint. A lower lid leaves less
    // empty space over the items, so try those too, but never raise it.
    let lowest = (p.Lid_top_thickness + p.Rim_gap + p.Lip_thickness + 1.0).max(14.0).max(if hinged { web + p.Edge_chamfer + 0.5 } else { 0.0 });
    let base = (p.Floor_thickness + p.Lip_height + 2.0).max(if hinged { web + 1.0 } else { 0.0 })
        .max(if latch { p.Latch_drop + 3.5 * SQRT_2 + stub + 1.0 } else { 0.0 });
    let tall_enough = |u: &P| {
        let ih = space(u).ih;
        u.Floor_thickness + u.Inner_height - (u.Lid_height - u.Lid_top_thickness) >= base
            && shapes(u).iter().zip(items).all(|(s, it)| {
                let cut = s.cuts[0].v[4];
                s.ok && (it.thing().kind == Kind::Coin || cut >= ((cut + s.proud) / 2.0).min(ih)) // held by at least half
            }) && u.Pockets.iter().all(|k| k.v[4] <= ih - FLOOR)
    };
    let mut u: Option<P> = None;
    let mut lid = p.Lid_height;
    while lid == p.Lid_height || lid >= lowest {
        let top = u.as_ref().map_or(250, |u| u.Inner_height as i64 - 1);
        for h in 20..=top {
            let mut t = p.clone();
            (t.Lid_height, t.Inner_height) = (lid, h as f64);
            if tall_enough(&t) { u = Some(t); break; }
        }
        lid -= 0.5;
    }
    let u = u?;

    let (hinge, bar) = (p.Hinge_screw_length + p.Head_depth, p.Latch_screw_length + p.Head_depth + 2.0);
    let wide_enough = |w: f64| {
        let wo = w + 2.0 * p.Wall;
        let flat = wo - 2.0 * p.Corner_radius;
        let nh = if !hinged { 0.0 } else if p.Hinge_count > 0.0 { p.Hinge_count } else if flat >= 2.0 * hinge + 40.0 { 2.0 } else { 1.0 };
        let nl = if !latch { 0.0 } else if p.Latch_count > 0.0 { p.Latch_count } else if wo >= 170.0 { 2.0 } else { 1.0 };
        flat >= (nh * hinge + (nh - 1.0) * 4.0).max(nl * bar).max(1.0)
    };
    let reach = |k: usize| 2.0 * p.Pockets.iter().map(|q|
        q.v[k].abs() + if q.circle || k == 0 { q.v[2] } else { q.v[3] } / 2.0 + p.Insert_clearance + WALL).fold(0.0, f64::max);
    let min_w = reach(0).max(30.0).ceil() as i64;
    let min_d = reach(1).max(30.0).max(2.0 * p.Corner_radius - 2.0 * p.Wall + 1.0).ceil() as i64;
    let fits = |w: i64, d: i64| {
        let mut t = u.clone();
        (t.Inner_width, t.Inner_depth) = (w as f64, d as f64);
        Floor::new(&t, items, gap).all_fit()
    };
    // Smallest outside footprint, hinge and latch included, leaning towards an
    // ordinary box shape over a long thin one.
    let cost = |w: i64, d: i64| {
        let (w, d) = (w as f64, d as f64);
        (w + 2.0 * p.Wall) * (d + 2.0 * p.Wall + if latch { 4.0 } else if hinged { 2.0 } else { 0.0 } * p.Knuckle_radius)
            * (1.0 + 0.15 * (w / (1.4 * d)).ln().abs())
    };
    let area: f64 = shapes(&u).iter().zip(items).map(|(s, it)| it.n as f64 * (s.w + WALL) * (s.d + s.extra + WALL)).sum();
    let guess = (1.4 * area).sqrt();
    let mut widths: Vec<i64> = (min_w..=300).filter(|&w| wide_enough(w as f64)).collect();
    widths.sort_by(|a, b| (*a as f64 - guess).abs().total_cmp(&(*b as f64 - guess).abs()));
    let (mut top, mut least) = (None, f64::INFINITY);
    let began = Instant::now();
    for w in widths {
        if top.is_some() && limit.is_some_and(|l| began.elapsed() > l) { break; }
        let from = min_d.max((area / w as f64).floor() as i64);
        // The deepest that would still win.
        let Some(mut good) = (from..=300).rev().find(|&d| cost(w, d) < least) else { continue };
        if !fits(w, good) { continue; }
        let mut bad = from - 1;
        while good - bad > 1 {
            let mid = (good + bad) >> 1;
            if cost(w, mid) < least && fits(w, mid) { good = mid } else { bad = mid }
        }
        top = Some((w, good));
        least = cost(w, good);
    }
    top.map(|(w, d)| Size { w: w as f64, d: d as f64, h: u.Inner_height, lid: u.Lid_height })
}

