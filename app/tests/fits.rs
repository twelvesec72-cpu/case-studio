//! Do the printed parts work together? Lid swing, items under the lid, the
//! latch on its bar, and the tray and insert in the base.
use case_studio::{items::{self, Item, GROUPS}, model::Model, params::{self, Vals, P}, solid::{union, M}};
use serde_json::json;

fn design(set: &[(&str, serde_json::Value)]) -> Vals {
    let mut v = params::defaults();
    v.insert("Texture".into(), "none".into());
    for (k, x) in set { v.insert(k.to_string(), x.clone()); }
    v
}
/// The lid, or anything fixed to it, opened by `a` degrees.
fn opened(m: &Model, s: &M, a: f64) -> M {
    s.translate(0.0, -m.yh, -m.hb).rotate(-a, 0.0, 0.0).translate(0.0, m.yh, m.hb)
}
fn clash(a: &M, b: &M) -> f64 { a.intersection(b).volume() }

fn designs() -> Vec<(&'static str, Vals)> {
    vec![
        ("default", design(&[("Texture", json!("honeycomb"))])),
        ("small", design(&[("Inner_width", json!(80)), ("Inner_depth", json!(55)), ("Inner_height", json!(40))])),
        ("large", design(&[("Inner_width", json!(220)), ("Inner_depth", json!(160)), ("Inner_height", json!(80)), ("Latch_count", json!(2)), ("Hinge_count", json!(3))])),
        ("round", design(&[("Knuckle_rounding", json!(1.5)), ("Corner_radius", json!(20))])),
        ("pins", design(&[("Printed_pins", json!(true))])),
        ("thick", design(&[("Wall", json!(4)), ("Lip_height", json!(5)), ("Lip_thickness", json!(2.2)), ("Lid_top_thickness", json!(3))])),
    ]
}

#[test]
fn lid_swings_clear() {
    for (name, v) in designs() {
        let m = Model::new(&v, None);
        m.check().unwrap();
        let (base, lid) = (m.base(), m.lid());
        for a in [0.0, 1.0, 2.0, 4.0, 7.0, 10.0, 15.0, 25.0, 40.0, 60.0, 90.0, 105.0, 130.0, 150.0] {
            let c = clash(&base, &opened(&m, &lid, a));
            assert!(c < 0.05, "{name}: lid open {a}° cuts {c:.3} mm³ into the base");
        }
        // And the check can see a clash: a lid pushed 1 mm down does hit.
        assert!(clash(&base, &lid.translate(0.0, 0.0, -1.0)) > 10.0);
    }
}
#[test]
fn latch_grips_its_bar() {
    for (name, v) in designs() {
        let m = Model::new(&v, None);
        let (base, lid, latch) = (m.base(), m.lid(), m.placed("latch"));
        assert!(clash(&lid, &latch) < 0.05, "{name}: latch cuts the lid");
        // The jaw is drawn Latch_preload too high; closing pulls the latch down by that much.
        let latch = latch.translate(0.0, 0.0, -m.p.Latch_preload);
        let shut = clash(&base, &latch);
        assert!(shut < 0.05, "{name}: shut latch overlaps the base by {shut:.2} mm³");
        // Pulled straight out, the snap has to give: that is what holds it.
        let turned = |a: f64| latch.translate(0.0, -m.yl, -m.hb).rotate(-a, 0.0, 0.0).translate(0.0, m.yl, m.hb);
        let snap = [5.0, 8.0, 10.0, 12.0].map(|a| clash(&base, &turned(a)));
        assert!(snap.iter().cloned().fold(0.0, f64::max) > 2.0, "{name}: nothing holds the latch: {shut:.2} then {snap:?}");
        for a in [40.0, 60.0, 90.0] {
            assert!(clash(&base, &turned(a)) < 0.05, "{name}: latch open {a}° still touches the base");
        }
        println!("{name}: shut {shut:.2} mm³, opening {snap:.2?}");
    }
}
#[test]
fn tray_and_insert_drop_in() {
    for (name, mut v) in designs() {
        v.insert("Include_tray".into(), json!(true));
        let m = Model::new(&v, None);
        m.check().unwrap();
        let (base, tray) = (m.base(), m.tray());
        for up in [0.02, 5.0, 20.0] { assert!(clash(&base, &tray.translate(0.0, 0.0, up)) < 0.05, "{name}: tray does not fit, raised {up}"); }
        assert!(clash(&m.lid(), &tray) < 0.05, "{name}: tray hits the lid");
        v.insert("Include_tray".into(), json!(false));
        v.insert("Include_insert".into(), json!(true));
        let m = Model::new(&v, None);
        for up in [0.02, 5.0, 20.0] { assert!(clash(&base, &m.insert().translate(0.0, 0.0, up)) < 0.05, "{name}: insert does not fit"); }
        assert!(clash(&m.lid(), &m.insert()) < 0.05, "{name}: insert hits the lid");
    }
}
/// Every catalogue item, both ways up, in the case made to fit it: it goes in
/// its pocket, and the lid closes over it.
#[test]
fn items_fit_under_the_lid() {
    let mut list = Vec::new();
    for press in [false, true] {
        for t in GROUPS.iter().flat_map(|g| g.1) { for up in [true, false] { list.push((press, t, up)); } }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| {
        while let Some((press, t, up)) = list.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let mut v = design(&[("Include_insert", json!(true)), ("Pockets", json!([])), ("Lid_style", json!(if *press { "press-fit" } else { "hinged" }))]);
            let it = [Item { id: t.id.into(), n: 4, up: *up }];
            let gap = 0.4;
            let name = format!("4 × {} {}{}", t.name, t.ways()[!*up as usize], if *press { ", press-fit" } else { "" });
            let Some(z) = items::fit_case(&P::new(&v), &it, gap, None) else { println!("no fit: {name}"); continue };
            for (k, x) in [("Inner_width", z.w), ("Inner_depth", z.d), ("Inner_height", z.h), ("Lid_height", z.lid)] { v.insert(k.into(), json!(x)); }
            let p = P::new(&v);
            let (shape, place) = (items::shape(t, *up, gap, &p), items::layout(&p, &it, gap, None));
            assert_eq!(place.counts, [4], "{name}");
            v.insert("Pockets".into(), json!(place.pockets.iter().map(|k| k.to_json()).collect::<Vec<_>>()));
            let m = Model::new(&v, None);
            m.check().unwrap_or_else(|e| panic!("{name}: {e}"));
            // The pockets that hold an item, not the finger scoops beside them.
            let main = shape.cuts[0];
            let same = |k: &params::Pocket| k.circle == main.circle && (k.v[4] - main.v[4]).abs() < 0.01
                && ((k.v[2] - main.v[2]).abs() < 0.01 || (k.v[3] - main.v[2]).abs() < 0.01);
            let solids: Vec<M> = place.pockets.iter().filter(|k| same(k)).map(|k| {
                let tall = main.v[4] + if shape.proud > 0.0 { shape.proud } else { -0.3 } - 0.04;
                let (w, d) = (k.v[2] - 2.0 * gap, k.v[3] - 2.0 * gap);
                let s = if k.circle { M::cylinder(tall, w / 2.0, w / 2.0, 48, false) } else { M::cube(w, d, tall, false).translate(-w / 2.0, -d / 2.0, 0.0) };
                s.translate(k.v[0], k.v[1], p.Floor_thickness + m.lip_room - main.v[4] + 0.02)
            }).collect();
            assert!(solids.len() >= 4, "{name}: only {} items found", solids.len());
            let all = union(&solids);
            assert!(clash(&all, &m.insert()) < 0.05, "{name}: items do not fit their pockets, {:.2}", clash(&all, &m.insert()));
            assert!(clash(&all, &m.base()) < 0.05, "{name}: items hit the base");
            let lid = m.lid();
            for a in if *press { vec![0.0] } else { vec![0.0, 2.0, 4.0, 7.0, 10.0, 14.0, 18.0, 25.0, 40.0, 70.0, 105.0] } {
                let c = clash(&all, &if *press { lid.clone() } else { opened(&m, &lid, a) });
                assert!(c < 0.05, "{name}: lid at {a}° hits the items by {c:.2} mm³");
            }
            done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }); });
    println!("{} of {} checked", done.into_inner(), list.len());
}
