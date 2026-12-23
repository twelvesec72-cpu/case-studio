//! Hanging a bin on a wall. Everything is cut into a thicker back wall, so a
//! bin that hangs still stacks, and its back still sits flat.
//!
//! The cleat: a strip on the wall has one hook all along it, leaning away from
//! the wall. The bin has a slot right across its back, open at both ends, so it
//! hangs anywhere on the strip and slides along it. The lip that hangs on the hook
//! would start in mid-air when the bin prints, so thin fins hold it up; they snap out.
//! A small screw from inside the bin into the strip locks it where it hangs.
use super::*;

/// Strip: plate against the wall, then the hooks standing on it.
/// As thin as a countersunk screw head and a safe grip allow, 4.6 mm in all.
const PLATE: f64 = 1.6;
const HOOK: f64 = 3.0;
/// What is left of the back wall behind a pocket.
const SKIN: f64 = 1.6;
const HOOK_HIGH: f64 = 15.0;
/// Where a hook's sloping top meets the plate.
const CROTCH: f64 = HOOK_HIGH - HOOK;
const PLAY: f64 = 0.3;
/// How far a bin is lifted to go on or come off.
pub const LIFT: f64 = 2.5;
/// From the foot of the strip to the top of a bin hanging on it.
pub const STRIP_DOWN: f64 = HOOK_HIGH + PLAY + 2.9;
/// Snap-out fins: how thick, how far from the ends, and the longest bridge between two.
const FIN: f64 = 0.8;
const FIN_IN: f64 = 3.4;
const FIN_STEP: f64 = 13.0;
/// Lowest bin that has room for a cleat.
const CLEAT_MIN: f64 = STRIP_DOWN + LIFT + PLAY + 4.0;
/// Screws this far below the top edge.
const SCREW_DOWN: f64 = 12.0;
/// Lock screws: this far above the strip's foot, and this far in from the bin's sides.
/// Two of them never both land on the strip's own screws, wherever the bin hangs.
const LOCK_UP: f64 = 6.5;
const LOCK_IN: f64 = UNIT * 0.28;
/// Shaft and head of a 3 x 6 mm countersunk screw. Longer ones would reach the wall.
const LOCK_R: f64 = 1.6;
const LOCK_HEAD: f64 = 3.0;

impl Bin {
    pub fn cleat(&self) -> bool { self.mount == "cleat" }
    pub fn screws(&self) -> bool { self.mount == "screws" }
    pub fn mounted(&self) -> bool { self.mount != "none" }
    /// Thickness of the back wall.
    pub(super) fn back(&self) -> f64 { match self.mount.as_str() { "cleat" => PLATE + HOOK + PLAY + SKIN, "screws" => BAND, _ => 0.0 } }
    /// The least height that the front and the wall mount leave room for.
    pub(super) fn lowest(&self) -> f64 {
        let front = if self.open() { self.front_height + if self.screws() { SCREW_DOWN + 6.0 } else { 8.0 } } else { 0.0 };
        front.max(if self.cleat() { CLEAT_MIN } else { 0.0 })
    }
    /// The least height at which a screwdriver reaches the lock screws over the front.
    pub fn lock_from(&self) -> f64 { self.front_height + STRIP_DOWN - LOCK_UP + 6.0 }
    pub fn locks(&self) -> bool { self.cleat() && self.open() && self.height > self.lock_from() - 0.01 }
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
        let mut cuts = [&plate[..], &hook[..]].map(|q| self.back_bar(q, -1.0, w + 2.0)).to_vec();
        if self.locks() {
            let hole = turned(&[(-SKIN - 1.0, LOCK_R), (LOCK_R - LOCK_HEAD, LOCK_R), (0.0, LOCK_HEAD), (1.0, LOCK_HEAD)], 0.0, 0.0)
                .rotate(90.0, 0.0, 0.0).translate(0.0, d - GAP - self.back(), self.height - STRIP_DOWN + LOCK_UP);
            cuts.extend([LOCK_IN, w - LOCK_IN].map(|x| hole.translate(x, 0.0, 0.0)));
        }
        cuts
    }
    /// A profile in (depth from the wall, height above the strip's foot), run along x.
    fn back_bar(&self, q: &[V2], x: f64, long: f64) -> M {
        let q: Vec<V2> = q.iter().map(|q| [self.d() - GAP - q[0], self.height - STRIP_DOWN + q[1]]).collect();
        xprism(&poly(&q), x, long)
    }
    /// Fins that hold up the lip while the bin prints. They touch only its edge and
    /// the floor of the slot, both by a narrow neck, and snap out afterwards.
    pub fn fins(&self) -> M {
        if !self.cleat() { return M::empty(); }
        let (p, foot) = (PLATE + PLAY, -LIFT - PLAY);
        let (tip, top) = (p + 0.8, CROTCH + PLAY + 0.8);
        let side = [[1.8, foot - EPS], [2.8, foot - EPS], [2.8, foot + 0.2], [3.8, foot + 1.2], [3.8, top - 0.2 - (3.8 - tip)], [tip, top - 0.2], [tip, top + EPS],
            [p, top + EPS], [p, top - 0.2], [0.4, top - 0.2 - (p - 0.4)], [0.4, foot + 1.6], [1.8, foot + 0.2]];
        let (from, long) = (GAP + FIN_IN, self.w() - 2.0 * (GAP + FIN_IN));
        let n = (long / FIN_STEP).ceil();
        let all: Vec<M> = (0..=n as i64).map(|i| self.back_bar(&side, from + long * i as f64 / n - FIN / 2.0, FIN)).collect();
        union(&all).intersection(&slab(&self.outline(0.0), 0.0, self.height))
    }
    /// The strip for the wall as printed: on its back, foot along y = 0.
    pub fn strip(&self) -> M {
        let plate = extrude(&smooth_box(GAP, 0.0, self.rail * UNIT - GAP, CROTCH + 1.0), PLATE);
        let side = [[PLATE - EPS, 0.0], [PLATE + HOOK, 0.0], [PLATE + HOOK, HOOK_HIGH], [PLATE + HOOK - 0.6, HOOK_HIGH - 0.6], [PLATE - EPS, CROTCH - EPS]];
        // Drawn as (y, z), so swap: depth is up when it prints.
        let q: Vec<V2> = side.iter().rev().map(|p| [p[1], p[0]]).collect();
        let hook = xprism(&poly(&q), GAP, self.rail * UNIT - 2.0 * GAP);
        let t = PLATE + HOOK;
        let hole = self.screw_hole(t).translate(0.0, 6.5, t);
        // A groove that the tip of a lock screw drops into, wherever the bin is.
        let groove = xprism(&poly(&[[LOCK_UP - 0.7, t + 0.1], [LOCK_UP, t - 0.6], [LOCK_UP + 0.7, t + 0.1]]), -1.0, self.rail * UNIT + 2.0);
        cut(plate.union(&hook), (0..self.rail as i64).map(|i| hole.translate((i as f64 + 0.5) * UNIT, 0.0, 0.0)).chain([groove]).collect())
    }
    /// The strip where it is on the wall when this bin hangs on it.
    pub(super) fn strip_placed(&self) -> M { self.strip().rotate(90.0, 0.0, 0.0).translate(0.0, self.d() - GAP, self.height - STRIP_DOWN) }
}
fn smooth_box(x0: f64, y0: f64, x1: f64, y1: f64) -> X { grow(&square(x0 + 1.0, y0 + 1.0, x1 - x0 - 2.0, y1 - y0 - 2.0), 1.0, 32) }
