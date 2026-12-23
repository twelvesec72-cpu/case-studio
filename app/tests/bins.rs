//! Stackable bins: do sizes mix, do the loose parts fit, will it print?
use case_studio::{bins::{Bin, UNIT, FOOT_HIGH}, solid::{union, M}, stl};
use std::collections::HashMap;

fn bin(wide: f64, deep: f64) -> Bin { Bin { wide, deep, style: "plain".into(), texture: "none".into(), ..Bin::default() } }
fn at(m: &M, i: f64, j: f64, z: f64) -> M { m.translate(i * UNIT, j * UNIT, z) }
fn clash(a: &M, b: &M) -> f64 { a.intersection(b).volume() }
fn whole(b: &Bin) -> M { union(&[b.placed("bin"), b.placed("feet")]) }
/// Resting where it should: it drops on without touching, cannot sink, and
/// catches if pushed any way at all.
fn rests(under: &M, top: &M, z: f64, what: &str) {
    assert!(clash(under, &top.translate(0.0, 0.0, z + 0.01)) < 0.02, "{what}: overlaps by {}", clash(under, &top.translate(0.0, 0.0, z + 0.01)));
    let flat = clash(under, &top.translate(0.0, 0.0, z - 0.2)) / 0.2;
    assert!(flat > 60.0, "{what}: rests on only {flat:.0} mm²");
    for (x, y) in [(0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7)] {
        assert!(clash(under, &top.translate(x, y, z + 0.01)) > 1.0, "{what}: slides towards {x}, {y}");
    }
}
/// Is the middle of the top bin inside the area it rests on?
fn steady(under: &M, top: &M, z: f64, mid: [f64; 2], what: &str) {
    let touch = under.intersection(&top.translate(0.0, 0.0, z - 0.1));
    let (v, _, _) = touch.to_mesh_f64();
    let n = v.len() / touch.num_vert();
    let pts: Vec<[f64; 2]> = v.chunks(n).map(|p| [p[0], p[1]]).collect();
    // No direction in which every resting point lies behind the middle.
    for a in 0..72 {
        let (s, c) = (a as f64 * 5.0f64).to_radians().sin_cos();
        let far = pts.iter().map(|p| (p[0] - mid[0]) * c + (p[1] - mid[1]) * s).fold(f64::MIN, f64::max);
        assert!(far > 2.0, "{what}: tips over towards {}°", a * 5);
    }
}

#[test]
fn every_size_stacks_on_every_other() {
    let h = 50.0;
    let mut n = 0;
    for front in ["open", "closed"] {
        let make = |w, d| Bin { front: front.into(), ..bin(w, d) };
        for (w, d) in [(1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (2.0, 2.0), (3.0, 2.0), (2.0, 3.0), (3.0, 3.0), (4.0, 2.0)] {
            let top = whole(&make(w, d));
            // On its own size, and on single-square-wide bins side by side.
            rests(&whole(&make(w, d)), &top, h, &format!("{front} {w}x{d} on itself"));
            steady(&whole(&make(w, d)), &top, h, [w * UNIT / 2.0, d * UNIT / 2.0], &format!("{front} {w}x{d} on itself"));
            let one = whole(&make(1.0, d));
            let row = union(&(0..w as i64).map(|i| at(&one, i as f64, 0.0, 0.0)).collect::<Vec<_>>());
            rests(&row, &top, h, &format!("{front} {w}x{d} on a row of singles"));
            // Smaller ones on this, in every place they can go.
            for (sw, sd) in [(1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (2.0, 2.0)] {
                if sw > w || sd > d || (sw, sd) == (w, d) { continue; }
                let small = whole(&make(sw, sd));
                for i in 0..=(w - sw) as i64 { for j in 0..=(d - sd) as i64 {
                    // A sloped front carries nothing over its front row, unless it is reached from behind.
                    if front == "open" && d > 1.0 && j == 0 && sd < d { continue; }
                    // Supports run front to back: in the middle row of a closed bin, one square deep still has both sides.
                    let what = format!("{front} {sw}x{sd} at {i},{j} on {w}x{d}");
                    let s = at(&small, i as f64, j as f64, 0.0);
                    rests(&top, &s, h, &what);
                    steady(&top, &s, h, [(i as f64 + sw / 2.0) * UNIT, (j as f64 + sd / 2.0) * UNIT], &what);
                    n += 1;
                } }
            }
        }
    }
    let full = whole(&Bin { support: "full".into(), ..bin(3.0, 2.0) });
    for i in 0..3 { rests(&full, &at(&whole(&bin(1.0, 2.0)), i as f64, 0.0, 0.0), h, "on full dividers"); }
    println!("{n} smaller-on-larger places");
}
/// The look of a bin makes no difference to stacking, nor to what is loose in it.
#[test]
fn styles_mix() {
    let all: Vec<Bin> = case_studio::bins::STYLES.iter().map(|s| Bin { style: s.0.into(), ..bin(2.0, 2.0) }).collect();
    let made: Vec<M> = all.iter().map(whole).collect();
    let plain = whole(&bin(2.0, 2.0));
    for (b, m) in all.iter().zip(&made) {
        rests(&plain, m, 50.0, &format!("{} on plain", b.style));
        rests(m, &plain, 50.0, &format!("plain on {}", b.style));
        let (lo, hi) = (m.bounding_box().unwrap().min(), m.bounding_box().unwrap().max());
        assert!(lo[0] >= 0.249 && lo[1] >= 0.249 && hi[0] <= 79.751 && hi[1] <= 79.751, "{} sticks out: {lo:?} {hi:?}", b.style);
        for front in ["open", "closed"] { for wide in [1.0, 2.0] {
            let b = Bin { front: front.into(), wide, ..b.clone() };
            let (body, plate) = (b.placed("bin"), b.placed("nameplates"));
            let up = |z: f64| clash(&body, &plate.translate(0.0, 0.0, z));
            assert!(up(0.0) < 0.02 && (0.3..12.0).contains(&up(1.5)) && up(b.plate_height) < 0.02, "{} plate: {} {} {}", b.style, up(0.0), up(1.5), up(b.plate_height));
            assert!(plate.bounding_box().unwrap().min()[1] >= 0.25);
            assert!(clash(&body, &b.placed("mat").translate(0.0, 0.0, 0.01)) < 0.02 && clash(&body, &b.placed("feet").translate(0.0, 0.0, -0.01)) < 0.02, "{} soft parts", b.style);
        } }
    }
}
/// Random settings: every bin comes out in one piece, and nothing upsets the engine
/// (which would end the whole program, so this test would not get to its end).
#[test]
fn anything_goes() {
    use case_studio::bins::{DESIGNS, STYLES, TEXTURES};
    let ends: Vec<_> = (0..6u64).map(|n| std::thread::spawn(move || for seed in (n..150).step_by(6) {
        let mut x = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
        let mut r = |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as usize % n };
        let names = ["Washers", "M3", "Lug Nuts, Hose Clamps, 5/16-18", "", "O", "WWWWWWWWWWWWWWWW", "10mm (deep)", "Größe Ø 7", "i.j;:!", "Gasket #4 & \"B\""];
        let b = Bin { style: STYLES[r(6)].0.into(), texture: TEXTURES[r(13)].into(), front: ["open", "closed"][r(2)].into(), mount: ["none", "cleat", "screws"][r(3)].into(), plate_design: DESIGNS[r(7)].0.into(), scoop: r(2) == 0, scoop_size: 5.0 + r(36) as f64, rail: 1.0 + r(6) as f64, screw: 3.0 + r(21) as f64 / 10.0, support: ["none", "rib", "full"][r(3)].into(),
            plate: ["slide", "slide", "built", "none"][r(4)].into(), letter_style: ["raised", "engraved", "inlay"][r(3)].into(), font: ["Sans Bold", "Sans", "Serif Bold", "Mono Bold"][r(4)].into(),
            names: names[r(10)].into(), wide: 1.0 + r(4) as f64, deep: 1.0 + r(4) as f64, height: 25.0 + r(26) as f64 * 5.0, front_height: 12.0 + r(40) as f64, wall: 1.6 + r(15) as f64 / 10.0,
            pattern_size: 3.0 + r(23) as f64 / 2.0, plate_height: 8.0 + r(23) as f64, letters: 4.0 + r(41) as f64 / 2.0, mat_ribs: r(2) == 0, ..Bin::default() };
        if b.check().is_err() { continue; }
        for p in b.parts() {
            let m = b.printed(p);
            assert!(!m.is_empty(), "no {p}: {b:?}");
            if p == "bin" { assert_eq!(m.decompose().len(), 1, "loose pieces: {b:?}"); }
        }
        if let Some([a, c]) = b.two_tone() { assert!(!a.is_empty() && !c.is_empty()); }
    })).collect();
    for e in ends { e.join().unwrap(); }
}
/// Bins on a wall strip: they go on by lifting, stay on, and still stack.
#[test]
fn hangs() {
    use case_studio::bins::LIFT;
    let back = |m: &M| m.bounding_box().unwrap().max()[1];
    for (w, d, h, style) in [(1.0, 1.0, 25.0, "plain"), (1.0, 2.0, 50.0, "service station"), (2.0, 2.0, 50.0, "stamped"), (3.0, 3.0, 90.0, "riveted")] {
        let b = Bin { mount: "cleat".into(), style: style.into(), height: h, front_height: 16.0, plate_height: 8.0, rail: 4.0, ..bin(w, d) };
        let what = format!("{w}x{d}x{h} {style}");
        let (body, strip) = (b.placed("bin"), b.placed("cleat"));
        assert!((back(&strip) - back(&body)).abs() < 0.001, "{what}: the back is not flat on the wall");
        // Anywhere along a longer strip, also hanging over its end.
        for i in [0.0, 0.13, 0.5, 0.77, 1.0, 4.0 - w, 4.4 - w] {
            let on = |x: f64, y: f64, z: f64| clash(&strip, &body.translate(i * UNIT + x, y, z));
            assert!(on(0.0, 0.0, 0.01) < 0.02, "{what}: hangs crooked, {}", on(0.0, 0.0, 0.01));
            assert!(on(0.0, 0.0, -0.2) / 0.2 > 35.0 * w, "{what}: hangs on only {} mm²", on(0.0, 0.0, -0.2) / 0.2);
            assert!(on(0.0, -1.0, 0.01) > 5.0 * w, "{what}: pulls straight off");
            for k in 0..=20 { assert!(on(k as f64 * 2.3, 0.0, 0.01) < 0.02, "{what}: sticks sliding along at {k}"); }
            // Off: up, then out. Nothing in the way at any point.
            for k in 0..=9 { assert!(on(0.0, 0.0, LIFT * k as f64 / 9.0 + 0.01) < 0.02, "{what}: sticks going up at {k}"); }
            for k in 0..=9 { assert!(on(0.0, -k as f64, LIFT) < 0.02, "{what}: sticks coming out at {k}"); }
        }
        assert!(clash(&body, &b.placed("mat").translate(0.0, 0.0, 0.01)) < 0.02);
        assert!(b.printed("cleat").decompose().len() == 1);
        // The fins touch the bin at both ends only, and never stick out of its back.
        let (fins, n) = (b.fins(), b.fins().decompose().len());
        assert!(n >= 4 && clash(&fins, &body) < 0.1 * n as f64, "{what}: fins sunk into the bin");
        assert!(back(&fins) < back(&body) - 0.3 && b.printed("bin").decompose().len() == 1);
        for f in fins.decompose() { for z in [0.05, -0.05] { assert!(clash(&f.translate(0.0, 0.0, z), &body) > 0.005, "{what}: a fin holds nothing up"); } }
        // With others above and below, also while hanging.
        let other = whole(&bin(w, d));
        rests(&whole(&b), &other, h, &format!("{what}: under a plain one"));
        rests(&other, &whole(&b), 50.0, &format!("{what}: on a plain one"));
        assert!(clash(&strip, &other.translate(0.0, 0.0, h)) < 0.01, "{what}: strip in the way of the bin above");
    }
    // Lock screws: the driver gets in, the head sinks in, and wherever the bin hangs
    // at least one of the two screws bites clean plastic and stops short of the wall.
    for w in [1.0, 2.0, 3.0] { for (f, h) in [(22.0, 50.0), (12.0, 30.0), (60.0, 78.0)] { for screw in [3.0, 5.0] {
        let b = Bin { mount: "cleat".into(), height: h, front_height: f, plate_height: 8.0, rail: 6.0, screw, ..bin(w, 2.0) };
        assert!(b.locks());
        let (body, strip, wall) = (b.placed("bin"), b.placed("cleat"), 80.0 - 0.25);
        let rod = |x: f64, r: f64, y0: f64, y1: f64| case_studio::solid::cylinder(r, y1 - y0, 48).rotate(-90.0, 0.0, 0.0).translate(x, y0, h - 11.7);
        for x in [11.2, w * UNIT - 11.2] {
            assert!(clash(&body, &rod(x, 1.5, -5.0, 85.0)) < 0.01 && clash(&body, &rod(x, 4.0, -5.0, wall - 6.5)) < 0.01, "lock screw blocked");
            assert!(clash(&body, &rod(x, 2.9, wall - 6.5, wall - 4.9)) > 5.0, "nothing for the lock screw's head");
        }
        for k in 0..=80 {
            let bites = [11.2, w * UNIT - 11.2].map(|x| clash(&strip, &rod(x + k as f64, 1.4, wall - 4.6, wall - 0.5)) / (std::f64::consts::PI * 1.96 * 4.1));
            assert!(bites[0].max(bites[1]) > 0.9, "no lock at {k}: {bites:?}");
        }
    } } }
    for b in [Bin { front: "closed".into(), ..bin(1.0, 1.0) }, Bin { height: 39.0, front_height: 22.0, ..bin(1.0, 1.0) }] { let b = Bin { mount: "cleat".into(), ..b }; assert!(b.check().is_ok() && !b.locks()); }
    assert!(Bin { mount: "cleat".into(), ..Bin::default() }.test_piece().locks());
    // Screws: a straight way in for the driver, over the front, and right through the back.
    for w in [1.0, 2.0, 3.0] { for (f, h) in [(22.0, 50.0), (12.0, 30.0), (60.0, 78.0)] {
        let b = Bin { mount: "screws".into(), height: h, front_height: f, plate_height: 8.0, ..bin(w, 2.0) };
        b.check().unwrap();
        let body = b.placed("bin");
        let xs = if w == 1.0 { vec![11.2, 28.8] } else { (0..w as i64).map(|i| i as f64 * UNIT + 20.0).collect() };
        for x in xs {
            let rod = |r: f64, y0: f64, y1: f64| case_studio::solid::cylinder(r, y1 - y0, 48).rotate(-90.0, 0.0, 0.0).translate(x, y0, h - 12.0);
            assert!(clash(&body, &rod(2.0, -5.0, 85.0)) < 0.01, "screw blocked at {x}");
            assert!(clash(&body, &rod(4.0, -5.0, 74.0)) < 0.01, "driver blocked at {x}");
            assert!(clash(&body, &rod(3.5, 74.0, 80.0)) > 20.0, "nothing for the head at {x}");
        }
    } }
    for b in [Bin { front: "closed".into(), mount: "screws".into(), ..bin(1.0, 1.0) }, Bin { height: 35.0, mount: "screws".into(), ..bin(1.0, 1.0) }] { assert!(b.check().is_err()); }
}
/// Every nameplate design fits the slot, stays inside the front, and keeps its letters off its lines.
#[test]
fn plate_designs() {
    for (design, _, _) in case_studio::bins::DESIGNS { for (wide, plate_height) in [(1.0, 8.0), (1.0, 14.0), (2.0, 14.0), (3.0, 24.0)] { for names in ["Washers", "Wg", "Hose Clamps and More"] {
        let b = Bin { plate_design: design.into(), plate_height, front_height: 30.0, letters: 24.0, names: names.into(), ..bin(wide, 1.0) };
        let what = format!("{design} {wide} {plate_height} {names}");
        let (body, plate) = (b.placed("bin"), b.placed("nameplates"));
        let up = |z: f64| clash(&body, &plate.translate(0.0, 0.0, z));
        assert!(up(0.0) < 0.02 && up(plate_height) < 0.02 && (0.3..12.0).contains(&up(1.5)), "{what}: {} {} {}", up(0.0), up(1.5), up(plate_height));
        assert!(plate.bounding_box().unwrap().min()[1] >= 0.25, "{what}: sticks out");
        // Letters and trim apart are as much as both together, unless they touch.
        let only = |names: &str, design: &str| Bin { names: names.into(), plate_design: design.into(), ..b.clone() }.nameplate(names).0.volume();
        let bare = only("", "plain");
        let trim = only("", design) - bare;
        assert!(design == "match" || design == "plain" || trim > 1.0, "{what}: no trim");
        let art = b.lettering_volume(names);
        assert!((b.nameplate(names).0.volume() - bare - trim - art).abs() < 0.01, "{what}: letters touch the border");
    } } }
}
/// Built-in names read the right way round, raised or engraved.
#[test]
fn built_in_names() {
    for (design, _, _) in case_studio::bins::DESIGNS {
        let make = |style: &str| Bin { plate: "built".into(), plate_design: design.into(), letter_style: style.into(), names: "LFR 7".into(), letters: 9.0, ..bin(2.0, 1.0) };
        // The flat second-colour part has the true shape; look at its outer skin.
        let skin = make("inlay").placed("letters").intersection(&M::cube(200.0, 0.3, 200.0, false));
        let all = skin.volume();
        assert!(all > 0.5);
        let (raised, engraved) = (clash(&make("raised").placed("bin"), &skin), clash(&make("engraved").placed("bin"), &skin));
        // Raised rivets are domes, so they do not reach the skin all over.
        assert!(raised > all * 0.85, "{design}: raised covers {raised} of {all}");
        assert!(engraved < all * 0.2, "{design}: engraving leaves {engraved} of {all}");
    }
}
/// A scoop leaves no corner at the front, takes the place of the mat, and changes nothing else.
#[test]
fn scoops() {
    for front in ["open", "closed"] { for (w, d, r) in [(1.0, 1.0, 40.0), (2.0, 2.0, 18.0), (3.0, 2.0, 8.0)] {
        let flat = Bin { front: front.into(), ..bin(w, d) };
        let b = Bin { scoop: true, scoop_size: r, ..flat.clone() };
        assert!(!b.parts().contains(&"mat") && flat.parts().contains(&"mat"));
        let r = b.scoop_radius();
        let (body, was) = (b.placed("bin"), flat.placed("bin"));
        assert!(was.difference(&body).volume() < 0.01, "a scoop only adds");
        // Between walls, the corner is filled up to a quarter circle and no further.
        let x = UNIT / 2.0;
        let slice = |m: &M| m.intersection(&M::cube(1.0, 200.0, 200.0, false).translate(x, 0.0, 0.0)).volume();
        let want = r * r * (1.0 - std::f64::consts::PI / 4.0);
        assert!((slice(&body) - slice(&was) - want).abs() < want * 0.01 + 0.05, "{front} {w}x{d}: {} not {want}", slice(&body) - slice(&was));
        rests(&whole(&b), &whole(&flat), 50.0, "on a scoop bin");
        rests(&whole(&flat), &whole(&b), 50.0, "scoop bin on top");
        let plate = b.placed("nameplates");
        assert!(clash(&body, &plate) < 0.02 && clash(&body, &plate.translate(0.0, 0.0, b.plate_height)) < 0.02);
    } }
}
#[test]
fn neighbours_do_not_touch() {
    let a = whole(&bin(2.0, 2.0));
    for (i, j) in [(2.0, 0.0), (0.0, 2.0)] { assert!(clash(&a, &at(&a, i, j, 0.0)) == 0.0); assert!(clash(&a, &at(&a, i - 0.02, j, 0.0)) + clash(&a, &at(&a, i, j - 0.02, 0.0)) > 0.5); }
}
#[test]
fn loose_parts_fit() {
    for front in ["open", "closed"] { for (w, d) in [(1.0, 1.0), (2.0, 2.0), (3.0, 3.0)] { for support in ["none", "rib", "full"] { for style in ["raised", "engraved", "inlay"] {
        let b = Bin { front: front.into(), support: support.into(), letter_style: style.into(), ..bin(w, d) };
        let what = format!("{front} {w}x{d} {support} {style}");
        let body = b.placed("bin");
        let plate = b.placed("nameplates");
        // Home it only presses on its ridge; on the way it has to click past.
        let up = |z: f64| clash(&body, &plate.translate(0.0, 0.0, z));
        assert!(up(0.0) < 0.02, "{what}: plate overlaps by {}", up(0.0));
        assert!((0.3..12.0).contains(&up(1.5)), "{what}: plate click {}", up(1.5));
        assert!(up(b.plate_height) < 0.02, "{what}: plate cannot leave");
        assert!(clash(&body, &plate.translate(0.0, -1.0, 0.0)) > 1.0, "{what}: plate falls out forwards");
        assert!(plate.bounding_box().unwrap().min()[1] >= 0.25, "{what}: letters stick out past the front");
        assert!(clash(&body, &b.placed("mat").translate(0.0, 0.0, 0.01)) < 0.02, "{what}: mat");
        assert!(clash(&body, &b.placed("feet").translate(0.0, 0.0, -0.01)) < 0.02, "{what}: feet {}", clash(&body, &b.placed("feet")));
        assert!(clash(&body, &b.placed("feet").translate(0.0, 0.0, -1.0)) > 0.5, "{what}: feet fall out");
        if style == "inlay" { assert!(clash(&plate, &b.placed("letters")) < 0.01); }
    } } } }
}
/// Closed, one piece, thick enough, and nothing that needs supports.
#[test]
fn prints() {
    let mut all = vec![];
    for t in case_studio::bins::TEXTURES { all.push(Bin { texture: t.into(), ..bin(2.0, 2.0) }); all.push(Bin { texture: t.into(), front: "closed".into(), pattern_size: 9.0, ..bin(1.0, 3.0) }); all.last_mut().unwrap().texture = t.into(); }
    for (style, _, _) in case_studio::bins::STYLES { for (w, d, height) in [(1.0, 1.0, 50.0), (2.0, 2.0, 50.0), (2.0, 3.0, 90.0), (3.0, 2.0, 32.0)] { for front in ["open", "closed"] {
        all.push(Bin { style: style.into(), front: front.into(), height, ..bin(w, d) });
    } } }
    for (design, _, _) in case_studio::bins::DESIGNS { for plate in ["slide", "built"] { for letter_style in ["raised", "engraved", "inlay"] { for (wide, plate_height, names) in [(1.0, 8.0, "M3"), (2.0, 14.0, "Washers"), (3.0, 30.0, "")] {
        all.push(Bin { plate_design: design.into(), plate: plate.into(), letter_style: letter_style.into(), plate_height, names: names.into(), front_height: 40.0, ..bin(wide, 1.0) });
    } } } }
    for r in [5.0, 18.0, 40.0] { for front in ["open", "closed"] { for support in ["rib", "full"] { all.push(Bin { scoop: true, scoop_size: r, support: support.into(), front: front.into(), ..bin(2.0, 2.0) }); } } }
    for mount in ["cleat", "screws"] { for (style, _, _) in case_studio::bins::STYLES { for (w, d) in [(1.0, 1.0), (2.0, 2.0), (3.0, 2.0)] {
        all.push(Bin { mount: mount.into(), style: style.into(), rail: w, ..bin(w, d) });
    } } }
    all.push(Bin { mount: "cleat".into(), height: 25.0, front_height: 12.0, plate_height: 8.0, ..bin(1.0, 1.0) });
    for p in ["slide", "built", "none"] { for s in ["raised", "engraved", "inlay"] { for f in ["open", "closed"] {
        all.push(Bin { plate: p.into(), letter_style: s.into(), front: f.into(), names: "Größe M3, Nuts & bolts, 1/4\"".into(), ..bin(2.0, 1.0) });
    } } }
    for (n, ends) in ["height", "front_height", "wall", "plate_height", "letters", "mat_thick", "stack_gap", "plate_gap", "mat_gap", "wide", "deep"].map(|n| (n, Bin::range(n))) {
        for v in [*ends.start(), *ends.end()] {
            let mut j = Bin { height: 150.0, front_height: 60.0, ..bin(2.0, 2.0) }.to_json();
            j[n] = v.into();
            all.push(Bin::from_json(&j));
        }
    }
    all.push(Bin { feet: false, mat_ribs: false, names: String::new(), ..Bin::default() });
    let mut made = 0;
    for b in &all {
        if b.check().is_err() { continue; }
        for p in b.parts() {
            let m = b.printed(p);
            let what = format!("{p} of {b:?}");
            assert!(m.status().is_ok() && m.volume() > 1.0, "{what}");
            if p == "bin" { assert_eq!(m.decompose().len(), 1, "loose pieces: {what}"); }
            let tr = stl::tris(&m);
            let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
            let key = |v: [f32; 3]| v.map(|x| (x + 0.0).to_bits());
            let low = tr.0.iter().flatten().map(|v| v[2]).fold(f32::MAX, f32::min);
            let mut over = 0.0;
            for t in &tr.0 {
                let k = t.map(key);
                assert!(k[0] != k[1] && k[1] != k[2] && k[2] != k[0], "flat triangle: {what}");
                for i in 0..3 { *edges.entry((k[i], k[(i + 1) % 3])).or_default() += 1; *edges.entry((k[(i + 1) % 3], k[i])).or_default() -= 1; }
                let n = stl::Tris::normal(t);
                // Steeper than 45 degrees, off the bed. The lower lips of rivets hang over by only 0.6 mm,
                // and two-colour letters are filled by the second colour.
                if n[2] < -0.75 && t.iter().all(|v| v[2] > low + 0.05) {
                    let (a, c) = ([0, 1, 2].map(|i| (t[1][i] - t[0][i]) as f64), [0, 1, 2].map(|i| (t[2][i] - t[0][i]) as f64));
                    over += ((a[1] * c[2] - a[2] * c[1]).powi(2) + (a[2] * c[0] - a[0] * c[2]).powi(2) + (a[0] * c[1] - a[1] * c[0]).powi(2)).sqrt() / 2.0;
                }
            }
            assert!(edges.values().all(|n| *n == 0), "open edges: {what}");
            // Only the small roofs of the sockets and foot holes, which bridge.
            let allowed = if p == "bin" { b.wide * b.deep * 8.0 * (6.8 + 2.0 * b.stack_gap) * (1.2 + 2.0 * b.stack_gap) + 4.0 * 67.0 + if b.plate == "built" { if b.letter_style == "inlay" { 400.0 } else { 6.0 } } else { 5.0 } + if b.style == "riveted" { 0.05 * b.height * (b.wide + 2.0 * b.deep) } else { 0.0 } } else { 30.0 };
            let allowed = allowed + if p == "bin" && b.cleat() { b.wide * UNIT * 0.9 } else { 0.0 } + if b.mounted() { 12.0 * b.wide.max(2.0) } else { 0.0 };
            // The second colour is held up by the bin round it.
            if b.texture == "none" && !(p == "letters" && b.plate == "built") { assert!(over < allowed, "{over:.0} mm² overhangs, {allowed:.0} allowed: {what}"); }
            made += 1;
        }
    }
    println!("{made} parts of {} bins; foot {FOOT_HIGH}", all.len());
}
#[test]
fn remembers() {
    let b = Bin { wide: 3.0, names: "A, B".into(), feet: false, texture: "voronoi".into(), ..Bin::default() };
    assert_eq!(Bin::from_json(&b.to_json()), b);
    assert_eq!(Bin::from_json(&serde_json::json!({"wide": 99, "front": "x", "mat": 3})), Bin::default());
}
