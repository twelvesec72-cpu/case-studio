//! Hanging a bin on a wall. Everything is cut into a thicker back wall, so a
//! bin that hangs still stacks, and its back still sits flat.
//!
//! The cleat: a strip on the wall has a hook for each square, leaning away from
//! the wall; the bin drops behind the hooks. Each hook has a pocket of its own,
//! which keeps the roof that hangs on it short enough to print as a bridge.
use super::*;

/// Strip: plate against the wall, then the hooks standing on it.
/// As thin as a countersunk screw head and a safe grip allow, 4.6 mm in all.
const PLATE: f64 = 1.6;
const HOOK: f64 = 3.0;
/// What is left of the back wall behind a pocket.
const SKIN: f64 = 1.2;
const HOOK_WIDE: f64 = 20.0;
const HOOK_HIGH: f64 = 15.0;
/// Where a hook's sloping top meets the plate.
const CROTCH: f64 = HOOK_HIGH - HOOK;
const PLAY: f64 = 0.3;
/// How far a bin is lifted to go on or come off.
pub const LIFT: f64 = 2.5;
/// From the foot of the strip to the top of a bin hanging on it.
pub const STRIP_DOWN: f64 = HOOK_HIGH + PLAY + 2.9;
/// Lowest bin that has room for a cleat.
const CLEAT_MIN: f64 = STRIP_DOWN + LIFT + PLAY + 4.0;
/// Screws this far below the top edge.
const SCREW_DOWN: f64 = 12.0;

impl Bin {
    pub fn cleat(&self) -> bool { self.mount == "cleat" }
    pub fn screws(&self) -> bool { self.mount == "screws" }
    pub fn mounted(&self) -> bool { self.mount != "none" }
    /// Thickness of the back wall.
    pub(super) fn back(&self) -> f64 { match self.mount.as_str() { "cleat" => PLATE + HOOK + PLAY + SKIN, "screws" => BAND, _ => 0.0 } }
    pub(super) fn check_mount(&self) -> Result<(), String> {
        if self.cleat() && self.height < CLEAT_MIN - 0.01 { return Err(format!("There is no room for a cleat in a bin this low. Raise “Height” to {} mm.", CLEAT_MIN.ceil())); }
        if !self.screws() { return Ok(()); }
        if !self.open() { return Err("A screwdriver cannot reach the back of a closed bin. Choose the French cleat, or an open front.".into()); }
        let low = self.front_height + SCREW_DOWN + 6.0;
        if self.height < low { return Err(format!("A screwdriver has to pass over the front to reach the screws. Raise “Height” to {} mm, or lower “Front height”.", g6(low))); }
        Ok(())
    }
    /// A screw hole down from z = 0, its head flush there, `t` through.
    fn screw_hole(&self, t: f64) -> M {
        let (r, head) = (self.screw / 2.0, self.screw + 0.3);
        turned(&[(-t - 1.0, r), (r - head - 0.3, r), (-0.3, head), (1.0, head)], 0.0, 0.0)
    }
    /// Where the screws go through the back, from the left.
    fn screws_at(&self) -> Vec<f64> { if self.wide == 1.0 { vec![UNIT * 0.28, UNIT * 0.72] } else { (0..self.wide as i64).map(|i| (i as f64 + 0.5) * UNIT).collect() } }
    pub(super) fn mount_cuts(&self) -> Vec<M> {
        let (w, d) = (self.w(), self.d());
        if self.screws() {
            // Head inside, pointing to the wall.
            let hole = self.screw_hole(BAND).rotate(90.0, 0.0, 0.0).translate(0.0, d - GAP - BAND, self.height - SCREW_DOWN);
            return self.screws_at().iter().map(|x| hole.translate(*x, 0.0, 0.0)).collect();
        }
        if !self.cleat() { return Vec::new(); }
        // Profiles in (depth from the wall, height above the strip's foot).
        let (p, foot) = (PLATE + PLAY, -LIFT - PLAY);
        let plate = [[-1.0, foot], [p, foot], [p, CROTCH + 1.0 + PLAY], [0.0, CROTCH + 1.0 + PLAY + p], [-1.0, CROTCH + 1.0 + PLAY + p]];
        // The roof that hangs on the hook: a short flat to start the bridge, then 45 degrees.
        let tip = p + 0.8;
        let roof = |u: f64| CROTCH + u - PLATE;
        let end = PLATE + HOOK + PLAY;
        let hook = [[0.0, foot], [end, foot], [end, roof(end)], [tip, roof(tip)], [0.0, roof(tip)]];
        let run = |q: &[V2], x: f64, long: f64| {
            let q: Vec<V2> = q.iter().map(|q| [d - GAP - q[0], self.height - STRIP_DOWN + q[1]]).collect();
            xprism(&poly(&q), x, long)
        };
        let wide = HOOK_WIDE + 1.0;
        let mut out = vec![run(&plate, -1.0, w + 2.0)];
        out.extend((0..self.wide as i64).map(|i| run(&hook, (i as f64 + 0.5) * UNIT - wide / 2.0, wide)));
        out
    }
    /// The strip for the wall as printed: on its back, foot along y = 0.
    pub fn strip(&self) -> M {
        let plate = extrude(&smooth_box(GAP, 0.0, self.rail * UNIT - GAP, CROTCH + 1.0), PLATE);
        let side = [[PLATE - EPS, 0.0], [PLATE + HOOK, 0.0], [PLATE + HOOK, HOOK_HIGH], [PLATE + HOOK - 0.6, HOOK_HIGH - 0.6], [PLATE - EPS, CROTCH - EPS]];
        // Drawn as (y, z), so swap: depth is up when it prints.
        let q: Vec<V2> = side.iter().rev().map(|p| [p[1], p[0]]).collect();
        let hook = xprism(&poly(&q), -HOOK_WIDE / 2.0, HOOK_WIDE);
        let hole = self.screw_hole(PLATE + HOOK).translate(0.0, 6.5, PLATE + HOOK);
        let at = |m: &M| (0..self.rail as i64).map(|i| m.translate((i as f64 + 0.5) * UNIT, 0.0, 0.0)).collect::<Vec<_>>();
        let mut all = at(&hook);
        all.push(plate);
        cut(union(&all), at(&hole))
    }
    /// The strip where it is on the wall when this bin hangs on it.
    pub(super) fn strip_placed(&self) -> M { self.strip().rotate(90.0, 0.0, 0.0).translate(0.0, self.d() - GAP, self.height - STRIP_DOWN) }
}
fn smooth_box(x0: f64, y0: f64, x1: f64, y1: f64) -> X { grow(&square(x0 + 1.0, y0 + 1.0, x1 - x0 - 2.0, y1 - y0 - 2.0), 1.0, 32) }
