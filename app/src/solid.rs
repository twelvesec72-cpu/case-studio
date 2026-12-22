//! Small helpers over the Manifold engine, with OpenSCAD's conventions:
//! degrees, and circles with a corner on the +x axis.
pub use manifold3d::{CrossSection as X, FillRule, JoinType, Manifold as M};

pub type V2 = [f64; 2];
pub const EPS: f64 = 0.01;

pub fn sind(a: f64) -> f64 {
    let a = a.rem_euclid(360.0);
    if a == 0.0 || a == 180.0 { 0.0 } else if a == 90.0 { 1.0 } else if a == 270.0 { -1.0 }
    else if a == 30.0 || a == 150.0 { 0.5 } else if a == 210.0 || a == 330.0 { -0.5 } else { a.to_radians().sin() }
}
pub fn cosd(a: f64) -> f64 {
    sind(a + 90.0)
}
/// Rounds halves away from zero, like OpenSCAD.
pub fn round(x: f64) -> f64 {
    x.round()
}
/// A number as OpenSCAD's str() writes it: six significant digits.
pub fn g6(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return if x == 0.0 { "0".into() } else { x.to_string() };
    }
    let digits = (5 - x.abs().log10().floor() as i32).clamp(0, 17) as usize;
    let s = format!("{x:.digits$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

pub fn circle_pts(r: f64, n: usize) -> Vec<V2> {
    (0..n).map(|i| 360.0 * i as f64 / n as f64).map(|a| [r * cosd(a), r * sind(a)]).collect()
}
pub fn circle(r: f64, n: usize) -> X {
    poly(&circle_pts(r, n))
}
pub fn poly(p: &[V2]) -> X {
    X::from_simple_polygon_with_fill_rule(p, FillRule::NonZero)
}
pub fn square(x: f64, y: f64, w: f64, h: f64) -> X {
    poly(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
}
pub fn square_c(w: f64, h: f64) -> X {
    square(-w / 2.0, -h / 2.0, w, h)
}
/// offset(delta = d): corners stay sharp.
pub fn miter(x: &X, d: f64) -> X {
    if d == 0.0 { x.clone() } else { x.offset(d, JoinType::Miter, 1e6, 0) }
}
/// offset(r = r): corners are rounded, n steps to a full circle.
pub fn grow(x: &X, r: f64, n: usize) -> X {
    if r == 0.0 { x.clone() } else { x.offset(r, JoinType::Round, 2.0, n as i32) }
}
pub fn hull2(parts: &[X]) -> X {
    X::batch_hull(parts)
}
pub fn hull(parts: &[M]) -> M {
    M::batch_hull(parts)
}
pub fn union(parts: &[M]) -> M {
    match parts {
        [] => M::empty(),
        [a] => a.clone(),
        _ => M::batch_union(parts),
    }
}
/// The first solid less all the rest.
pub fn cut(body: M, tools: Vec<M>) -> M {
    let mut all = vec![body];
    all.extend(tools.into_iter().filter(|t| !t.is_empty()));
    if all.len() == 1 { all.pop().unwrap() } else { M::batch_difference(&all) }
}
pub fn extrude(x: &X, h: f64) -> M {
    if x.is_empty() { M::empty() } else { M::extrude(x, h) }
}
/// linear_extrude(h, scale = k)
pub fn taper(x: &X, h: f64, k: f64) -> M {
    if x.is_empty() { M::empty() } else { M::extrude_with_options(x, h, 0, 0.0, k, k) }
}
/// A profile drawn in (Y, Z), extruded along +X from x0.
pub fn xprism(x: &X, x0: f64, len: f64) -> M {
    extrude(x, len).rotate(90.0, 0.0, 90.0).translate(x0, 0.0, 0.0)
}
pub fn cylinder(r: f64, h: f64, n: usize) -> M {
    extrude(&circle(r, n), h)
}
/// OpenSCAD's sphere(): rings that miss the poles by half a step.
pub fn ball_pts(r: f64, n: usize) -> Vec<[f64; 3]> {
    let rings = n.div_ceil(2);
    (0..rings).flat_map(|i| {
        let a = 180.0 * (i as f64 + 0.5) / rings as f64;
        circle_pts(r * sind(a), n).into_iter().map(move |p| [p[0], p[1], r * cosd(a)])
    }).collect()
}
/// A closed solid from corners and faces (anticlockwise from outside); faces of
/// any shape are triangulated in the plane given by `flat`.
pub fn mesh(pts: &[[f64; 3]], tris: &[[u32; 3]]) -> M {
    let v: Vec<f64> = pts.iter().flatten().copied().collect();
    let t: Vec<u64> = tris.iter().flatten().map(|&i| i as u64).collect();
    M::from_mesh_f64(&v, 3, &t).unwrap_or_else(|_| M::empty())
}
/// Triangles covering a polygon of any outline.
pub fn triangles(p: &[V2]) -> Vec<[u32; 3]> {
    manifold3d::triangulate_polygons(&[p.to_vec()], 1e-9).unwrap_or_default()
}

/// A polygon (holes allowed) as convex pieces: triangles, merged where the
/// joined shape is still convex.
pub fn convex_pieces(x: &X) -> Vec<Vec<V2>> {
    let loops = x.to_polygons();
    let pts: Vec<V2> = loops.iter().flatten().copied().collect();
    let Some(tris) = manifold3d::triangulate_polygons(&loops, 1e-9) else { return Vec::new() };
    let mut pieces: Vec<Vec<u32>> = tris.iter().map(|t| t.to_vec()).collect();
    let turns_left = |a: u32, b: u32, c: u32| {
        let (a, b, c) = (pts[a as usize], pts[b as usize], pts[c as usize]);
        (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) >= -1e-9
    };
    let mut i = 0;
    'grow: while i < pieces.len() {
        for j in i + 1..pieces.len() {
            let (p, q) = (&pieces[i], &pieces[j]);
            let (n, m) = (p.len(), q.len());
            for a in 0..n {
                let (u, v) = (p[a], p[(a + 1) % n]);
                let Some(b) = (0..m).find(|&b| q[b] == v && q[(b + 1) % m] == u) else { continue };
                // p from v round to u, then q's corners between them.
                let mut r: Vec<u32> = (0..n).map(|k| p[(a + 1 + k) % n]).collect();
                r.extend((2..m).map(|k| q[(b + k) % m]));
                let l = r.len();
                if [0, n - 1].iter().all(|&k| turns_left(r[(k + l - 1) % l], r[k], r[(k + 1) % l])) {
                    pieces[i] = r;
                    pieces.swap_remove(j);
                    continue 'grow;
                }
            }
        }
        i += 1;
    }
    pieces.into_iter().map(|p| p.into_iter().map(|k| pts[k as usize]).collect()).collect()
}
/// A profile in (Y, Z) run along X from x0 and swept by a ball: every edge of
/// the prism comes out rounded.
pub fn rounded_bar(x: &X, x0: f64, len: f64, ball: &[[f64; 3]]) -> M {
    let parts: Vec<M> = convex_pieces(x).iter().map(|piece| {
        let mut pts = Vec::with_capacity(piece.len() * ball.len() * 2);
        for q in piece {
            for b in ball {
                for x in [x0, x0 + len] { pts.push([x + b[0], q[0] + b[1], q[1] + b[2]]); }
            }
        }
        M::hull_pts(&pts)
    }).collect();
    union(&parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_read_like_openscad() {
        for (x, s) in [(124.8, "124.8"), (34.0, "34"), (0.1 + 0.2, "0.3"), (103.80000000000001, "103.8"), (1234.5678, "1234.57"), (-2.5, "-2.5"), (0.05, "0.05")] {
            assert_eq!(g6(x), s);
        }
    }
}
