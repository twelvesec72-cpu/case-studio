//! Downloads: one part as an STL, or everything as a zip with a README and the
//! design as an OpenSCAD file.
use crate::model::Model;
use crate::params::{self, Vals};
use crate::{logo, stl};
use serde_json::Value;
use std::io::Write;

fn size_tag(m: &Model) -> String {
    use crate::solid::g6;
    format!("{}x{}x{}", g6(m.wi), g6(m.di), g6(m.hi))
}
pub fn file_name(m: &Model, part: &str) -> String {
    if part == "all" { format!("case_{}.zip", size_tag(m)) } else { format!("case_{}_{part}.stl", size_tag(m)) }
}
/// The parts' STLs, each made on its own thread.
fn stls(m: &Model, parts: &[&'static str]) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    std::thread::scope(|s| {
        let jobs: Vec<_> = parts.iter().map(|p| (*p, s.spawn(move || part(m, p)))).collect();
        jobs.into_iter().map(|(p, j)| Ok((p, j.join().map_err(|_| format!("The {p} could not be made."))??))).collect()
    })
}
pub fn part(m: &Model, name: &str) -> Result<Vec<u8>, String> {
    let s = m.printed(name);
    if s.status().is_err() || s.is_empty() {
        return Err(format!("These settings make no {name}."));
    }
    Ok(stl::tris(&s).stl())
}

fn literal(v: &Value) -> String {
    match v {
        Value::Number(n) => n.as_f64().map(|x| x.to_string()).unwrap_or_default(),
        Value::String(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        _ => v.to_string(),
    }
}
/// The .scad with these settings written in as its starting values.
fn baked(vals: &Vals, logo: Option<f64>, note: &str) -> String {
    let (head, tail) = params::SCAD.split_once("/* [Hidden] */").expect("a [Hidden] section");
    let mut set: Vec<(String, String)> = vals.iter().map(|(k, v)| (k.clone(), literal(v))).collect();
    if let Some(aspect) = logo {
        set.push(("Logo_file".into(), "\"logo.svg\"".into()));
        set.push(("Logo_aspect".into(), format!("{:.5}", aspect)));
    }
    let lines: Vec<String> = head.lines().map(|l| {
        for (k, v) in &set {
            if let Some(rest) = l.strip_prefix(k.as_str()).and_then(|r| r.strip_prefix(" = ")) {
                if let Some(i) = rest.find(';') { return format!("{k} = {v}{}", &rest[i..]); }
            }
        }
        l.to_string()
    }).collect();
    format!("// {note}\n{}\n/* [Hidden] */{tail}", lines.join("\n"))
}

pub fn all(m: &Model, vals: &Vals) -> Result<Vec<u8>, String> {
    let i = m.info();
    let tag = size_tag(m);
    let parts = m.parts();
    let has = |p: &str| parts.contains(&p);
    let mut text = vec![format!("Case, {} mm inside ({} outside).", i.inner.split(" mm").next().unwrap_or(""), i.outer.split(';').next().unwrap_or("")),
        String::new(), "Print orientation is already set in each file:".into()];
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut put = |name: &str, data: &[u8]| z.start_file(name, opt).map_err(|e| e.to_string()).and_then(|_| z.write_all(data).map_err(|e| e.to_string()));
    for (p, data) in stls(m, &parts)? {
        let (name, count) = if p == "latch" { (format!("latch_x{}.stl", m.nl), format!(" (print {})", m.nl)) } else { (format!("{p}.stl"), String::new()) };
        put(&name, &data)?;
        let how = match p {
            "lid" => "upside down, top on the bed",
            "latch" => "on its side",
            "text" => "upside down, lined up with lid.stl (lettering and logo inlays)",
            "baseinlay" => "upright, lined up with base.stl (side lettering)",
            "pins" => "lying on their flat, no supports (every pin needed, print once)",
            _ => "upright",
        };
        text.push(format!("  {name:<14} {how}{count}"));
    }
    if has("text") || has("baseinlay") {
        let pairs: Vec<&str> = [("text", "lid.stl + text.stl"), ("baseinlay", "base.stl + baseinlay.stl")].into_iter().filter(|p| has(p.0)).map(|p| p.1).collect();
        text.extend([String::new(), format!("Multi-colour inlay: import {} together and", pairs.join(" and "))]);
        text.extend(["answer Yes when the slicer asks to load them as one object with", "several parts (Bambu Studio / OrcaSlicer / PrusaSlicer all ask).",
            "Give the text part its own filament. Lid inlays print first, on", "the bed, in their own layers."].map(String::from));
    }
    if has("pins") {
        text.extend(["", "Printed pins: push each one in from the side with the hexagonal pocket", "until the split tip clicks out in the round hole at the far side. To take",
            "one out, pinch the tip and push it back. Print them solid (100% infill),", "with a brim if they lift."].map(String::from));
    }
    if let Some(l) = &m.logo_art { put("logo.svg", logo::to_svg(l).as_bytes())?; }
    let scad = format!("case_{tag}.scad");
    text.extend([String::new(), format!("Hardware: {}", i.hardware), String::new(), format!("{scad} is this design as an OpenSCAD file, every setting"),
        "(pockets included) saved as its starting values. Case Studio does not need".into(), "it; open it in OpenSCAD if you want to change the model itself.".into()]);
    put(&scad, baked(vals, m.logo_art.as_ref().map(|l| l.aspect), &format!("Saved from Case Studio: {} mm inside.", tag.replace('x', " x "))).as_bytes())?;
    put("README.txt", (text.join("\r\n") + "\r\n").as_bytes())?;
    Ok(z.finish().map_err(|e| e.to_string())?.into_inner())
}
