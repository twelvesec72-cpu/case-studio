//! Keeps every setting to what can be made. A size that is asked for but would
//! not work goes to the nearest one that does; a switch that needs more room
//! gets it. Each time, a few words say what happened and why.
use crate::model::{Logo, Model};
use crate::params::{self, Kind};
use crate::settings::{unit, Settings};
use crate::solid::g6;
use serde_json::Value;
use std::sync::Arc;

/// What was put right: the setting it is about, if it is one, and the words.
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub name: Option<String>, pub text: String }

/// The part of a message that says what is wrong, without what to do about it.
pub fn why(msg: &str) -> String {
    let end = [". ", "; raise", "; lower", "; pick", "; keep"].iter().filter_map(|s| msg.find(s)).min().unwrap_or(msg.len());
    format!("{}.", msg[..end].trim_end_matches('.'))
}
pub fn round_to(v: f64, digits: usize) -> f64 { format!("{v:.digits$}").parse().unwrap_or(v) }
/// Digits after the point that a step needs.
pub fn digits(step: f64) -> usize { step.to_string().split_once('.').map_or(0, |d| d.1.len()) }

fn words(asked: f64, got: f64, unit: &str, reason: &str) -> String {
    let (much, end) = if asked < got { ("small", "smallest") } else { ("big", "largest") };
    let text = format!("Too {much}. {}{unit} is the {end} {}.", g6(got), if reason.is_empty() { "there is" } else { "that works here" });
    if reason.is_empty() { text } else { format!("{text} {reason}") }
}
/// The number nearest to `asked` that is in range and works, and what to say if
/// that is another one. `old` is the number before, which worked.
pub fn nearest(asked: f64, old: f64, range: std::ops::RangeInclusive<f64>, digits: usize, unit: &str, check: impl Fn(f64) -> Result<(), String>) -> (f64, Option<String>) {
    let want = round_to(asked.clamp(*range.start(), *range.end()), digits);
    let grain = 10f64.powi(-(digits as i32));
    let Err(mut reason) = check(want) else { return (want, ((asked - want).abs() > grain).then(|| words(asked, want, unit, ""))) };
    // What was there does not work either: that is for the caller to put right.
    if check(old).is_err() { return (want, None); }
    let steps = ((want - old).abs() / grain).round() as i64;
    let at = |k: i64| round_to(old + (want - old).signum() * grain * k as f64, digits);
    let (mut good, mut bad) = (0, steps);
    while bad - good > 1 {
        let mid = (good + bad) / 2;
        match check(at(mid)) { Ok(()) => good = mid, Err(e) => { bad = mid; reason = e; } }
    }
    (at(good), Some(words(asked, at(good), unit, &why(&reason))))
}

// ------------------------------------------------------------------ cases ---
type Art = Option<Arc<Logo>>;
/// The first thing wrong with a case, and which rule that is.
pub fn problem(s: &Settings, art: &Art) -> Option<(usize, String)> { Model::quick(&s.for_model(&[]), art.clone()).problem() }
fn check(s: &Settings, art: &Art) -> Result<(), String> { problem(s, art).map_or(Ok(()), |p| Err(p.1)) }
fn unit_of(name: &str) -> String { match unit(name) { "" => String::new(), "°" => "°".into(), u => format!(" {u}") } }

/// A number of a case, as near to what was asked as works.
pub fn case_number(old: &Settings, name: &str, asked: f64, art: &Art) -> (f64, Option<String>) {
    let with = |v: f64| { let mut s = old.clone(); s.set(name, v); s };
    let u = unit_of(name);
    match params::find(name).map(|p| &p.kind) {
        Some(Kind::Num { min, max, step }) => nearest(asked, old.num(name), min.unwrap_or(f64::MIN)..=max.unwrap_or(f64::MAX), digits(*step), &u, |v| check(&with(v), art)),
        Some(Kind::NumChoice(c)) => {
            let Err(e) = check(&with(asked), art) else { return (asked, None) };
            if check(old, art).is_err() { return (asked, None); }
            let at = |v: f64| c.iter().position(|o| o.0 == v).unwrap_or(0) as i64;
            let (a, b) = (at(asked), at(old.num(name)));
            let mut k = a;
            while k != b && check(&with(c[k as usize].0), art).is_err() { k += (b - a).signum(); }
            let o = &c[k as usize];
            (o.0, Some(format!("{} does not fit, so this stays at {}. {}", params_word(c, asked, &u), params_word(c, o.0, &u), why(&e))))
        }
        _ => (asked, None),
    }
}
fn params_word(c: &[(f64, String)], v: f64, unit: &str) -> String {
    let t = c.iter().find(|o| o.0 == v).map_or(g6(v), |o| o.1.clone());
    if t.parse::<f64>().is_ok() { t + unit } else { crate::settings::cap(&t) }
}
/// Settings that can put each rule of `Model::problem` right, best first.
const CURES: [&[&str]; 23] = [
    &["Inner_height", "Lid_height"],
    &["Inner_height", "Lid_height", "Latch_drop"],
    &["Tray_columns", "Tray_rows", "Inner_width", "Inner_depth"],
    &["Inner_height", "Lid_height"],
    &["Lid_height"],
    &["Lid_height"],
    &["Corner_radius", "Inner_width"],
    &["Latch_screw_length"],
    &["Corner_radius", "Inner_width"],
    &["Wall"],
    &["Lip_height", "Snap_bead"],
    &["Wall", "Snap_bead"],
    &["Inner_height", "Lid_height"],
    &["Pattern_depth", "Wall"],
    &["Lid_top_thickness", "Pattern_depth"],
    &["Text_depth", "Lid_top_thickness"],
    &["Text_depth", "Wall"],
    &["Text_margin"],
    &["Logo_depth", "Lid_top_thickness"],
    &["Logo_margin", "Logo_width"],
    &["Logo_position", "Text_position", "Logo_width", "Text_size"],
    &["Pattern_size", "Pattern_depth"],
    &["Pattern_size", "Pattern_depth"],
];
/// Every other value of a setting, nearest to what it is now first.
fn others(s: &Settings, name: &str) -> Vec<Value> {
    match params::find(name).map(|p| &p.kind) {
        Some(Kind::Num { min: Some(a), max: Some(b), step }) => {
            let (now, d) = (s.num(name), digits(*step));
            let mut v: Vec<f64> = (0..=((b - a) / step).round() as i64).map(|k| round_to(a + k as f64 * step, d)).filter(|v| *v != now).collect();
            v.sort_by(|x, y| (x - now).abs().total_cmp(&(y - now).abs()));
            v.into_iter().map(Value::from).collect()
        }
        Some(Kind::NumChoice(c)) => c.iter().filter(|o| o.0 != s.num(name)).map(|o| o.0.into()).collect(),
        Some(Kind::Choice(c)) => c.iter().filter(|o| *o != s.str(name)).map(|o| o.as_str().into()).collect(),
        _ => vec![],
    }
}
fn cure(s: &Settings, art: &Art) -> Option<Settings> {
    let (mut s, mut last) = (s.clone(), 0);
    for _ in 0..12 {
        let Some((rule, _)) = problem(&s, art) else { return Some(s) };
        let mut found = None;
        // Best is one that breaks nothing before it; or else one that at least cures this.
        'all: for strict in [true, false] {
            for name in CURES[rule] {
                for v in others(&s, name) {
                    let mut t = s.clone();
                    t.set(name, v);
                    let now = problem(&t, art).map_or(usize::MAX, |p| p.0);
                    if now > rule || (!strict && now < rule) { found = Some(t); break 'all; }
                }
            }
            if rule < last { break; } // going round in circles
        }
        s = found?;
        last = rule;
    }
    None
}
/// Puts `now` right after a change from `old`, which worked.
pub fn settle_case(old: &Settings, now: &mut Settings, art: &Art) -> Option<Note> {
    let (_, msg) = problem(now, art)?;
    let changed: Vec<String> = now.vals.iter().filter(|(k, v)| old.vals.get(*k) != Some(v)).map(|(k, _)| k.clone()).collect();
    let same = Settings { vals: old.vals.clone(), open: old.open, ..now.clone() } == Settings { vals: old.vals.clone(), ..old.clone() };
    if let ([name], true) = (&changed[..], same) {
        if now.vals[name].is_number() && problem(old, art).is_none() {
            let (v, text) = case_number(old, name, now.num(name), art);
            now.set(name, v);
            return text.map(|text| Note { name: Some(name.clone()), text });
        }
    }
    let reason = why(&msg);
    if let Some(s) = cure(now, art) {
        let did: Vec<String> = s.vals.iter().filter(|(k, v)| now.vals.get(*k) != Some(v))
            .map(|(k, v)| format!("{k} is now {}.", v.as_f64().map_or_else(|| v.as_str().unwrap_or("").to_string(), |n| g6(n) + &unit_of(k)))).collect();
        *now = s;
        return Some(Note { name: None, text: format!("{reason} {}", did.join(" ")) });
    }
    // Nothing helps: back to what worked. A picture whose shape is not to blame stays.
    let back = if problem(old, art).is_none() { old.clone() } else { Settings { items: now.items.clone(), logo: now.logo.clone(), ..Settings::default() } };
    let open = now.open;
    *now = if problem(&back, art).is_none() { back } else { Settings { logo: None, ..back } };
    now.open = open;
    Some(Note { name: None, text: format!("{reason} That change was undone.") })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stops_at_the_last_that_works() {
        let ok = |v: f64| if (30.0..=70.5).contains(&v) { Ok(()) } else { Err("No room for it. Raise something.".to_string()) };
        let at = |v, d| nearest(v, 50.0, 25.0..=150.0, d, " mm", ok);
        assert_eq!(at(40.0, 0), (40.0, None));
        assert_eq!(at(27.0, 0), (30.0, Some("Too small. 30 mm is the smallest that works here. No room for it.".into())));
        assert_eq!(at(3.0, 1).0, 30.0);
        assert_eq!((at(99.0, 0).0, at(999.0, 1).0), (70.0, 70.5));
        assert_eq!(nearest(5.0, 50.0, 25.0..=150.0, 0, " mm", |_| Ok(())), (25.0, Some("Too small. 25 mm is the smallest there is.".into())));
        assert_eq!(why("Base is only 12.5 mm tall; the hinge needs 16.4. Raise X."), "Base is only 12.5 mm tall; the hinge needs 16.4.");
        assert_eq!(why("Lid is too shallow for its lip; raise Lid_height."), "Lid is too shallow for its lip.");
    }
}
