//! Whatever is asked for, what comes out can be made: long random walks through
//! the settings of all three tabs, one change at a time, as in the window.
use case_studio::{bins::Bin, canister::{Can, Jar}, export, limits, logo, model::Model, params::{self, Kind}, settings::{LogoPick, Settings}, stl};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Instant;

struct Dice(u64);
impl Dice {
    fn new(seed: u64) -> Self { Dice(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1) }
    fn up_to(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 20) as usize % n }
    /// Often one of the ends, where things break.
    fn number(&mut self, a: f64, b: f64, step: f64) -> f64 {
        match self.up_to(4) { 0 => a, 1 => b, _ => limits::round_to(a + step * self.up_to(((b - a) / step).round() as usize + 1) as f64, limits::digits(step)) }
    }
    fn pick<T: Clone>(&mut self, all: &[T]) -> T { all[self.up_to(all.len())].clone() }
}
fn in_parallel(n: u64, f: impl Fn(u64) + Send + Sync + Copy + 'static) {
    let all: Vec<_> = (0..n).map(|k| std::thread::spawn(move || f(k))).collect();
    for t in all { t.join().unwrap(); }
}
const WORDS: [&str; 6] = ["", "FIELD KIT", "M3", "Batteries and chargers for the truck", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW", "Größe 7"];

#[test]
fn cases_always_work() {
    in_parallel(8, |k| {
        let mut r = Dice::new(k + 1);
        let square = logo::load(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'><path d='M0 0H9V5H0Z'/></svg>", 0.5, false).map(Arc::new).unwrap();
        let pick = LogoPick::new("a.svg", b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'><path d='M0 0H9V5H0Z'/></svg>".to_vec()).unwrap();
        let (mut s, mut slowest, mut kept, mut undone) = (Settings::default(), 0.0f64, 0, 0);
        for step in 0..500 {
            if step % 50 == 0 { s = Settings::default(); }
            let old = s.clone();
            let p = r.pick(params::all());
            let what = match &p.kind {
                Kind::Bool => json!(r.up_to(2) == 0),
                Kind::Num { min, max, step } => json!(r.number(min.unwrap(), max.unwrap(), *step)),
                Kind::NumChoice(c) => json!(r.pick(c).0),
                Kind::Choice(c) => json!(r.pick(c)),
                Kind::Text => json!(r.pick(&WORDS)),
            };
            s.set(&p.name, what.clone());
            if r.up_to(25) == 0 { s.logo = if s.logo.is_none() { Some(pick.clone()) } else { None }; }
            let art = s.logo.as_ref().map(|_| square.clone());
            let t = Instant::now();
            let said = limits::settle_case(&old, &mut s, &art);
            slowest = slowest.max(t.elapsed().as_secs_f64());
            let now = format!("{} = {what}, then {said:?}", p.name);
            assert_eq!(limits::problem(&s, &s.logo.as_ref().map(|_| square.clone())), None, "{now}");
            if let Some(n) = &said {
                if n.text.contains("undone") { undone += 1; }
                if n.name.is_some() { assert!(s.vals.iter().all(|(k, v)| *k == p.name || old.vals[k] == *v), "changed another setting: {now}"); }
                assert!(!n.text.contains("  ") && n.text.ends_with('.'), "{now}");
            }
            kept += 1;
            // And it really can be made.
            if step % 25 == 24 {
                let m = Model::new(&s.for_model(&[]), s.logo.as_ref().map(|_| square.clone()));
                m.check().unwrap();
                for part in m.parts() { export::part(&m, part).unwrap_or_else(|e| panic!("{part}: {e} in {:?}", s.vals)); }
            }
        }
        println!("{kept} changes, {undone} undone, slowest {:.0} ms", slowest * 1000.0);
    });
}
#[test]
fn bins_always_work() {
    in_parallel(8, |k| {
        let mut r = Dice::new(k + 40);
        let mut b = Bin::default();
        for step in 0..1500 {
            let old = b.clone();
            let mut j = b.to_json();
            let what = change(&mut r, &mut j, Bin::NUMBERS, Bin::range, &[("front", &["open", "closed"]), ("mount", &["none", "cleat", "screws"]), ("plate", &["slide", "built", "none"]),
                ("style", &["stamped", "riveted", "fuel can", "hot rod", "service station", "plain"]), ("support", &["none", "rib", "full"])], &["scoop", "mat", "feet"]);
            b = Bin::from_json(&j);
            let said = b.settle(&old);
            assert_eq!(b.check(), Ok(()), "{what}: {said:?}");
            assert_eq!(Bin::from_json(&b.to_json()), b, "out of range after {what}");
            if step % 60 == 59 { for p in b.parts() { b.stl(p).unwrap_or_else(|e| panic!("{p}: {e} in {b:?}")); } }
        }
    });
}
#[test]
fn canisters_always_work() {
    in_parallel(8, |k| {
        let mut r = Dice::new(k + 80);
        let mut c = Can::default();
        for step in 0..1500 {
            let old = c.clone();
            let mut j = c.to_json();
            let what = change(&mut r, &mut j, Can::NUMBERS, Can::range, &[("style", &["oil drum", "grease tin", "fuel cap", "piston", "deco", "plain"]), ("place", &["centre", "edge"]), ("mark", &["raised", "engraved", "inlay"])], &["straight", "lid_texture"]);
            c = Can::from_json(&j);
            let said = c.settle(&old);
            assert_eq!(c.check(), Ok(()), "{what}: {said:?}");
            assert_eq!(Can::from_json(&c.to_json()), c, "out of range after {what}");
            if step % 250 == 249 {
                let jar = Jar::new(Can { texture: "none".into(), ..c.clone() }, None);
                for p in jar.parts() { assert!(!stl::tris(&jar.printed(p)).0.is_empty(), "{p} in {c:?}"); }
            }
        }
    });
}
fn change(r: &mut Dice, j: &mut Value, numbers: &[&str], range: fn(&str) -> std::ops::RangeInclusive<f64>, picks: &[(&str, &[&str])], flags: &[&str]) -> String {
    let n = r.up_to(numbers.len() + picks.len() + flags.len());
    let (name, v) = if n < numbers.len() {
        let (a, b) = range(numbers[n]).into_inner();
        (numbers[n], json!(r.number(a, b, if b - a > 9.0 { 1.0 } else { 0.05 })))
    } else if n < numbers.len() + picks.len() {
        let p = picks[n - numbers.len()];
        (p.0, json!(r.pick(p.1)))
    } else { (flags[n - numbers.len() - picks.len()], json!(r.up_to(2) == 0)) };
    j[name] = v.clone();
    format!("{name} = {v}")
}
