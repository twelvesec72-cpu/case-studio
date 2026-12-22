//! Drives the real window with no screen: clicks through every section, joins
//! tray pockets, stores items, breaks a design, and saves every part.
//! Pictures of each step go to target/shots.
use case_studio::{app::App, params, settings::{Settings, SECTIONS}};
use eframe::egui::{self, accesskit::Role, pos2, vec2, Key};
use egui_kittest::{kittest::Queryable, Harness};
use std::path::PathBuf;
use std::time::{Duration, Instant};

type H = Harness<'static, App>;
fn start(folder: Option<PathBuf>, size: [f32; 2]) -> H {
    let mut h = Harness::builder().with_size(size).with_max_steps(60).wgpu().build_eframe(move |cc| App::new(cc, folder));
    settle(&mut h);
    h
}
/// Until nothing is being worked out.
fn settle(h: &mut H) {
    let t = Instant::now();
    h.run_steps(3);
    while h.state().busy > 0 && t.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
    h.run_steps(6);
    assert_eq!(h.state().busy, 0, "still rendering");
}
fn until(h: &mut H, what: &str, ok: impl Fn(&App) -> bool) {
    let t = Instant::now();
    while !ok(h.state()) {
        assert!(t.elapsed() < Duration::from_secs(20), "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
    settle(h);
}
fn shot(h: &mut H, name: &str) -> image::RgbaImage {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let i = h.render().unwrap();
    i.save(dir.join(format!("{name}.png"))).unwrap();
    i
}
fn click(h: &mut H, role: Role, name: &str) {
    h.get_by_role_and_label(role, name).scroll_to_me();
    h.run_steps(12);
    h.get_by_role_and_label(role, name).click();
    settle(h);
}
fn section(h: &mut H, name: &str) { click(h, Role::DisclosureTriangle, name); }
fn seen(h: &H, name: &str) -> bool { h.query_all_by_label(name).next().is_some() }
fn no_error(h: &H) { assert_eq!(h.state().error, None); }

#[test]
fn sections() {
    let mut h = start(None, [1440.0, 920.0]);
    no_error(&h);
    let first = shot(&mut h, "start");
    // Every section starts closed, and something is drawn on the stage.
    assert!(!seen(&h, "Inside width"));
    let mid = first.get_pixel(900, 480);
    assert!(mid[0] < 200, "no model on the stage: {mid:?}");
    for s in SECTIONS {
        section(&mut h, s.title);
        shot(&mut h, &format!("section-{}", s.id));
        section(&mut h, s.title);
    }
    no_error(&h);
}

#[test]
fn choices() {
    let mut h = start(None, [1440.0, 1500.0]);
    section(&mut h, "Lid & closure");
    assert!(h.query_by_role_and_label(Role::Button, "Latch").is_some());
    click(&mut h, Role::CheckBox, "Latch");
    assert!(!h.state().s.latch());
    assert!(h.query_by_role_and_label(Role::Button, "Latch").is_none(), "its download goes with it");
    click(&mut h, Role::CheckBox, "Latch");
    click(&mut h, Role::CheckBox, "Printed pins");
    click(&mut h, Role::Button, "Pins");
    // Options of a switched-off item are gone.
    h.state_mut().s.set("Lid_style", "press-fit");
    settle(&mut h);
    assert!(!seen(&h, "Printed pins") && seen(&h, "Snap bead"));
    section(&mut h, "Lid & closure");
    // Typing a size.
    section(&mut h, "Size");
    let boxes: Vec<_> = h.get_all_by_role(Role::SpinButton).map(|n| n.rect().center()).collect();
    h.hover_at(boxes[0]);
    h.drag_at(boxes[0]);
    h.drop_at(boxes[0]);
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("150".into()));
    h.run_steps(2);
    h.key_press(Key::Enter);
    settle(&mut h);
    assert_eq!(h.state().s.num("Inner_width"), 150.0);
    section(&mut h, "Size");
    // Lettering, and its options only once there is some.
    section(&mut h, "Text");
    assert!(!seen(&h, "Letter height"));
    h.state_mut().s.set("Lid_text", "FIELD KIT");
    h.state_mut().s.set("Text_style", "inlay");
    settle(&mut h);
    assert!(seen(&h, "Letter height") && h.query_by_role_and_label(Role::Button, "Inlay").is_some());
    shot(&mut h, "text");
    no_error(&h);
}

#[test]
fn tray() {
    let mut h = start(None, [1440.0, 1100.0]);
    section(&mut h, "Inside");
    click(&mut h, Role::CheckBox, "Lift-out divider tray");
    assert_eq!(h.state().s.open, 105.0, "the lid opens to show it");
    assert!(!seen(&h, "Insert with pockets"));
    click(&mut h, Role::Button, "Split all");
    let (nc, nr) = (h.state().s.num("Tray_columns") as i64, h.state().s.num("Tray_rows") as i64);
    assert_eq!(h.state().s.tray().len() as i64, nc * nr);
    // The middle of each square, from the two in opposite corners.
    let at = |h: &H, c: i64, r: i64| {
        let find = |c: i64, r: i64| h.get_by(|n| n.label().is_some_and(|l| l.starts_with(&format!("Pocket at column {}, row {} from the back", c + 1, nr - r)))).rect().center();
        find(c, r)
    };
    // Drag an L: up the left side, then along the front.
    let path = [(0, 2), (0, 1), (0, 0), (1, 0), (2, 0)].map(|(c, r)| at(&h, c, r));
    h.hover_at(path[0]);
    h.run_steps(2);
    h.drag_at(path[0]);
    h.run_steps(2);
    for p in &path[1..] { h.hover_at(*p); h.run_steps(2); }
    shot(&mut h, "tray-dragging");
    h.drop_at(path[4]);
    settle(&mut h);
    let big = h.state().s.tray().iter().map(Vec::len).max();
    assert_eq!(big, Some(5), "{:?}", h.state().s.tray());
    // Click one square, then its neighbour.
    for q in [(1, 1), (2, 1)] {
        let p = at(&h, q.0, q.1);
        h.hover_at(p); h.run_steps(2); h.drag_at(p); h.run_steps(1); h.drop_at(p);
        settle(&mut h);
    }
    assert!(h.state().s.tray().iter().any(|p| p.len() == 2 && p.contains(&(1, 1)) && p.contains(&(2, 1))));
    shot(&mut h, "tray");
    click(&mut h, Role::Button, "Split pocket");
    assert_eq!(h.state().s.tray().iter().filter(|p| p.len() > 1).count(), 1);
    no_error(&h);
}

#[test]
fn stored_items() {
    let mut h = start(None, [1440.0, 1300.0]);
    section(&mut h, "Inside");
    click(&mut h, Role::CheckBox, "Insert with pockets");
    h.state_mut().s.open = 110.0;
    for (name, n) in [("AA battery", 10), ("AAA battery", 10)] {
        h.get_all_by_role(Role::ComboBox).next().unwrap().click();
        h.run_steps(4);
        h.get_by_label(name).click();
        settle(&mut h);
        h.state_mut().s.items.last_mut().unwrap().n = n;
        settle(&mut h);
    }
    assert!(h.state().s.pockets().is_empty(), "the example pockets are cleared");
    let before = h.state().s.num("Inner_width");
    click(&mut h, Role::Button, "Fit case to items");
    until(&mut h, "the fit", |a| a.s.num("Inner_width") != 120.0);
    no_error(&h);
    let counts = h.state_mut().placed().counts.clone();
    assert_eq!(counts, [10, 10]);
    shot(&mut h, "items");
    click(&mut h, Role::Button, "Undo");
    assert_eq!(h.state().s.num("Inner_width"), before);
    let n = h.state_mut().placed().pockets.len();
    click(&mut h, Role::Button, "Edit sizes");
    assert_eq!((h.state().s.pockets().len(), h.state().s.items.len()), (n, 0));
    shot(&mut h, "pockets");
    no_error(&h);
}

#[test]
fn problems() {
    let mut h = start(None, [1440.0, 920.0]);
    h.state_mut().s.set("Inner_height", 20.0);
    settle(&mut h);
    let e = h.state().error.clone().unwrap();
    assert!(e.contains("“Inside height”") && !e.contains('_'), "{e}");
    shot(&mut h, "error");
    h.state_mut().s.set("Inner_height", 50.0);
    settle(&mut h);
    no_error(&h);
    // The view: turning, zooming, fitting, spinning.
    let (t, d) = (h.state().viewer.theta, h.state().viewer.dist);
    h.hover_at(pos2(900.0, 500.0));
    h.drag_at(pos2(900.0, 500.0));
    h.run_steps(2);
    h.hover_at(pos2(1000.0, 500.0));
    h.run_steps(2);
    h.drop_at(pos2(1000.0, 500.0));
    h.run_steps(2);
    assert!((h.state().viewer.theta - t + 0.8).abs() < 0.08, "{}", h.state().viewer.theta - t);
    h.hover_at(pos2(1000.0, 500.0));
    h.run_steps(2);
    h.event(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: vec2(0.0, -3.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() });
    h.run_steps(20);
    assert!(h.state().viewer.dist > d);
    click(&mut h, Role::Button, "Fit view");
    click(&mut h, Role::Button, "Spin");
    let t = h.state().viewer.theta;
    h.run_steps(5);
    assert!(h.state().viewer.theta < t);
    click(&mut h, Role::Button, "Spin");
    // A small window still shows everything.
    h.set_size(vec2(1000.0, 600.0));
    h.run_steps(4);
    shot(&mut h, "small");
    h.set_size(vec2(1440.0, 920.0));
    click(&mut h, Role::Button, "Licences");
    shot(&mut h, "licences");
}

#[test]
fn downloads_and_memory() {
    let dir = std::env::temp_dir().join(format!("cs-window-{}", std::process::id()));
    let (keep, out) = (dir.join("settings"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    let svg = dir.join("mark.svg");
    std::fs::write(&svg, "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 30'><path fill-rule='evenodd' d='M0 0H40V30H0ZM10 8V22H30V8Z'/><circle cx='20' cy='15' r='4'/></svg>").unwrap();
    let mut h = start(Some(keep.clone()), [1440.0, 920.0]);
    h.state_mut().save_to = Some(out.clone());
    for (k, v) in [("Texture", "honeycomb"), ("Lid_text", "BOX"), ("Text_face", "front"), ("Text_style", "inlay"), ("Logo_style", "inlay")] { h.state_mut().s.set(k, v); }
    h.state_mut().s.set("Printed_pins", true);
    h.state_mut().s.set("Include_tray", true);
    h.state_mut().use_logo(svg.clone());
    until(&mut h, "the logo", |a| a.s.logo.is_some());
    no_error(&h);
    section(&mut h, "Lid logo");
    shot(&mut h, "logo");
    let names = ["Base", "Lid", "Latch", "Tray", "Pins", "Base inlay", "Inlay", "All parts (.zip)"];
    for (i, n) in names.iter().enumerate() {
        h.state_mut().status.clear(); // so that "Saved" is about this one
        click(&mut h, Role::Button, n);
        let t = Instant::now();
        while std::fs::read_dir(&out).unwrap().count() <= i || !h.state().status.starts_with("Saved") {
            assert!(t.elapsed() < Duration::from_secs(20), "{n} was not saved: {:?}", h.state().error);
            std::thread::sleep(Duration::from_millis(10));
            h.step();
        }
        h.run_steps(3);
    }
    no_error(&h);
    let mut z = zip::ZipArchive::new(std::fs::File::open(out.join("case_120x80x50.zip")).unwrap()).unwrap();
    let mut inside: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect();
    inside.sort();
    assert_eq!(inside, ["README.txt", "base.stl", "baseinlay.stl", "case_120x80x50.scad", "latch_x1.stl", "lid.stl", "logo.svg", "pins.stl", "text.stl", "tray.stl"]);
    // An image that is not one.
    std::fs::write(dir.join("bad.png"), b"not a picture").unwrap();
    h.state_mut().use_logo(dir.join("bad.png"));
    h.run_steps(2);
    std::thread::sleep(Duration::from_millis(100));
    settle(&mut h);
    assert!(h.query_by_label_contains("not an image I can read").is_some());
    // Closed and opened again, it is all still there.
    let was = h.state().s.clone();
    eframe::App::on_exit(h.state_mut());
    drop(h);
    let h = start(Some(keep.clone()), [1440.0, 920.0]);
    assert_eq!(h.state().s, was);
    assert_eq!(Settings::load(&keep), was);
    assert!(!seen(&h, "Inside width"), "sections start closed");
    drop(h);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Every number can go to both ends of its range without the program failing:
/// it either makes the parts or says why not.
#[test]
fn extremes() {
    use case_studio::model::Model;
    let jobs: Vec<params::Vals> = params::all().iter().flat_map(|p| match p.kind {
        params::Kind::Num { min: Some(a), max: Some(b), .. } => [a, b].map(|x| {
            let mut v = params::defaults();
            for (k, t) in [("Include_insert", p.name.starts_with("Insert")), ("Include_tray", p.name.starts_with("Tray")), ("Printed_pins", p.name.starts_with("Pin"))] { v.insert(k.into(), t.into()); }
            if p.name.starts_with("Groove") { v.insert("Texture".into(), "grooves".into()); }
            if p.name.starts_with("Text") { v.insert("Lid_text".into(), "Case".into()); }
            if p.name == "Snap_bead" { v.insert("Lid_style".into(), "press-fit".into()); }
            v.insert(p.name.clone(), x.into());
            v
        }).to_vec(),
        _ => vec![],
    }).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let made = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..4 {
        s.spawn(|| while let Some(v) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let m = Model::new(v, None);
            if m.check().is_err() { continue; }
            made.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            for p in m.parts() {
                let b = m.printed(p);
                assert!(b.status().is_ok() && b.volume() > 1.0, "{p} is empty for {v:?}");
            }
        });
    });
    println!("{} of {} designs made", made.into_inner(), jobs.len());
}

/// The README's picture of the window: cargo test --profile fast picture -- --ignored
#[test]
#[ignore]
fn picture() {
    let mut h = Harness::builder().with_size([1440.0, 900.0]).with_pixels_per_point(1.25).with_max_steps(60).wgpu().build_eframe(|cc| App::new(cc, None));
    settle(&mut h);
    let item = |id: &str, n, up| case_studio::items::Item { id: id.into(), n, up };
    let s = &mut h.state_mut().s;
    s.set("Include_insert", true);
    s.set_pockets(&[]);
    s.items = vec![item("aa", 4, false), item("sd", 6, true), item("microsd", 6, true), item("switch", 8, true), item("cr2032", 4, false)];
    s.open = 105.0;
    settle(&mut h);
    section(&mut h, "Inside");
    h.state_mut().viewer.fit();
    h.hover_at(pos2(1200.0, 700.0));
    h.run_steps(10);
    no_error(&h);
    shot(&mut h, "readme");
}
