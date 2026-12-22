//! What the outside of a bin looks like. Everything is cut into walls that are
//! made thicker to allow for it, so no style changes the footprint, the inside
//! clearances or the stacking. Undersides of all details slope at 45 degrees.
use super::*;

/// (name in the settings, name on screen, what it is)
pub const STYLES: [(&str, &str, &str); 6] = [
    ("stamped", "Stamped steel", "Pressed ribs and scooped sides, like a parts-counter hopper bin."),
    ("riveted", "Riveted plate", "Bolted-up panels with straps and dome rivets."),
    ("fuel can", "Fuel can", "Rounded corners and an X pressed into every panel."),
    ("hot rod", "Hot rod", "Slanted hood louvres under a fender-line edge."),
    ("service station", "Service station", "Streamlined corners with three speed lines wrapped around."),
    ("plain", "Plain", "Flat sides and cut corners, with an optional texture."),
];
/// Nameplate designs: (name in the settings, name on screen, what it is)
pub const DESIGNS: [(&str, &str, &str); 7] = [
    ("match", "Match style", "The one that goes with the bin's style."),
    ("data plate", "Data plate", "A border scooped round four corner rivets, like an engine data plate."),
    ("badge", "Badge", "A single border with rounded corners."),
    ("double line", "Double line", "Two square borders, one thick and one thin."),
    ("stripes", "Stripes", "Racing stripes above and below the name."),
    ("rivets", "Rivets", "Four corner rivets and no border."),
    ("plain", "Plain", "Just the name."),
];
/// How deep the details go.
const D: f64 = 1.2;
const ROUND: f64 = 7.0;
/// Details stay above the stacking sockets and below the top edge.
const LOW: f64 = 5.5;
const TOP: f64 = 5.0;

/// A round-headed rivet on z = 0.
fn dome(r: f64, h: f64) -> M {
    let pts: Vec<[f64; 3]> = [(1.0, 0.0), (0.88, 0.45), (0.62, 0.8), (0.3, 1.0)].iter()
        .flat_map(|(k, z)| circle_pts(r * k, 24).into_iter().map(move |p| [p[0], p[1], z * h])).chain(circle_pts(r, 24).into_iter().map(|p| [p[0], p[1], -0.3])).collect();
    M::hull_pts(&pts)
}
fn smooth(x: &X, r: f64) -> X { grow(&miter(x, -r), r, 32) }
/// Takes `x` (across, up) out of a wall to depth `d`; z is the depth here.
pub(super) fn sink(x: &X, d: f64) -> M {
    // Starts outside the wall, so that nothing is left at the surface.
    let deep = slab(x, -1.0, d + 1.0);
    // Only where there is also a hole that much higher up: a 45 degree ceiling.
    // Half that leaning too, so that lines thinner than the depth are not undercut.
    let leaning = |by: f64| deep.transform(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -by, 1.0, 0.0, 0.0, 0.0]);
    deep.intersection(&leaning(1.0)).intersection(&leaning(0.5))
}
fn along(a: V2, b: V2, r: f64) -> X { hull2(&[circle(r, 24).translate(a[0], a[1]), circle(r, 24).translate(b[0], b[1])]) }

impl Bin {
    pub fn plain(&self) -> bool { self.style == "plain" }
    fn rounded(&self) -> bool { !matches!(self.style.as_str(), "plain" | "riveted") }
    /// Thickness of the side and back walls, with room for the details.
    pub(super) fn side(&self) -> f64 { self.wall + if self.plain() { 0.0 } else { D } }
    /// The outline from above, `less` smaller all round.
    pub(super) fn outline(&self, less: f64) -> X {
        let (a, w, d) = (GAP + less, self.w() - GAP - less, self.d() - GAP - less);
        if !self.rounded() { return octagon(a, a, w, d, CORNER - less * 0.586, CORNER - less * 0.586); }
        let r = ROUND - less;
        hull2(&[[a + r, a + r], [w - r, a + r], [a + r, d - r], [w - r, d - r]].map(|p| circle(r, 64).translate(p[0], p[1])))
    }
    /// The top edge of an open bin's side, from the low front to full height, as (y, z).
    pub(super) fn edge(&self) -> Vec<V2> {
        let (f, h, y1) = (self.front_height, self.height, self.full_from());
        let y0 = if self.deep > 1.0 { GAP + BAND + 1.5 } else { y1 };
        let n = if self.deep > 1.0 { 24 } else { 1 };
        (0..=n).map(|i| i as f64 / n as f64).map(|s| match self.style.as_str() {
            "stamped" | "fuel can" if n > 1 => [y0 + (y1 - y0) * sind(90.0 * s), f + (h - f) * (1.0 - cosd(90.0 * s))],
            "hot rod" | "service station" if n > 1 => [y0 + (y1 - y0) * s, f + (h - f) * s * s * (3.0 - 2.0 * s)],
            _ => [y0 + (y1 - y0) * s, f + (h - f) * s],
        }).collect()
    }
    /// The part of a side that details may cover, `margin` in from the sloped edge.
    fn side_area(&self, margin: f64) -> X {
        let mut p = vec![[-50.0, -50.0], [self.d() + 50.0, -50.0], [self.d() + 50.0, self.height + 50.0]];
        if self.open() {
            let e = self.edge();
            p.push([self.full_from(), self.height + 50.0]);
            p.extend(e.iter().rev());
            p.push([-50.0, self.front_height]);
        } else { p.push([-50.0, self.height + 50.0]); }
        grow(&poly(&p), -margin, 32).intersection(&self.flat(self.d()))
    }
    /// The flat of a wall this long, between the corners.
    fn flat(&self, long: f64) -> X { let c = GAP + ROUND + 0.8; square(c, LOW, long - 2.0 * c, self.height - TOP - LOW) }
    /// Details on one wall: what to take out and what to put back.
    fn wall_details(&self, x: &X, long: f64, side: bool) -> (M, M) {
        let none = M::empty;
        let Some(b) = Some(x.bounds()).filter(|_| !x.is_empty()) else { return (none(), none()) };
        let ([x0, z0], [x1, z1]) = (b.min(), b.max());
        match self.style.as_str() {
            "stamped" => {
                let panel = smooth(x, 2.0);
                let within = miter(&panel, -2.6);
                let n = ((z1 - z0 - 3.0) / 7.5).floor().max(1.0);
                let pitch = (z1 - z0) / n;
                let ribs: Vec<X> = (0..n as i64).map(|i| smooth(&within.intersection(&square(x0, z0 + (i as f64 + 0.5) * pitch - 1.7, x1 - x0, 3.4)), 1.5)).filter(|r| !r.is_empty()).collect();
                (sink(&panel.difference(&X::batch_union(&ribs)), D), none())
            }
            "fuel can" => {
                // Square to the full height, so that every X is whole.
                let from = if side && self.open() { self.full_from().max(x0) } else { x0 };
                let n = ((x1 - from) / ((z1 - z0) * 1.5)).round().max(1.0);
                let step = (x1 - from + 3.0) / n;
                let all: Vec<X> = (0..n as i64).map(|i| {
                    let a = from + i as f64 * step;
                    let panel = smooth(&square(a, z0, step - 3.0, z1 - z0), 3.0);
                    let (l, r) = (a + 2.0, a + step - 5.0);
                    panel.difference(&along([l, z0 + 2.0], [r, z1 - 2.0], 2.1)).difference(&along([l, z1 - 2.0], [r, z0 + 2.0], 2.1))
                }).collect();
                (sink(&X::batch_union(&all), D), none())
            }
            "riveted" => {
                let n = (long / UNIT / 1.5).ceil().max(1.0);
                let step = (x1 - x0 - 6.0) / n;
                let field = miter(x, -6.0);
                let posts: Vec<X> = (1..n as i64).map(|i| square(x0 + 3.0 + i as f64 * step - 3.0, z0, 6.0, z1 - z0)).collect();
                let panels = if posts.is_empty() { field } else { field.difference(&X::batch_union(&posts)) };
                // Rivets down the middle of every strap.
                let mut at: Vec<V2> = Vec::new();
                let mut add = |p: V2| if at.iter().all(|q| (q[0] - p[0]).hypot(q[1] - p[1]) > 5.0) { at.push(p) };
                for l in miter(x, -3.0).simplify(0.01).to_polygons() {
                    for p in &l { add(*p); }
                    for (i, p) in l.iter().enumerate() {
                        let q = l[(i + 1) % l.len()];
                        let k = ((q[0] - p[0]).hypot(q[1] - p[1]) / 9.0).round().max(1.0);
                        for j in 1..k as i64 { let s = j as f64 / k; add([p[0] + (q[0] - p[0]) * s, p[1] + (q[1] - p[1]) * s]); }
                    }
                }
                for i in 1..n as i64 { let k = ((z1 - z0 - 6.0) / 9.0).round().max(1.0); for j in 1..k as i64 { add([x0 + 3.0 + i as f64 * step, z0 + 3.0 + (z1 - z0 - 6.0) * j as f64 / k]); } }
                let rivet = dome(1.7, 0.6).mirror([0.0, 0.0, 1.0]);
                (sink(x, 0.6).union(&sink(&panels, D)), union(&at.iter().map(|p| rivet.translate(p[0], p[1], 0.6)).collect::<Vec<_>>()))
            }
            "hot rod" => {
                let (w, gap, lean) = (4.6, 2.4, 0.22);
                let mut out = Vec::new();
                let (mut a, mut tallest) = (x0 + 1.0, 0.0f64);
                // They get taller along the edge; one that no longer fits at the back is left out.
                while a + w < x1 - 1.0 {
                    // As tall as fits here, following the edge.
                    let mut top = z1 - 1.0;
                    while top > (z0 + 8.0).max(tallest - 0.1) {
                        let s = (top - z0 - 1.0) * lean;
                        let q = poly(&[[a, z0 + 1.0], [a + w, z0 + 1.0], [a + w + s, top], [a + s, top]]);
                        if q.difference(x).area() < 1e-6 {
                            let deep = |z: f64| [a + w - 0.35 + (z - z0 - 1.0) * lean, z, D];
                            let mut pts: Vec<[f64; 3]> = q.to_polygons()[0].iter().flat_map(|p| [[p[0], p[1], 0.0], [p[0], p[1], -1.0]]).collect();
                            pts.extend([deep(z0 + 2.2), deep(top - D - 0.6)]);
                            out.push(M::hull_pts(&pts));
                            tallest = top;
                            break;
                        }
                        top -= 0.5;
                    }
                    a += w + gap;
                }
                (union(&out), none())
            }
            _ => (none(), none()),
        }
    }
    /// All the details on the outside: what to take out, then what to put back.
    pub(super) fn details(&self) -> (Vec<M>, Vec<M>) {
        if self.plain() { return (self.patterns(), Vec::new()); }
        if self.style == "service station" { return (self.speed_lines(), Vec::new()); }
        let (w, d) = (self.w(), self.d());
        let (mut cuts, mut adds) = (Vec::new(), Vec::new());
        let side = self.wall_details(&self.side_area(if self.style == "riveted" { 2.0 } else { 3.2 }), d, true);
        let back = self.wall_details(&self.flat(w), w, false);
        for (i, list) in [&mut cuts, &mut adds].into_iter().enumerate() {
            let (s, b) = if i == 0 { (&side.0, &back.0) } else { (&side.1, &back.1) };
            if s.is_empty() && b.is_empty() { continue; }
            // (across, up, depth) to (y, z, x) on the left, and to (x, z, -y) at the back.
            let left = s.rotate(90.0, 0.0, 90.0).translate(GAP, 0.0, 0.0);
            list.push(left.translate(-w / 2.0, 0.0, 0.0).mirror([1.0, 0.0, 0.0]).translate(w / 2.0, 0.0, 0.0));
            list.push(left);
            // Nothing shows on a back that is against a wall.
            if !self.mounted() { list.push(b.rotate(90.0, 0.0, 0.0).translate(0.0, d - GAP, 0.0)); }
        }
        (cuts, adds)
    }
    fn speed_lines(&self) -> Vec<M> {
        let big = square(-9.0, -9.0, self.w() + 18.0, self.d() + 18.0);
        let to = if self.mounted() { self.d() - self.back() - 1.0 } else { self.d() + 9.0 };
        let ring = |z: f64, h: f64, from: f64| {
            let (inner, outer) = (self.outline(D), self.outline(0.0));
            let core = slab(&inner, z - 0.1, h - D + 0.1 + EPS).union(&hull(&[slab(&inner, z + h - D, EPS), slab(&outer, z + h, EPS)]));
            slab(&big, z, h).difference(&core).intersection(&slab(&square(-9.0, from, self.w() + 18.0, to - from), 0.0, self.height))
        };
        let mid = (LOW + self.height - TOP) / 2.0;
        // The top one starts at the front; each one below starts further back.
        let start = GAP + ROUND + 2.0;
        let mut out: Vec<M> = [1.0, 0.0, -1.0].iter().enumerate().map(|(i, k)| ring(mid + k * 5.2 - 1.5, 3.0, start + i as f64 * 5.0)).collect();
        // A chin line below the nameplate, all the way round.
        if self.plate == "none" || self.plate_z() >= LOW + 2.2 { out.push(ring(LOW - 0.4, 2.2, -9.0)); }
        out
    }
    /// The nameplate's design, once "match" is worked out.
    pub(super) fn design(&self) -> &str {
        match (self.plate_design.as_str(), self.style.as_str()) {
            ("match", "plain") => "plain",
            ("match", "service station" | "hot rod") => "badge",
            ("match", _) => "data plate",
            (d, _) => d,
        }
    }
    /// Too low for a second line and a readable name.
    fn low_plate(&self) -> bool { self.plate_height < 12.0 }
    /// The lines on a nameplate `h` high, about its middle.
    pub(super) fn trim(&self, h: f64) -> X {
        let (a, b) = (self.plate_half() - 0.6, h / 2.0 - 0.6);
        let sharp = |i: f64| square_c(2.0 * (a - i), 2.0 * (b - i));
        let ring = |f: &dyn Fn(f64) -> X, from: f64, to: f64| f(from).difference(&f(to));
        match self.design() {
            "badge" => ring(&|i| smooth(&sharp(i), (2.6 - i).max(0.3)), 0.0, 0.7),
            "data plate" => ring(&|i| {
                // Corners scooped out round the rivets.
                let c = circle(3.0 + i, 32);
                let corners: Vec<X> = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].iter().map(|(p, q)| c.translate(p * a, q * b)).collect();
                sharp(i).difference(&X::batch_union(&corners))
            }, 0.0, 0.7),
            "double line" | "stripes" if self.low_plate() => {
                let one = ring(&sharp, 0.0, 0.8);
                if self.design() == "stripes" { one.intersection(&X::batch_union(&[1.0, -1.0].map(|k| square_c(2.0 * a, 0.8).translate(0.0, k * (b - 0.4))))) } else { one }
            }
            "double line" => ring(&sharp, 0.0, 0.8).union(&ring(&sharp, 1.7, 2.2)),
            "stripes" => {
                let bars: Vec<X> = [1.0, -1.0].iter().flat_map(|k| [square_c(2.0 * a, 0.9).translate(0.0, k * (b - 0.45)), square_c(2.0 * a, 0.5).translate(0.0, k * (b - 1.75))]).collect();
                X::batch_union(&bars)
            }
            _ => X::empty(),
        }
    }
    /// Lettering keeps this far, in all, from a nameplate's (sides, top and bottom); any one will do.
    pub(super) fn margins(&self) -> &'static [(f64, f64)] {
        match self.design() {
            "plain" => &[(3.0, 2.6)],
            "badge" => &[(5.0, 4.4)],
            "double line" | "stripes" if self.low_plate() => &[(5.0, 4.2)],
            "double line" => &[(7.2, 6.8)],
            "stripes" => &[(3.0, 6.6)],
            // Low lettering can run between the rivets; tall lettering stops short of them.
            _ => &[(10.0, 4.4), (5.0, 8.6)],
        }
    }
    /// Where a nameplate `h` high has rivets, about its middle.
    fn rivets_at(&self, h: f64) -> Vec<V2> {
        if !matches!(self.design(), "data plate" | "rivets") { return Vec::new(); }
        let (a, b) = (self.plate_half() - 1.8, h / 2.0 - 1.7);
        vec![[a, b], [a, -b], [-a, b], [-a, -b]]
    }
    /// The rivets, standing on z = 0, and as flat discs for engraving.
    pub(super) fn plate_rivets(&self, h: f64) -> M {
        let r = dome(1.15, LETTER);
        union(&self.rivets_at(h).iter().map(|p| r.translate(p[0], p[1], 0.0)).collect::<Vec<_>>())
    }
    pub(super) fn plate_dots(&self, h: f64) -> X {
        let all: Vec<X> = self.rivets_at(h).iter().map(|p| circle(1.0, 24).translate(p[0], p[1])).collect();
        if all.is_empty() { X::empty() } else { X::batch_union(&all) }
    }
}
