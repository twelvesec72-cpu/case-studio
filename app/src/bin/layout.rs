//! Lays out and fits item lists, for comparing with the page's own code:
//!   layout jobs.json   [{"values": {...}, "items": [["aa", 4, "up"]], "gap": 0.4}]
use case_studio::{items::*, params};
use serde_json::{json, Value};

fn main() {
    let path = std::env::args().nth(1).expect("jobs.json");
    let jobs: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let n = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).max(1);
    let out: Vec<String> = std::thread::scope(|s| {
        let t: Vec<_> = (0..n).map(|k| { let jobs = &jobs; s.spawn(move || jobs.iter().enumerate().skip(k).step_by(n).map(|(i, j)| (i, one(j))).collect::<Vec<_>>()) }).collect();
        let mut all: Vec<_> = t.into_iter().flat_map(|t| t.join().unwrap()).collect();
        all.sort_by_key(|a| a.0);
        all.into_iter().map(|a| a.1).collect()
    });
    println!("{}", out.join("\n"));
}
fn one(job: &Value) -> String {
    let mut v = params::defaults();
    for (k, x) in job["values"].as_object().unwrap() { v.insert(k.clone(), x.clone()); }
    let p = params::P::new(&v);
    let gap = job["gap"].as_f64().unwrap();
    let items: Vec<Item> = job["items"].as_array().unwrap().iter()
        .map(|i| Item { id: i[0].as_str().unwrap().into(), n: i[1].as_u64().unwrap() as usize, up: i[2] == "up" }).collect();
    let l = layout(&p, &items, gap, None);
    let f = fit_case(&p, &items, gap, None);
    json!({"pockets": l.pockets.iter().map(|q| json!([if q.circle { "circle" } else { "rect" }, q.v[0], q.v[1], q.v[2], q.v[3], q.v[4], q.v[5]])).collect::<Vec<_>>(),
        "counts": l.counts, "fit": f.map(|f| [f.w, f.d, f.h, f.lid]),
        "need": items.iter().map(|i| height_needed(i.thing(), i.up, gap, &p)).collect::<Vec<_>>()}).to_string()
}
