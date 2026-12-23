//! Writes parts of bins and canisters as STL files, for makerworld/check.py.
//! Reads lines of JSON: {"kind": "bin", "out": "x.stl", "part": "bin", "settings": {...}}
use case_studio::{bins::Bin, canister::{Can, Jar}, solid::M, stl};
use std::io::BufRead;

fn main() {
    for line in std::io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        let j: serde_json::Value = serde_json::from_str(&line).unwrap();
        let part = j["part"].as_str().unwrap();
        let m: M = if j["kind"] == "bin" { Bin::from_json(&j["settings"]).printed(part) } else { Jar::new(Can::from_json(&j["settings"]), None).printed(part) };
        std::fs::write(j["out"].as_str().unwrap(), stl::tris(&m).stl()).unwrap();
    }
}
