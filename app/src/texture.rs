//! Surface patterns: which cells go on a panel, and the solid that cuts them.
//! Panel space has u along the face, v up it, and the face itself at z = 0 with
//! the material below. Cutters run a little proud of the face so that no edge
//! lies exactly on it.
use crate::params::P;
use crate::rng::rands;
use crate::solid::*;
use std::f64::consts::{PI, SQRT_2};

pub type Box4 = [f64; 4]; // centre u, centre v, half width, half height
#[derive(Clone, Debug, Default)]
pub struct Cell {
    pub u: f64,
    pub v: f64,
    /// A rib's length, a triangle's or lozenge's direction, or 1 for a flat bar.
    pub k: f64,
    /// A Voronoi cell's corners about its centre, and the distance to its nearest edge.
    pub shape: Vec<V2>,
    pub r: f64,
}
#[derive(Clone, Debug)]
pub struct Panel {
    pub w: f64,
    pub h: f64,
    pub rr: f64,
    pub boxes: Vec<Box4>,
    pub id: i64,
    pub zc: f64,
    pub on: bool,
    pub cells: Vec<Cell>,
    /// Runs right round something, so that its two ends meet.
    pub round: bool,
}

/// Patterns cut right across a panel, not made of cells.
pub fn across(texture: &str) -> bool {
    matches!(texture, "chevron" | "topographic" | "tire tracks")
}

/// Sizes every pattern shares, all scaled from Pattern_size.
struct Dim { ps: f64, pd: f64, pg: f64, hex_r: f64, dia_a: f64, cap_r: f64, tri_s: f64, tri_h: f64, tri_r: f64, bar_w: f64, bar_b: f64,
    bar_l: f64, chev_w: f64, chev_u: f64, tread_a: f64, tread_w: f64, tread_b: f64, tread_e: f64, tread_p: f64 }
/// Bevel inset: 45 degrees, or steeper where a cut is too narrow for that.
fn bev(p: &P, room: f64) -> f64 {
    if p.Pattern_bevel { p.Pattern_depth.min(room).max(0.0) } else { 0.0 }
}
impl Dim {
    fn new(p: &P) -> Self {
        let (ps, pd, pg) = (p.Pattern_size, p.Pattern_depth, p.Pattern_gap);
        let s3 = 3f64.sqrt();
        let tri_s = 1.5 * ps + s3 * pg;
        let tri_h = tri_s * s3 / 2.0;
        let bar_w = ps / 2.0;
        let bar_b = 3.0 * (bar_w + pg);
        let (tread_a, tread_w, tread_b) = (0.55 * ps, 0.42 * ps, bev(p, pd));
        Dim {
            ps, pd, pg, hex_r: ps / s3, dia_a: ps / 2.0,
            cap_r: ((ps / 2.0) * (ps / 2.0) + pd * pd) / (2.0 * pd),
            tri_s, tri_h, tri_r: 2.0 * (tri_h / 3.0 - pg / 2.0),
            bar_w, bar_b, bar_l: bar_b - pg, chev_w: 0.45 * ps, chev_u: 1.25 * ps,
            tread_a, tread_w, tread_b, tread_e: (tread_a + 0.5) / SQRT_2 + tread_b + 0.6,
            tread_p: (tread_a + 0.5 + tread_w / 2.0 + 2.0 * tread_b + pg) / SQRT_2,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn panel(p: &P, on: bool, id: i64, w: f64, h: f64, rr: f64, zc: f64, boxes: Vec<Box4>) -> Panel {
    let fits = if p.Texture == "tire tracks" { w.min(h) > 9.0 } else { w > p.Pattern_size && h > p.Pattern_size };
    let on = on && fits;
    let cells = if on && !across(&p.Texture) { cells(p, w, h, rr, &boxes, id) } else { Vec::new() };
    Panel { w, h, rr, boxes, id, zc, on, cells, round: false }
}

/// Is (x, y) inside a w x h rectangle on the origin with corner radius rr?
fn inside(x: f64, y: f64, w: f64, h: f64, rr: f64) -> bool {
    let (ax, ay, cx, cy) = (x.abs(), y.abs(), w / 2.0 - rr, h / 2.0 - rr);
    ax <= w / 2.0 && ay <= h / 2.0 && (ax <= cx || ay <= cy || (ax - cx).hypot(ay - cy) <= rr)
}
/// Grid positions centred on the panel: on a cell when an odd number fits, on
/// the line between two when an even number does.
fn centred(size: f64, pitch: f64) -> Vec<f64> {
    let n = (size / pitch).floor().max(1.0) as i64;
    let m = (size / pitch).ceil() as i64 + 2;
    (-m..=m).map(|i| (i as f64 + if n % 2 == 1 { 0.0 } else { 0.5 }) * pitch).collect()
}

/// Every whole cell that fits a panel and stays out of the boxes.
fn cells(p: &P, w: f64, h: f64, rr: f64, boxes: &[Box4], id: i64) -> Vec<Cell> {
    let d = Dim::new(p);
    let cell = |u, v, k| Cell { u, v, k, ..Default::default() };
    let mut out = Vec::new();
    let fits = |u, v| inside(u, v, w, h, rr);
    match p.Texture.as_str() {
        "voronoi" => return voronoi(p, w, h, rr, boxes, id, i64::MAX),
        "diamond" => {
            let (a, q) = (d.dia_a, d.dia_a + d.pg / SQRT_2);
            let (ni, nj) = ((w / (2.0 * q)).ceil() as i64 + 1, (h / (2.0 * q)).ceil() as i64 + 1);
            for i in -ni..=ni {
                for j in -nj..=nj {
                    let (u, v) = (i as f64 * q, j as f64 * q);
                    if (i + j) % 2 == 0 && fits(u + a, v) && fits(u - a, v) && fits(u, v + a) && fits(u, v - a) { out.push(cell(u, v, 0.0)); }
                }
            }
        }
        "ribs" => {
            // Flutes, each shortened to stay inside rounded corners.
            let pitch = d.ps + d.pg;
            let n = ((w - d.ps) / (2.0 * pitch)).floor() as i64;
            if h >= 2.0 * d.ps {
                for i in -n..=n {
                    let u = i as f64 * pitch;
                    let k = u.abs() + d.ps / 2.0 - (w / 2.0 - rr);
                    let ext = if k <= 0.0 { h / 2.0 } else { h / 2.0 - rr + (rr * rr - k * k).max(0.0).sqrt() };
                    if 2.0 * ext - d.ps > 0.0 { out.push(cell(u, 0.0, 2.0 * ext - d.ps)); }
                }
            }
        }
        "triangles" => {
            let rows = centred(h + d.pg, d.tri_h);
            let n = (w / d.tri_s).ceil() as i64 + 1;
            for (j, row) in rows.iter().enumerate() {
                for i in -n..=n {
                    let up = if (i + j as i64).abs() % 2 == 0 { 1.0 } else { -1.0 };
                    let (u, v) = (i as f64 * d.tri_s / 2.0, row - up * d.tri_h / 6.0);
                    if (0..3).all(|k| { let a = 120.0 * k as f64 + 90.0; fits(u + d.tri_r * cosd(a), v + up * d.tri_r * sind(a)) }) { out.push(cell(u, v, up)); }
                }
            }
        }
        "basket weave" => {
            for (i, us) in centred(w + d.pg, d.bar_b).iter().enumerate() {
                for (j, vs) in centred(h + d.pg, d.bar_b).iter().enumerate() {
                    for k in [-1.0, 0.0, 1.0] {
                        let flat = (i + j) % 2 == 0;
                        let s = k * (d.bar_w + d.pg);
                        let (u, v) = (us + if flat { 0.0 } else { s }, vs + if flat { s } else { 0.0 });
                        let (a, b) = if flat { (d.bar_l / 2.0, d.bar_w / 2.0) } else { (d.bar_w / 2.0, d.bar_l / 2.0) };
                        if fits(u.abs() + a, v.abs() + b) { out.push(cell(u, v, flat as i64 as f64)); }
                    }
                }
            }
        }
        "tread plate" => {
            let (e, q) = (d.tread_e, d.tread_p);
            for (i, u) in centred(w - 2.0 * e + q, q).iter().enumerate() {
                for (j, v) in centred(h - 2.0 * e + q, q).iter().enumerate() {
                    if (i + j) % 2 == 0 && fits(u.abs() + e, v.abs() + e) { out.push(cell(*u, *v, if i % 2 == 0 { 1.0 } else { -1.0 })); }
                }
            }
        }
        _ => {
            // Honeycomb, and dots on the same grid.
            let pitch = d.ps + d.pg;
            let dx = pitch * 3f64.sqrt() / 2.0;
            let (ni, nj) = ((w / (2.0 * dx)).ceil() as i64 + 1, (h / (2.0 * pitch)).ceil() as i64 + 1);
            for i in -ni..=ni {
                for j in -nj..=nj {
                    let (u, v) = (i as f64 * dx, j as f64 * pitch + (i.abs() % 2) as f64 * pitch / 2.0);
                    if (0..6).all(|k| fits(u + d.hex_r * cosd(60.0 * k as f64), v + d.hex_r * sind(60.0 * k as f64))) { out.push(cell(u, v, 0.0)); }
                }
            }
        }
    }
    let reach = |c: &Cell| match p.Texture.as_str() {
        "honeycomb" => [d.hex_r; 2],
        "diamond" => [d.dia_a; 2],
        "ribs" => [d.ps / 2.0, c.k / 2.0 + d.ps / 2.0],
        "triangles" => [d.tri_r; 2],
        "basket weave" => if c.k > 0.0 { [d.bar_l / 2.0, d.bar_w / 2.0] } else { [d.bar_w / 2.0, d.bar_l / 2.0] },
        "tread plate" => [d.tread_e; 2],
        _ => [d.ps / 2.0; 2],
    };
    out.retain(|c| {
        let r = reach(c);
        !boxes.iter().any(|b| (c.u - b[0]).abs() < b[2] + r[0] && (c.v - b[1]).abs() < b[3] + r[1])
    });
    out
}

type Line = (V2, f64); // unit normal n and distance d: keeps n . p <= d
fn dot(a: V2, b: V2) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn sub(a: V2, b: V2) -> V2 { [a[0] - b[0], a[1] - b[1]] }
fn len(a: V2) -> f64 { a[0].hypot(a[1]) }

fn clip(poly: &[V2], (n, d): Line) -> Vec<V2> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (da, db) = (dot(n, a) - d, dot(n, b) - d);
        if da <= 0.0 { out.push(a); }
        if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
            let t = da / (da - db);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    out
}

/// Seed points on a shifted hex grid. Each cell is what is left of the panel
/// after cutting halfway to its neighbours, less half the gap. The seeds repeat
/// after every `repeat` columns.
fn voronoi(p: &P, w: f64, h: f64, rr: f64, boxes: &[Box4], id: i64, repeat: i64) -> Vec<Cell> {
    let vp = 1.6 * p.Pattern_size;
    let dv = vp * 3f64.sqrt() / 2.0;
    let (ni, nj) = ((w / vp / 2.0).ceil() as i64 + 2, (h / dv / 2.0).ceil() as i64 + 2);
    let (nu, nv) = (2 * ni + 1, 2 * nj + 1);
    let rnd = rands(-0.36, 0.36, (2 * nu * nv) as usize, p.Pattern_seed * 101.0 + (id * 7) as f64 + round(h));
    let pt = |j: i64, i: i64| {
        let k = 2 * (j * nu + i % repeat) as usize;
        [((i - ni) as f64 + (j % 2) as f64 / 2.0 + rnd[k]) * vp, (j - nj) as f64 * dv + rnd[k + 1] * vp]
    };
    let (step, count) = if rr > 0.0 { (15.0, 24) } else { (90.0, 4) };
    let edge: Vec<Line> = (0..count).map(|k| k as f64 * step).map(|a| ([cosd(a), sind(a)],
        (w / 2.0 - rr) * cosd(a).abs() + (h / 2.0 - rr) * sind(a).abs() + rr)).collect();
    let mut out = Vec::new();
    for j in 2..=nv - 3 {
        for i in 1..=nu - 2 {
            let s = pt(j, i);
            let mut planes: Vec<Line> = Vec::new();
            for dj in -2..=2 {
                for di in -2..=2 {
                    if (di != 0 || dj != 0) && i + di >= 0 && i + di < nu {
                        let q = pt(j + dj, i + di);
                        let v = sub(q, s);
                        let n = [v[0] / len(v), v[1] / len(v)];
                        planes.push((n, dot(n, [s[0] + q[0], s[1] + q[1]]) / 2.0 - p.Pattern_gap / 2.0));
                    }
                }
            }
            planes.extend(&edge);
            for b in boxes {
                // Keep the side of the box the seed point is furthest beyond.
                let (du, dv) = ((s[0] - b[0]).abs() - b[2], (s[1] - b[1]).abs() - b[3]);
                planes.push(if du >= dv { if s[0] < b[0] { ([1.0, 0.0], b[0] - b[2]) } else { ([-1.0, 0.0], -b[0] - b[2]) } }
                    else if s[1] < b[1] { ([0.0, 1.0], b[1] - b[3]) } else { ([0.0, -1.0], -b[1] - b[3]) });
            }
            let mut c = vec![[-w, -h], [w, -h], [w, h], [-w, h]];
            for l in planes {
                if c.len() < 3 { break; }
                c = clip(&c, l);
            }
            if c.len() < 3 { continue; }
            // Corners almost on top of each other are too small to print.
            let c: Vec<V2> = (0..c.len()).filter(|&k| len(sub(c[k], c[(k + c.len() - 1) % c.len()])) > 0.2).map(|k| c[k]).collect();
            let n = c.len();
            if n < 3 { continue; }
            let m = [0, 1].map(|k| c.iter().map(|q| q[k]).sum::<f64>() / n as f64);
            let r = (0..n).map(|k| {
                let e = sub(c[(k + 1) % n], c[k]);
                let g = sub(m, c[k]);
                (e[0] * g[1] - e[1] * g[0]) / len(e)
            }).fold(f64::MAX, f64::min);
            if r > 0.7 { out.push(Cell { u: m[0], v: m[1], k: 0.0, shape: c.iter().map(|q| sub(*q, m)).collect(), r }); }
        }
    }
    out
}

/// Everything a panel's pattern removes.
pub fn cutter(p: &P, a: &Panel) -> M {
    if !a.on {
        return M::empty();
    }
    match p.Texture.as_str() {
        "chevron" => return chevron(p, a),
        "tread plate" => return tread_plate(p, a),
        "topographic" => return topographic(p, a),
        "tire tracks" => return tire_tracks(p, a),
        _ => {}
    }
    let d = Dim::new(p);
    let (pd, over) = (d.pd, 0.5);
    // One sloped prism carried out through the face, so the face cuts it cleanly.
    let prism = |face: f64, floor: f64, n: usize| taper(&circle(floor, n), pd + over, (face + (face - floor) * over / pd) / floor).translate(0.0, 0.0, -pd);
    let ball = |v: f64| ball_pts(d.cap_r, 32).into_iter().map(move |q| [q[0], q[1] + v, q[2] + d.cap_r - pd]);
    let bevel = p.Pattern_bevel;
    let make = |c: &Cell| match p.Texture.as_str() {
        "honeycomb" => prism(d.hex_r, if bevel { (d.ps - 2.0 * pd) / 3f64.sqrt() } else { d.hex_r }, 6),
        "diamond" => prism(d.dia_a, if bevel { d.dia_a - pd * SQRT_2 } else { d.dia_a }, 4),
        "dots" => M::hull_pts(&ball(0.0).collect::<Vec<_>>()),
        "ribs" => M::hull_pts(&ball(-c.k / 2.0).chain(ball(c.k / 2.0)).collect::<Vec<_>>()),
        "triangles" => {
            let r = d.tri_r * (pd + 0.05) / pd;
            let mut pts = vec![[0.0, 0.0, -pd]];
            pts.extend((0..3).map(|k| c.k * 90.0 + 120.0 * k as f64).map(|t| [r * cosd(t), r * sind(t), 0.05]));
            M::hull_pts(&pts)
        }
        "basket weave" => {
            let b = bev(p, (d.bar_w - 0.5) / 2.0);
            let o = 0.5 * b / pd;
            let slice = |x: f64, y: f64, z: f64| M::cube(x, y, 0.01, true).translate(0.0, 0.0, z);
            let bar = hull(&[slice(d.bar_l - 2.0 * b, d.bar_w - 2.0 * b, -pd + 0.005), slice(d.bar_l + 2.0 * o, d.bar_w + 2.0 * o, 0.5)]);
            if c.k > 0.0 { bar } else { bar.rotate(0.0, 0.0, 90.0) }
        }
        _ => {
            // Voronoi: shrinks towards its centre with depth.
            let k = 1.0 - bev(p, 0.6 * c.r) / c.r;
            let small: Vec<V2> = c.shape.iter().map(|q| [q[0] * k, q[1] * k]).collect();
            taper(&poly(&small), pd + 0.5, (1.0 + (1.0 - k) * 0.5 / pd) / k).translate(0.0, 0.0, -pd)
        }
    };
    // Most patterns repeat one or two shapes; make each just once.
    let mut made: Vec<(f64, M)> = Vec::new();
    let tools: Vec<M> = a.cells.iter().map(|c| {
        let m = if c.shape.is_empty() {
            match made.iter().find(|(k, _)| *k == c.k) {
                Some((_, m)) => m.clone(),
                None => { made.push((c.k, make(c))); made.last().unwrap().1.clone() }
            }
        } else { make(c) };
        m.translate(c.u, c.v, 0.0)
    }).collect();
    union(&tools)
}

/// The panel's outline less its keep-out boxes, for patterns cut across it.
fn panel_2d(p: &P, a: &Panel) -> X {
    let base = grow(&square_c(a.w - 2.0 * a.rr, a.h - 2.0 * a.rr), a.rr, p.Resolution as usize);
    a.boxes.iter().fold(base, |x, b| x.difference(&square(b[0] - b[2], b[1] - b[3], 2.0 * b[2], 2.0 * b[3])))
}
fn trim(p: &P, a: &Panel, m: M) -> M {
    m.intersection(&extrude(&panel_2d(p, a), p.Pattern_depth + 3.0).translate(0.0, 0.0, -p.Pattern_depth - 1.0))
}

/// Zigzag grooves, each one solid from end to end.
fn chevron(p: &P, a: &Panel) -> M {
    let d = Dim::new(p);
    let b = bev(p, (d.chev_w - 0.5) / 2.0);
    let lo = (d.chev_w / 2.0 - b) * SQRT_2;
    let hi = (d.chev_w / 2.0 + 0.5 * b / d.pd) * SQRT_2;
    let n = (a.w / d.chev_u / 2.0).ceil() as i64 + 1;
    let m = 2 * n as u32;
    let mut pts = Vec::new();
    for i in -n..=n {
        let (u, v) = (i as f64 * d.chev_u, if i % 2 == 0 { 0.5 } else { -0.5 } * d.chev_u);
        pts.extend([[u, v - lo, -d.pd], [u, v + lo, -d.pd], [u, v + hi, 0.5], [u, v - hi, 0.5]]);
    }
    let e = 4 * m;
    let mut t = vec![[0, 2, 1], [0, 3, 2], [e, e + 1, e + 2], [e, e + 2, e + 3]];
    for i in 0..m {
        for k in 0..4 {
            let (a, b, c, d) = (4 * i + k, 4 * i + (k + 1) % 4, 4 * (i + 1) + (k + 1) % 4, 4 * (i + 1) + k);
            t.extend([[a, b, c], [a, c, d]]);
        }
    }
    let row = mesh(&pts, &t);
    let pitch = (d.chev_w + d.pg) * SQRT_2;
    let nr = ((a.h + d.chev_u) / pitch / 2.0).ceil() as i64 + 1;
    trim(p, a, union(&(-nr..=nr).map(|j| row.translate(0.0, j as f64 * pitch, 0.0)).collect::<Vec<_>>()))
}

/// The ground between raised lozenges.
fn tread_plate(p: &P, a: &Panel) -> M {
    let d = Dim::new(p);
    let dot = circle(0.5, 12);
    let loz = hull2(&[circle(d.tread_w / 2.0, 24), dot.translate(-d.tread_a, 0.0), dot.translate(d.tread_a, 0.0)]);
    let slice = |off: f64, z: f64| extrude(&miter(&loz, off), 0.01).translate(0.0, 0.0, z);
    let bump = hull(&[slice(d.tread_b * (1.0 + 0.3 / d.pd), -d.pd - 0.3), slice(-d.tread_b * 0.2 / d.pd, 0.2)]);
    let ground = extrude(&panel_2d(p, a), d.pd + 0.5).translate(0.0, 0.0, -d.pd);
    cut(ground, a.cells.iter().map(|c| bump.rotate(0.0, 0.0, 45.0 * c.k).translate(c.u, c.v, 0.0)).collect())
}

// ------------------------------------------------------------- tire tracks ---
/// One half of a tyre's tread over one repeat, in half-widths. Lug corners are
/// [along the repeat, across: 0 the middle, 1 the edge], anticlockwise.
struct Tread { rep: f64, lean: f64, thin: f64, lugs: Vec<Vec<V2>> }
fn tread(name: &str) -> Tread {
    let t = |rep, lean, thin, lugs: &[&[V2]]| Tread { rep, lean, thin, lugs: lugs.iter().map(|l| l.to_vec()).collect() };
    match name {
        "rock crawler" => t(1.35, 0.12, 0.38, &[
            &[[0.0, 0.0], [0.04, -0.16], [0.46, -0.16], [0.5, 0.0], [0.5, 0.2], [0.3, 0.36], [0.0, 0.26]],
            &[[0.52, 0.3], [0.64, 0.16], [0.9, 0.16], [1.0, 0.3], [0.98, 0.52], [0.78, 0.6], [0.54, 0.54]],
            &[[0.0, 0.3], [0.3, 0.4], [0.5, 0.26], [0.5, 0.56], [0.42, 0.7], [0.42, 1.0], [0.08, 1.0], [-0.04, 0.86]],
            &[[0.48, 0.68], [0.56, 0.57], [0.78, 0.63], [0.95, 0.57], [0.92, 0.94], [0.5, 0.94]]]),
        "tractor" => t(1.0, 0.8, 0.34, &[
            &[[0.0, 0.0], [0.0, -0.16], [0.5, -0.16], [0.5, 0.0], [0.5, 0.16], [0.6, 0.3], [0.6, 0.84], [0.42, 1.0], [0.0, 1.0]]]),
        "all terrain" => t(1.0, 0.75, 0.38, &[
            &[[0.0, 0.0], [0.0, -0.15], [0.5, -0.15], [0.5, 0.0], [0.5, 0.36], [0.0, 0.36]],
            &[[0.5, 0.15], [1.0, 0.15], [1.0, 0.62], [0.5, 0.62]],
            &[[0.0, 0.36], [0.5, 0.36], [0.5, 0.88], [0.0, 0.88]],
            &[[0.5, 0.62], [1.0, 0.62], [1.0, 0.9], [0.9, 1.0], [0.5, 1.0]]]),
        "sawtooth" => {
            let mut s = t(1.05, 0.0, 0.3, &[&[[0.0, -0.17], [0.5, -0.17], [0.5, 0.17], [0.66, 0.29], [0.5, 0.41], [0.0, 0.41]]]);
            for x in [0.0, 0.5] {
                s.lugs.push(vec![[x, 0.42], [x + 0.48, 0.42], [x + 0.6, 0.6], [x + 0.46, 0.8], [x + 0.56, 1.0], [x + 0.08, 1.0], [x - 0.02, 0.8], [x + 0.12, 0.6]]);
            }
            s
        }
        "rally" => {
            let mut s = t(1.0, 0.0, 0.32, &[]);
            for x in [0.0, 0.5] {
                s.lugs.push(vec![[x, 0.0], [x + 0.48, 0.0], [x + 0.68, 0.27], [x + 0.48, 0.54], [x, 0.54], [x + 0.2, 0.27]]);
                s.lugs.push(vec![[x, 0.56], [x + 0.48, 0.56], [x + 0.42, 1.0], [x - 0.06, 1.0]]);
            }
            s
        }
        _ => t(1.25, 0.45, 0.32, &[
            &[[0.0, 0.0], [0.0, -0.14], [0.5, -0.14], [0.5, 0.0], [0.5, 0.27], [0.3, 0.27], [0.3, 0.82], [0.2, 0.92], [0.0, 0.92]],
            &[[0.5, 0.14], [1.0, 0.14], [1.0, 0.62], [0.3, 0.62], [0.3, 0.27], [0.5, 0.27]],
            &[[0.36, 0.62], [0.94, 0.62], [0.94, 0.9], [0.84, 1.0], [0.46, 1.0], [0.36, 0.9]]]),
    }
}
/// How each corner moves when every side moves in by 1.
fn mitres(q: &[V2]) -> Vec<V2> {
    let n = q.len();
    (0..n).map(|i| {
        let (a, b) = (sub(q[i], q[(i + n - 1) % n]), sub(q[(i + 1) % n], q[i]));
        let (na, nb) = ([-a[1] / len(a), a[0] / len(a)], [-b[1] / len(b), b[0] / len(b)]);
        let k = 1.0 + dot(na, nb);
        [(na[0] + nb[0]) / k, (na[1] + nb[1]) / k]
    }).collect()
}
fn inset(q: &[V2], d: f64) -> Vec<V2> {
    q.iter().zip(mitres(q)).map(|(a, m)| [a[0] + d * m[0], a[1] + d * m[1]]).collect()
}
/// The furthest the sides can move in before one of them shrinks to nothing.
fn inset_max(q: &[V2]) -> f64 {
    let (m, n) = (mitres(q), q.len());
    (0..n).map(|i| {
        let e = sub(q[(i + 1) % n], q[i]);
        let r = dot(sub(m[i], m[(i + 1) % n]), e) / len(e);
        if r > 0.01 { (len(e) - 0.1) / r } else { 1000.0 }
    }).fold(f64::MAX, f64::min)
}
/// A sunk lug of any outline, its sides sloping in by b over the depth.
fn lug(q: &[V2], b: f64, pd: f64) -> M {
    let n = q.len() as u32;
    let (lo, hi) = (inset(q, b), inset(q, -0.5 * b / pd));
    let pts: Vec<[f64; 3]> = lo.iter().map(|p| [p[0], p[1], -pd]).chain(hi.iter().map(|p| [p[0], p[1], 0.5])).collect();
    let mut t: Vec<[u32; 3]> = triangles(&lo).iter().map(|t| [t[0], t[2], t[1]]).collect();
    t.extend(triangles(&hi).iter().map(|t| t.map(|i| i + n)));
    for i in 0..n {
        let j = (i + 1) % n;
        t.extend([[i, j, n + j], [i, n + j, n + i]]);
    }
    mesh(&pts, &t)
}
/// One or more tracks along the panel's long way, sized to fill it.
fn tire_tracks(p: &P, a: &Panel) -> M {
    let t = tread(&p.Tire_tread);
    let (along, across) = if a.round { (a.w, a.h) } else { (a.w.max(a.h), a.w.min(a.h)) };
    let n = round(across / (4.5 * p.Pattern_size)).max(1.0);
    let lane = across / n;
    let half = if n > 1.0 { 0.44 * lane } else { lane / 2.0 };
    let rep = t.rep * half;
    let lugs: Vec<Vec<V2>> = t.lugs.iter().map(|g| g.iter().map(|c| [c[0] * rep - t.lean * c[1].abs() * half, c[1] * half]).collect()).collect();
    // Moving a lug's sides in makes first the gap, then the slope: together no
    // more than its shape allows, never leaving a floor under 0.5 mm wide.
    let room = 0.9 * lugs.iter().map(|g| inset_max(g)).fold((t.thin * half - 0.5) / 2.0, f64::min);
    let gap = (0.11 * p.Pattern_gap * half).max(0.6).min(1.6 * room);
    if gap < 0.5 {
        return M::empty();
    }
    let b = bev(p, room - gap / 2.0);
    let m = (along / rep / 2.0).ceil() as i64 + 2;
    // Slide the tread along so no lug corner falls almost on a trimmed edge.
    let ax = if a.round || a.w >= a.h { 0 } else { 1 };
    let mut trims = vec![-along / 2.0, along / 2.0];
    trims.extend(a.boxes.iter().flat_map(|t| [t[ax] - t[ax + 2], t[ax] + t[ax + 2]]));
    let ends: Vec<f64> = lugs.iter().flat_map(|g| [gap / 2.0, gap / 2.0 + b].map(|d| inset(g, d))).flatten().map(|c| c[0]).collect();
    let clear = |shift: f64| trims.iter().flat_map(|t| ends.iter().map(move |c| (t, c))).map(|(t, c)| {
        let (d, r) = (t - c - shift, rep / 2.0);
        (d - r * round(d / r)).abs()
    }).fold(f64::MAX, f64::min);
    let (mut best, mut slide) = (-1.0, 0.0);
    for v in (0..=12).map(|k| k as f64 * rep / 26.0) {
        let c = clear(v);
        if c > best { (best, slide) = (c, v); }
    }
    let mut all = Vec::new();
    for g in &lugs {
        let one = lug(&inset(g, gap / 2.0), b, p.Pattern_depth);
        let two = one.mirror([0.0, 1.0, 0.0]);
        for k in 0..n as i64 {
            let y = (k as f64 - (n - 1.0) / 2.0) * lane;
            for i in -m..=m {
                all.push(one.translate(i as f64 * rep + slide, y, 0.0));
                all.push(two.translate((i as f64 + 0.5) * rep + slide, y, 0.0));
            }
        }
    }
    let track = union(&all);
    trim(p, a, if ax == 0 { track } else { track.rotate(0.0, 0.0, 90.0) })
}

// ------------------------------------------------------------- topographic ---
const TOPO_N: usize = 6;
struct Wave { x: f64, y: f64, phase: f64, amp: f64 }
/// The line's two edge points at q on a contour, across it from the landscape's
/// own slope, so neighbouring pieces work out the same two points. The line
/// thins where it bends tightly or the next line comes close.
fn topo_edge(waves: &[Wave], q: V2, zc: f64, width: f64) -> Option<[V2; 2]> {
    let rad = PI / 180.0;
    let mut d = [0.0; 5];
    for w in waves {
        let a = w.x * q[0] + w.y * (q[1] + zc) + w.phase;
        let (c, s) = (w.amp * cosd(a), w.amp * sind(a));
        for (k, v) in [c * w.x, c * w.y, s * w.x * w.x, s * w.x * w.y, s * w.y * w.y].into_iter().enumerate() { d[k] += v; }
    }
    let (gx, gy) = (d[0] * rad, d[1] * rad);
    let g = gx.hypot(gy).max(1e-6);
    let curve = (d[2] * gy * gy - 2.0 * d[3] * gx * gy + d[4] * gx * gx).abs() * rad * rad / (g * g * g);
    let hw = (width / 2.0).min(0.7 / curve.max(1e-6)).min((1.0 / g - 0.6) / 2.0);
    let (u, v) = (gx * hw / g, gy * hw / g);
    (hw >= 0.2).then_some([[q[0] + u, q[1] + v], [q[0] - u, q[1] - v]])
}
/// Is the strip between two such edges a plain four-sided piece?
fn topo_plain(a: &[V2; 2], b: &[V2; 2]) -> bool {
    let unit = |e: &[V2; 2]| { let v = sub(e[0], e[1]); [v[0] / len(v), v[1] / len(v)] };
    let (na, nb) = (unit(a), unit(b));
    let t = [0, 1].map(|k| b[0][k] + b[1][k] - a[0][k] - a[1][k]);
    let l = len(t);
    dot(na, nb) > 0.5 && dot(na, t).abs() < 0.8 * l && dot(nb, t).abs() < 0.8 * l
}
/// Contour lines of a random smooth landscape, by marching squares.
fn topographic(p: &P, a: &Panel) -> M {
    let ps = p.Pattern_size;
    let width = 0.3 + 0.16 * ps;
    let step = 1.7 * (width + p.Pattern_gap);
    let r = rands(0.0, 1.0, 3 * TOPO_N, p.Pattern_seed * 131.0 + (a.id * 17) as f64);
    let waves: Vec<Wave> = (0..TOPO_N).map(|i| {
        let t = 180.0 * (i as f64 + r[3 * i]) / TOPO_N as f64;
        let l = ps * (6.0 + 7.0 * r[3 * i + 1]);
        // Whole waves only, where the ends have to meet.
        let whole = |x: f64| if a.round { round(x * a.w / 360.0) * 360.0 / a.w } else { x };
        Wave { x: whole(360.0 * cosd(t) / l), y: 360.0 * sind(t) / l, phase: 360.0 * r[3 * i + 2], amp: l / (2.0 * PI * (TOPO_N as f64 / 2.0).sqrt()) / step }
    }).collect();
    let edges = |k: usize, size: f64| -> Vec<f64> {
        [-size / 2.0, size / 2.0].into_iter().chain(a.boxes.iter().flat_map(move |b| [b[k] - b[k + 2], b[k] + b[k + 2]])).collect()
    };
    let (eu, ev) = (edges(0, a.w), edges(1, a.h));
    // Nudged off any trimmed edge it all but touches.
    let off = |x: f64, es: &[f64]| es.iter().find(|e| (x - **e).abs() < 0.02).map_or(x, |e| e + 0.03);
    let st = (ps / 4.0).max(a.w / 120.0).max(a.h / 120.0);
    let st = if a.round { a.w / 2.0 / (a.w / 2.0 / st).ceil() } else { st };
    let (nu, nv) = ((a.w / st / 2.0).ceil() as i64 + 1, (a.h / st / 2.0).ceil() as i64 + 1);
    let f: Vec<Vec<f64>> = (-nv..=nv).map(|j| (-nu..=nu).map(|i| {
        let (u, v) = (i as f64 * st, j as f64 * st + a.zc);
        waves.iter().map(|w| w.amp * sind(w.x * u + w.y * v + w.phase)).sum()
    }).collect()).collect();
    // Always from the lower-left end, so both squares on an edge agree.
    let cross = |mut q: V2, mut r: V2, mut a: f64, mut b: f64, l: f64| {
        if q[0] > r[0] || q[1] > r[1] { std::mem::swap(&mut q, &mut r); std::mem::swap(&mut a, &mut b); }
        let t = ((l - a) / (b - a)).clamp(0.06, 0.94);
        [(q[0] + (r[0] - q[0]) * t) * st, (q[1] + (r[1] - q[1]) * t) * st]
    };
    let mut strips = Vec::new();
    for j in 0..2 * nv {
        for i in 0..2 * nu {
            let (jj, ii) = (j as usize, i as usize);
            let c = [f[jj][ii], f[jj][ii + 1], f[jj + 1][ii + 1], f[jj + 1][ii]];
            let (x, y) = ((i - nu) as f64, (j - nv) as f64);
            let q = [[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0]];
            let (lo, hi) = (c.iter().copied().fold(f64::MAX, f64::min).ceil() as i64, c.iter().copied().fold(f64::MIN, f64::max).floor() as i64);
            for l in (lo..=hi).map(|l| l as f64) {
                let x: Vec<_> = (0..4).filter(|&k| (c[k] < l) != (c[(k + 1) % 4] < l))
                    .map(|k| topo_edge(&waves, cross(q[k], q[(k + 1) % 4], c[k], c[(k + 1) % 4], l), a.zc, width)).collect();
                for m in x.chunks_exact(2) {
                    if let [Some(a), Some(b)] = m {
                        if topo_plain(a, b) {
                            let mut s: Vec<V2> = [a[0], a[1], b[1], b[0]].map(|e| [off(e[0], &eu), off(e[1], &ev)]).to_vec();
                            let area: f64 = (0..4).map(|i| s[i][0] * s[(i + 1) % 4][1] - s[(i + 1) % 4][0] * s[i][1]).sum();
                            if area < 0.0 { s.reverse(); }
                            strips.push(s);
                        }
                    }
                }
            }
        }
    }
    let lines = X::from_polygons_with_fill_rule(&strips, FillRule::NonZero).intersection(&panel_2d(p, a));
    extrude(&lines, p.Pattern_depth + 0.5).translate(0.0, 0.0, -p.Pattern_depth)
}

// ---------------------------------------------------------- round a cylinder ---
/// How far along the face a pattern repeats.
fn period(p: &P, h: f64) -> f64 {
    let d = Dim::new(p);
    match p.Texture.as_str() {
        "diamond" => 2.0 * (d.dia_a + d.pg / SQRT_2),
        "ribs" => d.ps + d.pg,
        "triangles" => d.tri_s,
        "basket weave" => 2.0 * d.bar_b,
        "tread plate" => 2.0 * d.tread_p,
        "chevron" => 2.0 * d.chev_u,
        "voronoi" => 1.6 * d.ps,
        "tire tracks" => {
            let n = round(h / (4.5 * d.ps)).max(1.0);
            tread(&p.Tire_tread).rep * if n > 1.0 { 0.44 * h / n } else { h / 2.0 }
        }
        _ => (d.ps + d.pg) * 3f64.sqrt(),
    }
}
/// Cuts a pattern into a cylinder of radius r standing on the origin, over a
/// height h about z = 0. It is stretched a little so that a whole number of
/// repeats goes round, and there is no seam.
pub fn wrapped(p: &P, r: f64, h: f64, id: i64) -> Vec<M> {
    let (around, per) = (2.0 * PI * r, period(p, h));
    let fits = if p.Texture == "tire tracks" { h > 9.0 } else { h > p.Pattern_size };
    if !fits { return Vec::new(); }
    let n = if p.Texture == "topographic" { 1.0 } else { round(around / per).max(3.0) };
    let w = if p.Texture == "topographic" { around } else { n * per };
    let mut a = Panel { w, h, rr: 0.0, boxes: vec![], id, zc: 0.0, on: true, cells: vec![], round: true };
    // The two halves overlap by a hair where they meet.
    let halves: Vec<M> = if across(&p.Texture) || p.Texture == "tread plate" {
        if p.Texture == "tread plate" {
            let e = Dim::new(p).tread_e + 1.0;
            a.cells = cells(p, w + 6.0 * per, h, 0.0, &[], id);
            a.cells.retain(|c| c.u.abs() < w / 2.0 + e);
        }
        // Topographic and tyre tracks take their repeat from the width; draw past the ends, then trim.
        let m = cutter(p, &a);
        [-1.0, 1.0].iter().map(|s| m.intersection(&M::cube(w / 2.0 + 0.01, h + 2.0, 20.0, true).translate(s * (w / 4.0 - 0.005), 0.0, 0.0))).collect()
    } else {
        let mut all = if p.Texture == "voronoi" { voronoi(p, w + 8.0 * per, h, 0.0, &[], id, n as i64) } else { cells(p, w + 6.0 * per, h, 0.0, &[], id) };
        all.retain(|c| c.u >= -w / 2.0 - 1e-6 && c.u < w / 2.0 - 1e-6);
        let (left, right) = all.into_iter().partition::<Vec<_>, _>(|c| c.u < 0.0);
        [left, right].into_iter().map(|c| cutter(p, &Panel { cells: c, ..a.clone() })).collect()
    };
    let step = (0.12 * r).sqrt();
    halves.into_iter().filter(|m| !m.is_empty()).map(|m| m.scale(around / w, 1.0, 1.0).refine_to_length(step).warp(|u, v, z| {
        let t = (u / r).to_degrees() - 90.0;
        [(r + z) * cosd(t), (r + z) * sind(t), v]
    })).collect()
}
