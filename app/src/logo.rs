//! Lid logos: an SVG's shapes, or a PNG/JPG traced to an outline.
use crate::model::Logo;
use crate::solid::{FillRule, X};
use crate::text::Loops;
use usvg::tiny_skia_path::{Path, PathSegment, Point, Stroke, Transform};

const MAX_FILE: usize = 10 * 1024 * 1024;
const TRACE: u32 = 400; // longest side, in pixels, that a picture is traced at

pub fn is_svg(data: &[u8]) -> bool {
    let head = String::from_utf8_lossy(&data[..data.len().min(2048)]).to_lowercase();
    head.contains("<svg") || head.trim_start_matches('\u{feff}').trim_start().starts_with("<?xml")
}
/// Can it be read at all? Err says why not.
pub fn check(data: &[u8]) -> Result<(), String> {
    if data.len() > MAX_FILE { return Err("Images up to 10 MB only.".into()); }
    if is_svg(data) { from_svg(data).map(|_| ()) } else { picture(data).map(|_| ()) }
}
pub fn load(data: &[u8], threshold: f64, invert: bool) -> Result<Logo, String> {
    if is_svg(data) { from_svg(data) } else { from_picture(data, threshold, invert) }
}

/// Centres an outline on the origin and scales it to a width of 1.
fn finish(x: &X) -> Option<Logo> {
    let loops = x.to_polygons();
    let pts = || loops.iter().flatten();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in pts() {
        for k in 0..2 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); }
    }
    let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
    if loops.is_empty() || w <= 0.0 || h <= 0.0 { return None; }
    let at = |p: &[f64; 2]| [(p[0] - lo[0] - w / 2.0) / w, (p[1] - lo[1] - h / 2.0) / w];
    Some(Logo { loops: loops.iter().map(|l| l.iter().map(at).collect()).collect(), aspect: (h / w).clamp(0.05, 20.0) })
}

// ------------------------------------------------------------------- SVG ---
fn flatten(path: &Path, t: Transform, steps: usize) -> Loops {
    let mut out: Loops = Vec::new();
    let mut last = Point::zero();
    let put = |out: &mut Loops, mut p: Point| {
        t.map_point(&mut p);
        if let Some(l) = out.last_mut() { l.push([p.x as f64, -p.y as f64]); }
    };
    for s in path.segments() {
        match s {
            PathSegment::MoveTo(p) => { out.push(Vec::new()); put(&mut out, p); last = p; }
            PathSegment::LineTo(p) => { put(&mut out, p); last = p; }
            PathSegment::QuadTo(c, p) => {
                for i in 1..=steps {
                    let k = i as f32 / steps as f32;
                    let m = 1.0 - k;
                    let f = |a: f32, b: f32, c: f32| a * m * m + 2.0 * b * m * k + c * k * k;
                    put(&mut out, Point::from_xy(f(last.x, c.x, p.x), f(last.y, c.y, p.y)));
                }
                last = p;
            }
            PathSegment::CubicTo(c, d, p) => {
                for i in 1..=steps {
                    let k = i as f32 / steps as f32;
                    let m = 1.0 - k;
                    let f = |a: f32, b: f32, c: f32, d: f32| a * m * m * m + 3.0 * b * m * m * k + 3.0 * c * m * k * k + d * k * k * k;
                    put(&mut out, Point::from_xy(f(last.x, c.x, d.x, p.x), f(last.y, c.y, d.y, p.y)));
                }
                last = p;
            }
            PathSegment::Close => {}
        }
    }
    out.retain(|l| l.len() >= 3);
    out
}
fn collect(g: &usvg::Group, out: &mut Vec<X>) {
    for n in g.children() {
        match n {
            usvg::Node::Group(g) => collect(g, out),
            usvg::Node::Path(p) if p.is_visible() => {
                let t = p.abs_transform();
                if let Some(f) = p.fill() {
                    let rule = if f.rule() == usvg::FillRule::EvenOdd { FillRule::EvenOdd } else { FillRule::NonZero };
                    out.push(X::from_polygons_with_fill_rule(&flatten(p.data(), t, 12), rule));
                } else if let Some(s) = p.stroke() {
                    let pen = Stroke { width: s.width().get(), ..Default::default() };
                    if let Some(o) = p.data().stroke(&pen, 4.0) {
                        out.push(X::from_polygons_with_fill_rule(&flatten(&o, t, 4), FillRule::NonZero));
                    }
                }
            }
            _ => {}
        }
    }
}
fn from_svg(data: &[u8]) -> Result<Logo, String> {
    let tree = usvg::Tree::from_data(data, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|_| "That SVG could not be read.")?;
    let mut parts = Vec::new();
    collect(tree.root(), &mut parts);
    finish(&X::batch_union(&parts)).ok_or_else(|| "That SVG has no filled shapes to use. Text must be turned into paths first.".into())
}

// --------------------------------------------------------------- pictures ---
fn picture(data: &[u8]) -> Result<image::DynamicImage, String> {
    use image::ImageDecoder;
    let bad = |_| "That file is not an image I can read. Use SVG, PNG or JPG.".to_string();
    let mut dec = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().map_err(|_| "That file could not be read.".to_string())?
        .into_decoder().map_err(bad)?;
    let turn = dec.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = image::DynamicImage::from_decoder(dec).map_err(bad)?;
    img.apply_orientation(turn);
    Ok(img)
}
struct Mask { w: usize, h: usize, on: Vec<bool> }
impl Mask {
    fn at(&self, x: isize, y: isize) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && self.on[y as usize * self.w + x as usize]
    }
}
/// True where the logo is. A picture with real transparency uses that; any
/// other uses darkness against the threshold.
fn mask(img: &image::DynamicImage, threshold: f64, invert: bool) -> Mask {
    let rgba = img.to_rgba8();
    let clear = rgba.pixels().filter(|p| p[3] < 128).count() as f64 / rgba.pixels().len().max(1) as f64;
    let by_alpha = clear > 0.02;
    let grey = image::GrayImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y);
        let a = p[3] as f64 / 255.0;
        let l = 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64;
        image::Luma([if by_alpha { p[3] } else { (l * a + 255.0 * (1.0 - a)).round() as u8 }])
    });
    let k = TRACE as f64 / grey.width().max(grey.height()) as f64;
    let size = |n: u32| ((n as f64 * k).round() as u32).max(1);
    let small = image::imageops::resize(&grey, size(grey.width()), size(grey.height()), image::imageops::FilterType::Lanczos3);
    let (w, h) = (small.width() as usize, small.height() as usize);
    let on = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| {
        // Middle value of the 3 x 3 round it, which drops specks.
        let mut v = [0u8; 9];
        for (i, s) in v.iter_mut().enumerate() {
            let (xx, yy) = ((x + i % 3).saturating_sub(1).min(w - 1), (y + i / 3).saturating_sub(1).min(h - 1));
            *s = small.get_pixel(xx as u32, yy as u32)[0];
        }
        v.sort_unstable();
        (if by_alpha { v[4] >= 128 } else { (v[4] as f64) < threshold * 255.0 }) != invert
    }).collect();
    let mut m = Mask { w, h, on };
    // Regions that meet only at a corner would make an edge shared by four
    // faces, which slicers reject; fill one pixel of every such pair.
    loop {
        let mut fill = Vec::new();
        for y in 0..m.h.saturating_sub(1) {
            for x in 0..m.w.saturating_sub(1) {
                let q = |dx: usize, dy: usize| m.on[(y + dy) * m.w + x + dx];
                if q(0, 0) && q(1, 1) && !q(1, 0) && !q(0, 1) { fill.push(y * m.w + x + 1); }
                if q(1, 0) && q(0, 1) && !q(0, 0) && !q(1, 1) { fill.push(y * m.w + x); }
            }
        }
        if fill.is_empty() { return m; }
        for i in fill { m.on[i] = true; }
    }
}
/// Closed outlines along pixel edges, straight runs merged, y up.
fn trace(m: &Mask) -> Loops {
    let mut next = std::collections::BTreeMap::new();
    for y in 0..m.h as isize {
        for x in 0..m.w as isize {
            if !m.at(x, y) { continue; }
            if !m.at(x, y - 1) { next.insert((x, y), (x + 1, y)); }
            if !m.at(x + 1, y) { next.insert((x + 1, y), (x + 1, y + 1)); }
            if !m.at(x, y + 1) { next.insert((x + 1, y + 1), (x, y + 1)); }
            if !m.at(x - 1, y) { next.insert((x, y + 1), (x, y)); }
        }
    }
    let mut out = Vec::new();
    while let Some((start, mut p)) = next.pop_first() {
        let mut l = vec![start];
        while p != start {
            l.push(p);
            match next.remove(&p) { Some(q) => p = q, None => break }
        }
        let n = l.len();
        out.push((0..n).filter(|&i| {
            let (a, b, c) = (l[(i + n - 1) % n], l[i], l[(i + 1) % n]);
            (b.0 - a.0) * (c.1 - b.1) != (b.1 - a.1) * (c.0 - b.0)
        }).map(|i| [l[i].0 as f64, -l[i].1 as f64]).collect());
    }
    out
}
fn from_picture(data: &[u8], threshold: f64, invert: bool) -> Result<Logo, String> {
    let m = mask(&picture(data)?, threshold, invert);
    if !m.on.iter().any(|x| *x) { return Err("Nothing to trace: move the threshold, or turn Invert on or off.".into()); }
    if m.on.iter().all(|x| *x) { return Err("The whole image traced as solid: move the threshold, or turn Invert on or off.".into()); }
    finish(&X::from_polygons_with_fill_rule(&trace(&m), FillRule::EvenOdd)).ok_or_else(|| "Nothing to trace in that image.".into())
}

/// The outline as an SVG, to go with the .scad in a download.
pub fn to_svg(l: &Logo) -> String {
    let h = 100.0 * l.aspect;
    let d: String = l.loops.iter().map(|q| {
        let p: Vec<String> = q.iter().map(|p| format!("{:.4} {:.4}", p[0] * 100.0 + 50.0, h / 2.0 - p[1] * 100.0)).collect();
        format!("M{} Z ", p.join(" L"))
    }).collect();
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 {h:.4}\" width=\"100\" height=\"{h:.4}\"><path fill-rule=\"evenodd\" d=\"{}\"/></svg>", d.trim_end())
}
