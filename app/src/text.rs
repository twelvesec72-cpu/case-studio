//! Lettering: a line of text as outlines, sized like OpenSCAD's text().
use rustybuzz::{ttf_parser::{GlyphId, OutlineBuilder}, Face, UnicodeBuffer};

pub type Loops = Vec<Vec<[f64; 2]>>;

pub fn font(name: &str) -> &'static [u8] {
    match name {
        "Sans" => include_bytes!("../assets/fonts/LiberationSans-Regular.ttf"),
        "Serif Bold" => include_bytes!("../assets/fonts/LiberationSerif-Bold.ttf"),
        "Mono Bold" => include_bytes!("../assets/fonts/LiberationMono-Bold.ttf"),
        _ => include_bytes!("../assets/fonts/LiberationSans-Bold.ttf"),
    }
}

struct Pen {
    loops: Loops,
    at: [f64; 2],
    shift: [f64; 2],
    scale: f64,
    steps: usize,
}
impl Pen {
    fn put(&mut self, p: [f64; 2]) {
        let q = [(p[0] + self.shift[0]) * self.scale, (p[1] + self.shift[1]) * self.scale];
        if let Some(l) = self.loops.last_mut() {
            l.push(q);
        }
        self.at = p;
    }
}
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.loops.push(Vec::new());
        self.put([x as f64, y as f64]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.put([x as f64, y as f64]);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, c, b) = (self.at, [x1 as f64, y1 as f64], [x as f64, y as f64]);
        for i in 1..=self.steps {
            let t = i as f64 / self.steps as f64;
            let s = 1.0 - t;
            self.put([0, 1].map(|k| a[k] * s * s + 2.0 * c[k] * s * t + b[k] * t * t));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, c, d, b) = (self.at, [x1 as f64, y1 as f64], [x2 as f64, y2 as f64], [x as f64, y as f64]);
        for i in 1..=self.steps {
            let t = i as f64 / self.steps as f64;
            let s = 1.0 - t;
            self.put([0, 1].map(|k| a[k] * s * s * s + 3.0 * c[k] * s * s * t + 3.0 * d[k] * s * t * t + b[k] * t * t * t));
        }
    }
    fn close(&mut self) {}
}

/// `text` without control characters and anything the font cannot draw.
pub fn drawable(text: &str, font_name: &str) -> String {
    let face = Face::from_slice(font(font_name), 0);
    text.trim().chars().filter(|c| !c.is_control() && face.as_ref().is_some_and(|f| f.glyph_index(*c).is_some())).collect()
}
/// Each letter by itself, starting at x = 0, with how far along the line it goes and its width.
pub fn letters(text: &str, font_name: &str, size: f64, res: f64) -> Vec<(Loops, f64, f64)> {
    let face = Face::from_slice(font(font_name), 0).expect("built-in font");
    let scale = size * 100.0 / 72.0 / face.units_per_em() as f64;
    let mut x = 0.0;
    text.chars().map(|c| {
        let wide = face.glyph_index(c).and_then(|g| face.glyph_hor_advance(g)).unwrap_or(0) as f64 * scale;
        let l = (shape(c.encode_utf8(&mut [0; 4]), font_name, size, res).0, x, wide);
        x += wide;
        l
    }).collect()
}

/// Outlines of `text`, and the box round them: [x, y, width, height].
pub fn shape(text: &str, font_name: &str, size: f64, res: f64) -> (Loops, [f64; 4]) {
    let face = Face::from_slice(font(font_name), 0).expect("built-in font");
    // "size" is roughly the height of a capital: an em is 100/72 of it.
    let scale = size * 100.0 / 72.0 / face.units_per_em() as f64;
    let mut buf = UnicodeBuffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    let run = rustybuzz::shape(&face, &[], buf);
    let mut pen = Pen { loops: Vec::new(), at: [0.0; 2], shift: [0.0; 2], scale, steps: ((res / 8.0) as usize + 1).max(2) };
    // textmetrics() rounds each letter's box out to a 64/100000 grid.
    let grid = 0.00064 * 0.72 * face.units_per_em() as f64;
    let mut x = 0.0;
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for (g, p) in run.glyph_infos().iter().zip(run.glyph_positions()) {
        let id = GlyphId(g.glyph_id as u16);
        pen.shift = [x + p.x_offset as f64, p.y_offset as f64];
        if let Some(r) = face.outline_glyph(id, &mut pen) {
            if r.x_max > r.x_min && r.y_max > r.y_min {
                b[0] = b[0].min(pen.shift[0] + (r.x_min as f64 / grid).floor() * grid);
                b[1] = b[1].min(pen.shift[1] + (r.y_min as f64 / grid).floor() * grid);
                b[2] = b[2].max(pen.shift[0] + (r.x_max as f64 / grid).ceil() * grid);
                b[3] = b[3].max(pen.shift[1] + (r.y_max as f64 / grid).ceil() * grid);
            }
        }
        x += p.x_advance as f64;
    }
    pen.loops.retain(|l| l.len() >= 3);
    if b[2] <= b[0] {
        return (Vec::new(), [0.0; 4]);
    }
    (pen.loops, [b[0] * scale, b[1] * scale, (b[2] - b[0]) * scale, (b[3] - b[1]) * scale])
}
