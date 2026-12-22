//! A flat plan of squares, back row on top: finding the square under the
//! pointer, and painting areas made of joined squares.
use crate::tray::Square;
use eframe::egui::{vec2, CornerRadius, Color32, Painter, Pos2, Rect};

/// The line between two areas.
pub const GAP: f32 = 3.0;

#[derive(Clone, Copy)]
pub struct Board { pub rect: Rect, pub cols: i64, pub rows: i64 }
impl Board {
    pub fn square(&self, q: Square) -> Rect {
        let inner = self.rect.shrink(GAP);
        let step = vec2((inner.width() + GAP) / self.cols as f32, (inner.height() + GAP) / self.rows as f32);
        Rect::from_min_size(inner.min + vec2(q.0 as f32 * step.x, (self.rows - 1 - q.1) as f32 * step.y), step - vec2(GAP, GAP))
    }
    /// The square under a point; none close to its edges when `inset` is set,
    /// so that a drag only takes the squares it really crosses.
    pub fn at(&self, x: Pos2, inset: f32) -> Option<Square> {
        let f = |v: f32, n: i64| {
            let i = ((v * n as f32).floor() as i64).clamp(0, n - 1);
            let off = v * n as f32 - i as f32;
            (inset == 0.0 || (inset..=1.0 - inset).contains(&off)).then_some(i)
        };
        let r = self.rect;
        Some((f((x.x - r.left()) / r.width(), self.cols)?, self.rows - 1 - f((x.y - r.top()) / r.height(), self.rows)?))
    }
    /// Fills an area, with no line between its own squares.
    pub fn paint(&self, pt: &Painter, area: &[Square], fill: Color32) {
        let has = |c: i64, r: i64| area.contains(&(c, r));
        for &(c, y) in area {
            let b = self.square((c, y));
            let (e, w, n, s) = (has(c + 1, y), has(c - 1, y), has(c, y + 1), has(c, y - 1));
            let round = |x: bool| if x { 0 } else { 4 };
            pt.rect_filled(b, CornerRadius { nw: round(n || w), ne: round(n || e), se: round(s || e), sw: round(s || w) }, fill);
            if e { pt.rect_filled(Rect::from_min_max(b.right_top(), b.right_bottom() + vec2(GAP, 0.0)), 0.0, fill); }
            if n { pt.rect_filled(Rect::from_min_max(b.left_top() - vec2(0.0, GAP), b.right_top()), 0.0, fill); }
            if e && n && has(c + 1, y + 1) { pt.rect_filled(Rect::from_min_size(b.right_top() - vec2(0.0, GAP), vec2(GAP, GAP)), 0.0, fill); }
        }
    }
}
