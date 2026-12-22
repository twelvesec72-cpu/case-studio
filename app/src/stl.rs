//! Solids to triangles for the screen and to STL files.
use crate::solid::M;

/// Triangles with corners in single precision, as an STL stores them.
#[derive(Clone, Default)]
pub struct Tris(pub Vec<[[f32; 3]; 3]>);

pub fn tris(m: &M) -> Tris {
    let (v, n, t) = m.to_mesh_f64();
    // Rounded first, so corners that meet still meet in the file; a triangle
    // that rounds away to nothing is dropped.
    let at = |i: u64| [0, 1, 2].map(|k| { let x = v[i as usize * n + k] as f32; if x == 0.0 { 0.0 } else { x } });
    Tris(t.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).collect())
}
impl Tris {
    pub fn normal(t: &[[f32; 3]; 3]) -> [f32; 3] {
        let d = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|k| a[k] as f64 - b[k] as f64);
        let (u, w) = (d(t[1], t[0]), d(t[2], t[0]));
        let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l > 0.0 { n.map(|x| (x / l) as f32) } else { [0.0; 3] }
    }
    pub fn stl(&self) -> Vec<u8> {
        self.stl_from("Case Studio")
    }
    /// The file, naming the program that made it.
    pub fn stl_from(&self, program: &str) -> Vec<u8> {
        let mut out = vec![0u8; 80];
        out[..program.len()].copy_from_slice(program.as_bytes());
        out.extend((self.0.len() as u32).to_le_bytes());
        for t in &self.0 {
            for v in std::iter::once(&Self::normal(t)).chain(t) {
                for x in v { out.extend(x.to_le_bytes()); }
            }
            out.extend([0, 0]);
        }
        out
    }
}
