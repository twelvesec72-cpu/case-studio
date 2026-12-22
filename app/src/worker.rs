//! The slow work, kept off the window's thread: rendering the preview, finding
//! the smallest case, and writing downloads.
use crate::items::{self, Item, Size};
use crate::model::{Info, Logo, Model};
use crate::params::{Vals, P};
use crate::settings::LogoPick;
use crate::{export, logo, stl};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A design to work on.
#[derive(Clone)]
pub struct Job {
    pub vals: Vals,
    pub logo: Option<LogoPick>,
}
/// One part, ready for the graphics card: corner, then face normal.
pub struct Mesh {
    pub part: &'static str,
    pub data: Vec<[f32; 6]>,
    pub min: [f32; 3],
    pub max: [f32; 3],
}
pub struct Preview {
    pub meshes: Vec<Mesh>,
    pub info: Info,
    /// Hinge and latch axes: [y, z] each.
    pub hinge: [f32; 2],
    pub latch: [f32; 2],
    pub latches: usize,
    /// The logo's outline as triangles, centred, 1 wide.
    pub logo: Vec<[[f32; 2]; 3]>,
    pub took: Duration,
}
pub enum Done {
    /// How many designs this one catches up on, and what came of it.
    Preview(usize, Result<Preview, String>),
    Fit(Option<Size>, Vec<Item>),
    Logo(Result<Option<LogoPick>, String>),
    /// A download: which button, and where it went. None if it was cancelled.
    Saved(&'static str, Result<Option<PathBuf>, String>),
}

/// Turns a crash in the geometry into a message.
fn guard<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("Something went wrong making these parts. Change a setting and try again.".into()))
}
type Cache = Option<(LogoPick, Arc<Logo>)>;
fn build(job: &Job, cache: &mut Cache) -> Result<Model, String> {
    let art = match &job.logo {
        None => None,
        Some(l) => {
            if cache.as_ref().is_none_or(|c| c.0 != *l) {
                *cache = Some((l.clone(), logo::load(&l.data, l.threshold, l.invert)?.into()));
            }
            cache.as_ref().map(|c| c.1.clone())
        }
    };
    let m = Model::new(&job.vals, art);
    m.check()?;
    Ok(m)
}
fn mesh(m: &Model, part: &'static str) -> Result<Mesh, String> {
    let s = m.placed(part);
    s.status().map_err(|e| format!("The {part} could not be made: {e}"))?;
    let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
    let tris = stl::tris(&s);
    let mut data = Vec::with_capacity(tris.0.len() * 3);
    for t in &tris.0 {
        let n = stl::Tris::normal(t);
        for v in t {
            for k in 0..3 { min[k] = min[k].min(v[k]); max[k] = max[k].max(v[k]); }
            data.push([v[0], v[1], v[2], n[0], n[1], n[2]]);
        }
    }
    Ok(Mesh { part, data, min, max })
}
fn preview(job: &Job, cache: &mut Cache) -> Result<Preview, String> {
    let t = Instant::now();
    let m = build(job, cache)?;
    let mut parts = m.parts();
    // Latch pins swing with the lid, so they are their own part on screen.
    if m.pins && m.nl > 0 { parts.push("latchpins"); }
    let meshes: Result<Vec<Mesh>, String> = std::thread::scope(|s| {
        let jobs: Vec<_> = parts.iter().map(|p| { let m = &m; s.spawn(move || mesh(m, p)) }).collect();
        jobs.into_iter().map(|j| j.join().map_err(|_| "Something went wrong making these parts. Change a setting and try again.".to_string())?).collect()
    });
    let mut meshes = meshes?;
    meshes.retain(|m| !m.data.is_empty());
    let logo = m.logo_art.as_ref().map(|l| {
        let pts: Vec<[f64; 2]> = l.loops.iter().flatten().copied().collect();
        manifold3d::triangulate_polygons(&l.loops, 1e-9).unwrap_or_default().iter().map(|t| t.map(|i| pts[i as usize].map(|x| x as f32))).collect()
    }).unwrap_or_default();
    Ok(Preview { logo, meshes, info: m.info(), hinge: [m.yh as f32, m.hb as f32], latch: [m.yl as f32, m.hb as f32], latches: m.nl, took: t.elapsed() })
}

pub struct Worker {
    render: Sender<Job>,
    send: Sender<Done>,
    pub done: Receiver<Done>,
    wake: Arc<dyn Fn() + Send + Sync>,
}
impl Worker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        let (render, jobs) = channel::<Job>();
        let (send, done) = channel();
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        let (out, ping) = (send.clone(), wake.clone());
        std::thread::spawn(move || {
            let mut cache = None;
            while let Ok(mut job) = jobs.recv() {
                // Only the newest matters; a slider can queue many.
                let mut n = 1;
                while let Ok(newer) = jobs.try_recv() { job = newer; n += 1; }
                let r = guard(|| preview(&job, &mut cache));
                if out.send(Done::Preview(n, r)).is_err() { break; }
                ping();
            }
        });
        Worker { render, send, done, wake }
    }
    pub fn render(&self, job: Job) {
        let _ = self.render.send(job);
    }
    fn run(&self, f: impl FnOnce() -> Done + Send + 'static) {
        let (out, ping) = (self.send.clone(), self.wake.clone());
        std::thread::spawn(move || { let _ = out.send(f()); ping(); });
    }
    pub fn fit(&self, p: P, list: Vec<Item>, gap: f64) {
        self.run(move || {
            let size = catch_unwind(AssertUnwindSafe(|| items::fit_case(&p, &list, gap, Some(Duration::from_millis(2500))))).unwrap_or(None);
            Done::Fit(size, list)
        });
    }
    /// Asks for a picture and reads it.
    pub fn pick(&self, ask: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        self.run(move || Done::Logo(guard(|| {
            let Some(path) = ask() else { return Ok(None) };
            let data = std::fs::read(&path).map_err(|e| format!("That file could not be opened: {e}"))?;
            LogoPick::new(&path.file_name().unwrap_or_default().to_string_lossy(), data).map(Some)
        })));
    }
    /// Asks where to put a part ("all" for the zip), makes it and writes it.
    pub fn save(&self, job: Job, part: &'static str, ask: impl FnOnce(&str) -> Option<PathBuf> + Send + 'static) {
        self.run(move || Done::Saved(part, guard(|| {
            let m = build(&job, &mut None)?;
            let Some(path) = ask(&export::file_name(&m, part)) else { return Ok(None) };
            let data = if part == "all" { export::all(&m, &job.vals)? } else { export::part(&m, part)? };
            std::fs::write(&path, data).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
            Ok(Some(path))
        })));
    }
}
