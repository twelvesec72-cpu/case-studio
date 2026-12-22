//! Screw-top canisters: does the lid screw on, do patterns meet, will it print?
use case_studio::{bins::TEXTURES, canister::{Can, Jar, STYLES, FLOOR}, logo, params::{self, P}, solid::M, stl, texture};
use std::collections::HashMap;
use std::sync::Arc;

fn jar(c: Can) -> Jar { Jar::new(c, None) }
fn bare() -> Can { Can { texture: "none".into(), words: String::new(), style: "plain".into(), ..Can::default() } }
fn clash(a: &M, b: &M) -> f64 { a.intersection(b).volume() }
fn art() -> Option<Arc<case_studio::model::Logo>> {
    Some(logo::load(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 30 20'><path d='M0 0H30V8H18V20H12V8H0Z'/></svg>", 0.5, false).unwrap().into())
}
/// Runs f on every item, on several threads.
fn all<T: Sync>(items: &[T], f: impl Fn(&T) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| while let Some(x) = items.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { f(x); }); });
}

#[test]
fn lid_screws_on() {
    let mut list = vec![];
    for inside in [25.0, 50.0, 90.0, 150.0] { for pitch in [3.0, 4.0, 6.0] { for (turns, gap) in [(1.5, 0.15), (2.0, 0.35), (4.0, 0.8)] { list.push(Can { inside, pitch, turns, gap, depth: 60.0, ..bare() }); } } }
    all(&list, |c| {
        let what = format!("{c:?}");
        let j = jar(c.clone());
        let (body, lid) = (j.placed("body"), j.placed("lid"));
        // Unscrewing: anticlockwise from above, rising by one pitch a turn. Never in the way.
        let at = |deg: f64, up: f64| clash(&body, &lid.rotate(0.0, 0.0, deg).translate(0.0, 0.0, up));
        let steps = (c.turns * 4.0) as i32 + 3;
        for k in 0..=steps { let t = k as f64 * 0.27; assert!(at(360.0 * t, c.pitch * t + 0.001) < 0.05, "sticks after {t} turns by {}: {what}", at(360.0 * t, c.pitch * t + 0.001)); }
        // The other way round it jams, straight up it holds all round, and sideways it stays put.
        assert!(at(-90.0, c.pitch / 4.0) > 5.0, "left-handed: {what}");
        assert!(at(0.0, c.pitch / 2.0) > 0.05 * c.pitch * c.inside * c.turns, "pulls off, {}: {what}", at(0.0, c.pitch / 2.0));
        assert!(clash(&body, &lid.translate(2.0 * c.gap + 0.3, 0.0, 0.001)) > 0.5, "rattles: {what}");
        // Down it rests on the shoulder.
        assert!(at(0.0, -0.1) / 0.1 > 60.0, "nothing to land on: {what}");
        // The quick test has the same threads.
        let (n, l) = (j.placed("test neck"), j.placed("test lid"));
        let (inner, outer) = (c.inside / 2.0 + c.wall - 0.5, c.inside / 2.0 + c.wall + 0.3 * c.pitch + c.gap + 0.5);
        let zone = |m: &M| m.intersection(&case_studio::solid::cylinder(outer, 200.0, 240).difference(&case_studio::solid::cylinder(inner, 200.0, 240)));
        assert!(clash(&n, &l.translate(0.0, 0.0, 0.001)) < 0.05 && zone(&n).difference(&body).volume() < 0.05 && zone(&l).difference(&lid).volume() < 0.05, "test rings differ: {what}");
        // Inside is as asked.
        let gauge = case_studio::solid::cylinder(c.inside / 2.0 - 0.02, c.depth, 96).translate(0.0, 0.0, FLOOR + 0.01);
        assert!(clash(&body, &gauge.difference(&M::cube(400.0, 400.0, 2.0 * (FLOOR + 2.0), true))) < 0.01, "narrower inside: {what}");
        assert!((j.size()[1] - lid.bounding_box().unwrap().max()[2]).abs() < 1e-6);
    });
}
/// Any lid on any container: made together or apart, it is the same lid and it fits.
#[test]
fn lids_swap() {
    let list: Vec<Can> = STYLES.iter().flat_map(|a| STYLES.iter().map(|b| Can { style: a.0.into(), lid_style: b.0.into(), ..Can::default() })).collect();
    all(&list, |c| {
        let what = format!("{} lid on {}", c.lid_style, c.style);
        let j = jar(c.clone());
        let (body, lid) = (j.placed("body"), j.placed("lid"));
        // As from a set of its own, and from one of another depth.
        let own = jar(Can { style: c.lid_style.clone(), lid_style: "match".into(), depth: 80.0, ..c.clone() });
        let other = own.printed("lid");
        assert!((other.volume() - lid.volume()).abs() < 1e-3 && other.difference(&j.printed("lid")).volume() < 0.01, "{what}: not the same lid");
        for t in [0.0, 0.4, 1.1, 1.9] { assert!(clash(&body, &lid.rotate(0.0, 0.0, 360.0 * t).translate(0.0, 0.0, c.pitch * t + 0.001)) < 0.05, "{what}: sticks after {t} turns"); }
        assert!(clash(&body, &lid.translate(0.0, 0.0, c.pitch / 2.0)) > 20.0, "{what}: pulls off");
        assert!(clash(&body, &lid.translate(0.0, 0.0, -0.1)) / 0.1 > 60.0, "{what}: nothing to land on");
        let far = |m: &M| m.bounding_box().unwrap().max()[0].max(-m.bounding_box().unwrap().min()[0]);
        assert!((j.size()[0] / 2.0 - far(&body).max(far(&lid))).abs() < 0.3, "{what}: size {:?}", j.size());
        for p in ["body", "lid"] { sound(&j, p); }
    });
}
/// Every pattern goes round without a seam, and without breaking through the wall.
#[test]
fn patterns_meet() {
    let mut list = vec![];
    for t in &TEXTURES[2..] { for (r, h, size) in [(20.0, 30.0, 5.0), (33.0, 28.0, 5.0), (60.0, 100.0, 9.0), (30.0, 150.0, 8.0)] { list.push((t.to_string(), r, h, size)); } }
    all(&list, |(t, r, h, size)| {
        let what = format!("{t} {r} {h} {size}");
        let mut v = params::defaults();
        for (k, x) in [("Texture", serde_json::json!(t)), ("Pattern_size", serde_json::json!(size)), ("Pattern_depth", serde_json::json!(0.8))] { v.insert(k.into(), x); }
        let cut = texture::wrapped(&P::new(&v), *r, *h, 1);
        assert_eq!(cut.len(), 2, "{what}");
        let tube = case_studio::solid::cylinder(*r, h + 4.0, 240).translate(0.0, 0.0, -h / 2.0 - 2.0);
        let gone = tube.intersection(&cut[0].union(&cut[1]));
        // Nothing deeper than it should be, and nothing beyond its height.
        let deep = clash(&gone, &case_studio::solid::cylinder(r - 0.86, *h, 240).translate(0.0, 0.0, -h / 2.0));
        assert!(deep < 0.01, "{what}: too deep, {deep}");
        let b = gone.bounding_box().unwrap();
        assert!(b.min()[2] > -h / 2.0 - 0.1 && b.max()[2] < h / 2.0 + 0.1, "{what}: too tall, {} {}", b.min()[2], b.max()[2]);
        // As much is cut in the slices at the back, where the ends meet, as in others.
        let slab = |w: f64, deg: f64| {
            clash(&gone, &M::cube(w, 2.0 * r, h + 9.0, true).translate(0.0, -*r, 0.0).rotate(0.0, 0.0, deg)) 
        };
        // Contour lines are never the same twice, but they carry straight on across the join.
        if t == "topographic" {
            let thin = |deg: f64| gone.intersection(&M::cube(0.1, 2.0 * r, h + 9.0, true).translate(0.0, -*r, 0.0).rotate(0.0, 0.0, deg));
            // The same lines at the same heights on either side of it.
            let (a, b) = (thin(179.9), thin(180.1).rotate(0.0, 0.0, -0.2));
            let (same, most) = (clash(&a, &b), a.volume().max(b.volume()));
            assert!(most > 0.05 && same > 0.7 * most, "{what}: seam, only {same} of {most} meets");
            return;
        }
        let slice = |deg: f64| slab(0.7 * size, deg);
        let some: Vec<f64> = (0..160).map(|k| slice(k as f64 * 1.7 - 136.0)).collect();
        let (lo, hi) = (some.iter().copied().fold(f64::MAX, f64::min), some.iter().copied().fold(0.0, f64::max));
        for d in [178.0, 179.0, 180.0, 181.0, 182.0] { let s = slice(d); assert!(s > lo * 0.75 && s < hi * 1.25, "{what}: seam, {s:.2} against {lo:.2} to {hi:.2}"); }
    });
}
/// Lettering and logos stay on the flat of the lid, clear of the lines, the right way round.
#[test]
fn lids_are_marked() {
    let mut list = vec![];
    for (style, _, _) in STYLES { for place in ["centre", "edge"] { for (words, words2) in [("Screws", ""), ("Nuts & Bolts", "M3 to M8"), ("A very long name for a small canister lid", "and more of it down here"), ("i", ""), ("", "Below")] { for logo in [false, true] { for inside in [25.0, 60.0] {
        list.push((Can { style: style.into(), place: place.into(), words: words.into(), words2: words2.into(), inside, mark: "inlay".into(), ..bare() }, logo));
    } } } } }
    all(&list, |(c, l)| {
        let j = Jar::new(c.clone(), if *l { art() } else { None });
        if !j.marked() { assert!(!*l && c.words.is_empty() && c.place == "centre"); return; }
        let what = format!("{c:?} logo {l}");
        let (ink, lid) = (j.placed("inlay"), j.placed("lid"));
        assert!(ink.volume() > 2.0, "{what}");
        assert!(clash(&ink, &lid) < 0.02, "{what}: inlay and lid overlap");
        // Filled in, the lid is just as if it had no lettering: nothing hangs over a line or the edge.
        let blank = Jar::new(Can { words: String::new(), words2: String::new(), ..c.clone() }, None).placed("lid");
        assert!((ink.volume() + lid.volume() - blank.volume()).abs() < 0.05, "{what}: runs off the flat");
        // Raised lettering leaves the same shape standing.
        let up = Jar::new(Can { mark: "raised".into(), ..c.clone() }, j.logo.clone()).placed("lid");
        assert!(up.volume() < blank.volume() - 1.0 && up.volume() > blank.volume() * 0.8, "{what}");
        // The top line reads upright: an L has its foot at the front, to the right.
        let _ = up;
    });
    for place in ["centre", "edge"] {
        let ink = Jar::new(Can { words: "L".into(), place: place.into(), letters: 12.0, mark: "inlay".into(), ..bare() }, None).placed("inlay");
        let b = ink.bounding_box().unwrap();
        let mid = [0, 1].map(|k| (b.min()[k] + b.max()[k]) / 2.0);
        let part = |x: f64, y: f64| clash(&ink, &M::cube(50.0, 50.0, 400.0, true).translate(mid[0] + 25.0 * x, mid[1] + 25.0 * y, 0.0));
        assert!(part(-1.0, 1.0) > 1.0 && part(1.0, -1.0) > 1.0 && part(1.0, 1.0) < 0.6, "{place}: {} {} {}", part(-1.0, 1.0), part(1.0, -1.0), part(1.0, 1.0));
        assert!(place == "centre" || mid[1] > 10.0);
    }
}
/// Closed, in one piece, and nothing that needs supports.
fn sound(j: &Jar, part: &str) {
    let what = format!("{part} of {:?}, logo {}", j.c, j.logo.is_some());
    let m = j.printed(part);
    assert!(m.status().is_ok() && m.volume() > 1.0, "{what}");
    if part != "inlay" { assert_eq!(m.decompose().len(), 1, "loose pieces: {what}"); }
    let low = m.bounding_box().unwrap().min()[2] as f32;
    assert!(low.abs() < 1e-3, "off the bed by {low}: {what}");
    let tr = stl::tris(&m);
    let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
    let mut over = 0.0;
    for t in &tr.0 {
        let k = t.map(|v| v.map(|x| (x + 0.0).to_bits()));
        for i in 0..3 { *edges.entry((k[i], k[(i + 1) % 3])).or_default() += 1; *edges.entry((k[(i + 1) % 3], k[i])).or_default() -= 1; }
        let n = stl::Tris::normal(t);
        if n[2] < -0.76 && t.iter().all(|v| v[2] > low + 0.05) {
            let (a, c) = ([0, 1, 2].map(|i| (t[1][i] - t[0][i]) as f64), [0, 1, 2].map(|i| (t[2][i] - t[0][i]) as f64));
            over += ((a[1] * c[2] - a[2] * c[1]).powi(2) + (a[2] * c[0] - a[0] * c[2]).powi(2) + (a[0] * c[1] - a[1] * c[0]).powi(2)).sqrt() / 2.0;
        }
    }
    assert!(edges.values().all(|n| *n == 0), "open edges: {what}");
    // On the lid that leaves the roofs of the sunk lettering, 0.8 mm off the bed.
    if part == "body" && j.c.texture == "none" || part.starts_with("test") { assert!(over < 3.0, "{over:.1} mm² overhangs: {what}"); }
    if part == "lid" && !j.marked() && !j.c.lid_texture { let few = j.outer() * 6.3 * 0.25 * 2.0; assert!(over < few, "{over:.1} mm² overhangs: {what}"); }
}
#[test]
fn prints() {
    let mut list = vec![];
    for (style, _, _) in STYLES {
        for (inside, depth) in [(25.0, 20.0), (50.0, 45.0), (50.0, 130.0), (110.0, 40.0)] { for straight in [false, true] { list.push(Can { style: style.into(), inside, depth, straight, ..bare() }); } }
        for mark in ["raised", "engraved", "inlay"] { list.push(Can { style: style.into(), mark: mark.into(), ..Can::default() }); }
    }
    for t in TEXTURES { list.push(Can { texture: t.into(), lid_texture: true, ..Can::default() }); list.push(Can { texture: t.into(), lid_texture: true, place: "edge".into(), words2: "M4".into(), inside: 80.0, pattern_size: 9.0, style: "grease tin".into(), ..Can::default() }); }
    for n in ["inside", "depth", "wall", "pitch", "turns", "gap", "pattern_size", "letters", "logo_size"] {
        let r = Can::range(n);
        for v in [*r.start(), *r.end()] { let mut c = Can { depth: 60.0, ..Can::default() }.to_json(); c[n] = v.into(); list.push(Can::from_json(&c)); }
    }
    let made = std::sync::atomic::AtomicUsize::new(0);
    all(&list, |c| {
        let j = jar(c.clone());
        if j.check().is_err() { return; }
        for p in j.parts().into_iter().chain(["test neck", "test lid"]) { sound(&j, p); made.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    });
    println!("{made:?} parts of {} canisters", list.len());
}
/// Random settings: nothing upsets the engine, and everything comes out whole.
#[test]
fn anything_goes() {
    let seeds: Vec<u64> = (0..90).collect();
    let made = std::sync::atomic::AtomicUsize::new(0);
    all(&seeds, |seed| {
        let mut x = (seed + 1).wrapping_mul(0x9E3779B97F4A7C15) | 1;
        let mut r = |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as usize % n };
        let words = ["Screws", "M3", "", "O", "WWWWWWWWWWWWWWWW", "10mm (deep)", "Größe Ø 7", "i.j;:!", "Fuses & \"B\"", "漢字"];
        let c = Can { style: STYLES[r(6)].0.into(), lid_style: if r(2) == 0 { "match" } else { STYLES[r(6)].0 }.into(), texture: TEXTURES[r(13)].into(), lid_texture: r(2) == 0, straight: r(3) == 0, place: ["centre", "edge"][r(2)].into(), mark: ["raised", "engraved", "inlay"][r(3)].into(),
            font: ["Sans Bold", "Sans", "Serif Bold", "Mono Bold"][r(4)].into(), words: words[r(10)].into(), words2: words[r(10)].into(), inside: 25.0 + r(80) as f64, depth: 15.0 + r(100) as f64, wall: 1.6 + r(25) as f64 / 10.0,
            pitch: 3.0 + r(7) as f64 / 2.0, turns: 1.5 + r(6) as f64 / 2.0, gap: 0.15 + r(14) as f64 / 20.0, pattern_size: 3.0 + r(23) as f64 / 2.0, letters: 4.0 + r(30) as f64, logo_size: 8.0 + r(80) as f64 };
        let j = Jar::new(c, if r(2) == 0 { art() } else { None });
        if j.check().is_err() { return; }
        for p in j.parts() { sound(&j, p); }
        assert!(clash(&j.placed("body"), &j.placed("lid").translate(0.0, 0.0, 0.001)) < 0.05, "{:?}", j.c);
        made.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    println!("{made:?} made");
}
#[test]
fn remembers() {
    let c = Can { inside: 80.0, lid_style: "piston".into(), words: "Größe".into(), lid_texture: true, texture: "voronoi".into(), ..Can::default() };
    assert_eq!(Can::from_json(&c.to_json()), c);
    assert_eq!(Can::from_json(&serde_json::json!({"inside": 999, "style": "x", "straight": 3})), Can::default());
}
