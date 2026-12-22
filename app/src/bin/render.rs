//! Command-line rendering, used by the comparison tests:
//!   render jobs.json   where jobs is [{"values": {...}, "parts": {"base": "out.stl"},
//!                      "printed": true, "against": {"base": "openscad.stl"}}]
//! "against" also measures how much the two solids differ.
use case_studio::{export, logo, model::Model, params, solid::M, stl};
use serde_json::{json, Value};
use std::time::Instant;

/// A binary STL as a solid, corners that are the same point joined.
fn read(path: &str) -> Result<M, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    let (mut ids, mut pts, mut tri) = (std::collections::HashMap::new(), Vec::<f64>::new(), Vec::new());
    for t in b[84..].chunks_exact(50) {
        let c: Vec<u64> = (0..3).map(|k| {
            let v = [0, 1, 2].map(|a| f32::from_le_bytes(t[12 + 12 * k + 4 * a..][..4].try_into().unwrap()) + 0.0);
            *ids.entry(v.map(f32::to_bits)).or_insert_with(|| { pts.extend(v.map(f64::from)); pts.len() as u64 / 3 - 1 })
        }).collect();
        if c[0] != c[1] && c[1] != c[2] && c[2] != c[0] { tri.extend(c); }
    }
    M::from_mesh_f64(&pts, 3, &tri).map_err(|e| e.to_string())
}

fn main() {
    let path = std::env::args().nth(1).expect("jobs.json");
    let jobs: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for job in &jobs {
        let t = Instant::now();
        let mut v = params::defaults();
        for (k, x) in job["values"].as_object().unwrap() {
            v.insert(k.clone(), x.clone());
        }
        let l = Some(&job["logo"]).filter(|l| l.is_object()).map(|l| logo::load(&std::fs::read(l["file"].as_str().unwrap()).unwrap(),
            l["threshold"].as_f64().unwrap_or(0.5), l["invert"] == true));
        if let Some(Err(e)) = &l { println!("{}", json!({"error": e})); continue; }
        let art = l.map(|l| std::sync::Arc::new(l.unwrap()));
        let aspect = art.as_ref().map(|a| a.aspect);
        let m = Model::new(&v, art);
        let error = m.check().err();
        if let Some(f) = job["zip"].as_str() { std::fs::write(f, export::all(&m, &v).unwrap()).unwrap(); }
        let mut parts = serde_json::Map::new();
        if error.is_none() {
            for (part, file) in job["parts"].as_object().unwrap() {
                let t = Instant::now();
                let s = if job["printed"].as_bool().unwrap_or(true) { m.printed(part) } else { m.placed(part) };
                let status = s.status().err().map(|e| e.to_string());
                let tr = stl::tris(&s);
                std::fs::write(file.as_str().unwrap(), tr.stl()).unwrap();
                let ms = t.elapsed().as_millis() as u64;
                let (mut differ, mut other) = (Value::Null, Value::Null);
                if let Some(f) = job["against"][part].as_str() {
                    match (read(f), read(file.as_str().unwrap())) {
                        (Ok(a), Ok(b)) => { differ = json!(a.difference(&b).volume() + b.difference(&a).volume()); other = json!(a.volume()); }
                        (Err(e), _) => differ = json!(format!("openscad: {e}")),
                        (_, Err(e)) => differ = json!(format!("rust: {e}")),
                    }
                }
                let bb = s.bounding_box().map(|b| [b.min(), b.max()]);
                parts.insert(part.clone(), json!({"differ": differ, "other": other, "box": bb,
                    "volume": s.volume(), "tris": tr.0.len(), "ms": ms, "status": status}));
            }
        }
        let i = m.info();
        println!("{}", json!({"error": error, "aspect": aspect, "ms": t.elapsed().as_millis() as u64, "parts": parts, "has": m.parts(),
            "info": {"outer": i.outer, "inner": i.inner, "base": i.base, "hardware": i.hardware, "tray": i.tray, "texture": i.texture, "fit": i.fit}}));
    }
}
