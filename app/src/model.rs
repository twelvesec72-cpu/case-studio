//! The case, worked out from the settings: every size the parts share, the
//! checks that stop a design that cannot work, and the parts themselves.
//! A port of `hinged_case.scad`; names match it so the two can be read side by
//! side. Units: mm.
use crate::params::{P, Vals};
use crate::solid::*;
use crate::text;
use crate::texture::{self, Panel};
use std::f64::consts::SQRT_2;
use std::sync::Arc;

/// A logo's outline, centred on the origin and 1 wide.
#[derive(Clone, Debug)]
pub struct Logo {
    pub loops: text::Loops,
    pub aspect: f64,
}

/// What the page shows about a design.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub outer: String,
    pub inner: String,
    pub base: String,
    pub hardware: String,
    pub tray: String,
    pub texture: String,
    pub fit: String,
}

/// Lettering or a logo, placed on its face.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mark {
    pub on: bool,
    pub w0: f64,
    pub h0: f64,
    pub pad: f64,
    pub k: f64,
    pub w: f64,
    pub h: f64,
    pub cx: f64,
    pub cy: f64,
}

pub struct Model {
    pub p: P,
    pub logo_art: Option<Arc<Logo>>,
    text_art: text::Loops,
    text_box: [f64; 4],
    pub fnn: usize,
    pub wi: f64, pub di: f64, pub hi: f64,
    pub wo: f64, pub do_: f64, pub hb: f64, pub ht: f64, pub r: f64,
    pub kr: f64, pub web: f64,
    pub yh: f64, pub gh: f64, pub kh: f64,
    pub yl: f64, pub gl: f64, pub k_prong: f64, pub kl: f64,
    y_front: f64, arm_t: f64, tab_flare: f64, arm_in: f64,
    z_bar: f64, bar_r: f64, bar_flat: f64, prong_r: f64, webp: f64,
    jaw_in: f64, jaw_out: f64, z_ring: f64, pub z_latch_bot: f64,
    flat_back: f64, pub press: bool, pub nh: usize, pub hinge_x: Vec<f64>, pub nl: usize, pub latch_x: Vec<f64>,
    pub lip_room: f64, pub use_insert: bool, use_dividers: bool,
    tray_w: f64, tray_d: f64, cell_w: f64, cell_d: f64, pub tray_pockets: Vec<Vec<[i64; 4]>>,
    snap_z: f64, bead_h: f64, groove_d: f64,
    pub text: Mark, pub text_top: bool, text_side: bool, pub side_inlay: bool, pub inlay: bool, side_zc: f64,
    pub logo: Mark, pub logo_inlay: bool,
    pub patterned: bool, bevelled: bool,
    pub pans: Pans,
    pub pins: bool, pin_r: f64, pin_flat: f64,
    r_knuckle: f64, r_body: f64, r_hook: f64,
}
pub struct Pans {
    pub right_base: Panel, pub left_base: Panel, pub ends_lid: Panel, pub front_base: Panel,
    pub front_lid: Panel, pub back_base: Panel, pub back_lid: Panel, pub top: Panel,
}

const SEAM_GAP: f64 = 0.02;
const JAW_T: f64 = 1.5;
const TRAY_FILLET: f64 = 1.0;

/// Width and height of a w x h box turned by a degrees.
fn turned(w: f64, h: f64, a: f64) -> (f64, f64) {
    ((w * cosd(a)).abs() + (h * sind(a)).abs(), (w * sind(a)).abs() + (h * cosd(a)).abs())
}
/// Scale (at most 1) that fits a turned w x h box, plus pad all round, in aw x ah.
fn fit_k(w: f64, h: f64, a: f64, pad: f64, aw: f64, ah: f64) -> f64 {
    if w <= 0.0 || h <= 0.0 {
        return 1.0;
    }
    let (rw, rh) = turned(w, h, a);
    ((aw - 2.0 * pad) / rw).min((ah - 2.0 * pad) / rh).clamp(0.0, 1.0)
}
/// Which way a named corner lies from the centre.
fn side(position: &str) -> (f64, f64) {
    match position {
        "front left" => (-1.0, -1.0),
        "front right" => (1.0, -1.0),
        "back left" => (-1.0, 1.0),
        "back right" => (1.0, 1.0),
        _ => (0.0, 0.0),
    }
}
/// How far short of its radius the rounding ball stops (see the .scad).
fn ball_short(r: f64) -> f64 {
    r * (1.0 - cosd(15.0))
}
fn in_pocket(p: &[[i64; 4]], c: i64, r: i64) -> bool {
    p.iter().any(|m| c >= m[0] && c < m[0] + m[2] && r >= m[1] && r < m[1] + m[3])
}

impl Model {
    pub fn new(vals: &Vals, logo_art: Option<Arc<Logo>>) -> Self { Self::with(vals, logo_art, true) }
    /// Only good for `check`: the slow part, laying out the pattern, is left out.
    pub fn quick(vals: &Vals, logo_art: Option<Arc<Logo>>) -> Self { Self::with(vals, logo_art, false) }
    fn with(vals: &Vals, logo_art: Option<Arc<Logo>>, cells: bool) -> Self {
        let p = P::new(vals);
        let fnn = p.Resolution.max(3.0) as usize;
        let (wi, di, hi) = (p.Inner_width, p.Inner_depth, p.Inner_height);
        let (wo, do_) = (wi + 2.0 * p.Wall, di + 2.0 * p.Wall);
        let hb = p.Floor_thickness + hi - (p.Lid_height - p.Lid_top_thickness);
        let ht = hb + p.Lid_height;
        let r = p.Corner_radius;
        let kr = p.Knuckle_radius;
        let web = kr * SQRT_2 + kr + p.Swing_gap;
        let yh = do_ / 2.0 + kr + p.Swing_gap;
        let gh = p.Hinge_screw_length + p.Head_depth;
        let kh = (gh - 2.0 * p.Joint_gap) / 3.0;
        let yl = -(do_ / 2.0 + kr + p.Swing_gap);
        let gl = p.Latch_screw_length + p.Head_depth;
        let k_prong = 6.0;
        let kl = gl - 2.0 * k_prong - 2.0 * p.Joint_gap;
        let (arm_t, tab_h, tab_flare) = (2.5, 5.0, 2.0);
        let z_bar = hb - p.Latch_drop;
        let (bar_r, bar_flat, prong_r) = (2.2, 1.9, 3.5);
        let webp = prong_r * SQRT_2 + kr + p.Swing_gap;
        let jaw_in = bar_r + 0.1;
        let jaw_out = jaw_in + JAW_T;
        let z_ring = z_bar + p.Latch_preload;
        let z_latch_bot = z_ring - jaw_out - tab_h;

        let flat_back = wo - 2.0 * r;
        let press = p.Lid_style == "press-fit";
        let nh = if press { 0 } else if p.Hinge_count > 0.0 { p.Hinge_count as usize } else if flat_back >= 2.0 * gh + 40.0 { 2 } else { 1 };
        let span = flat_back - gh - 8.0;
        let hinge_x: Vec<f64> = match nh {
            0 => vec![],
            1 => vec![0.0],
            _ => (0..nh).map(|i| -span / 2.0 + i as f64 * span / (nh - 1) as f64).collect(),
        };
        let nl = if press || !p.Include_latch { 0 } else if p.Latch_count > 0.0 { p.Latch_count as usize } else if wo >= 170.0 { 2 } else { 1 };
        let latch_x = match nl {
            0 => vec![],
            1 => vec![0.0],
            _ => vec![-wo / 4.0, wo / 4.0],
        };
        let lip_room = hb - p.Floor_thickness - p.Lip_height - 0.5;

        let (tray_w, tray_d) = (wi - 2.0 * p.Insert_clearance, di - 2.0 * p.Insert_clearance);
        let (tc, tr) = (p.Tray_columns.max(1.0) as i64, p.Tray_rows.max(1.0) as i64);
        let cell_w = (tray_w - (tc + 1) as f64 * p.Tray_wall) / tc as f64;
        let cell_d = (tray_d - (tr + 1) as f64 * p.Tray_wall) / tr as f64;
        let mut tray_pockets: Vec<Vec<[i64; 4]>> = p.Tray_merges.iter().map(|m| {
            m.chunks_exact(4).filter(|m| m[0] < tc && m[1] < tr)
                .map(|m| [m[0], m[1], m[2].min(tc - m[0]), m[3].min(tr - m[1])]).collect::<Vec<_>>()
        }).filter(|b| !b.is_empty()).collect();
        let singles: Vec<_> = (0..tc).flat_map(|c| (0..tr).map(move |r| (c, r)))
            .filter(|&(c, r)| !tray_pockets.iter().any(|p| in_pocket(p, c, r)))
            .map(|(c, r)| vec![[c, r, 1, 1]]).collect();
        tray_pockets.extend(singles);

        let snap_z = hb - p.Lip_height / 2.0;
        let bead_h = p.Rim_gap + p.Snap_bead;
        let groove_d = p.Snap_bead + 0.15;

        // Lettering
        let has_text = !p.Lid_text.is_empty();
        let (text_art, text_box) = if has_text { text::shape(&p.Lid_text, &p.Text_font, p.Text_size, p.Resolution) } else { Default::default() };
        let (tw0, th0) = (text_box[2], text_box[3]);
        let tpad = if p.Text_style == "embossed" { 1.5 } else { 0.0 };
        let (top_w, top_d) = (wo - 2.0 * p.Edge_chamfer, do_ - 2.0 * p.Edge_chamfer);
        let text_top = has_text && p.Text_face == "lid top";
        let text_side = has_text && !text_top;
        let side_flat = if p.Text_face == "left end" || p.Text_face == "right end" { do_ - 2.0 * r } else { wo - 2.0 * r };
        let side_z0 = p.Edge_chamfer + 2.0;
        let side_z1 = (if press { snap_z - groove_d - 1.0 } else { hb - 2.0 })
            .min(if p.Text_face == "front" && nl > 0 { z_latch_bot.min(z_bar - webp) - 1.5 } else { hb })
            .min(if p.Text_face == "back" && nh > 0 { hb - web - 1.5 } else { hb });
        let side_zc = (side_z0 + side_z1) / 2.0;
        let (rw, rh) = if text_top { (top_w - 2.0 * p.Text_margin, top_d - 2.0 * p.Text_margin) } else { (side_flat - 4.0, side_z1 - side_z0) };
        let k = if has_text { fit_k(tw0, th0, p.Text_rotation, tpad, rw, rh) } else { 1.0 };
        let (w, h) = turned(tw0 * k, th0 * k, p.Text_rotation);
        let (sx, sy) = side(&p.Text_position);
        let text = Mark {
            on: has_text, w0: tw0, h0: th0, pad: tpad, k, w, h,
            cx: sx * (top_w / 2.0 - p.Text_margin - tpad - w / 2.0),
            cy: sy * (top_d / 2.0 - p.Text_margin - tpad - h / 2.0),
        };

        // Logo
        let has_logo = logo_art.is_some();
        let lpad = if p.Logo_style == "embossed" { 1.5 } else { 0.0 };
        let (lw0, lh0) = logo_art.as_ref().map_or((0.0, 0.0), |l| (p.Logo_width, p.Logo_width * l.aspect));
        let k = if has_logo { fit_k(lw0, lh0, p.Logo_rotation, lpad, top_w - 2.0 * p.Logo_margin, top_d - 2.0 * p.Logo_margin) } else { 1.0 };
        let (w, h) = turned(lw0 * k, lh0 * k, p.Logo_rotation);
        let (sx, sy) = side(&p.Logo_position);
        let logo = Mark {
            on: has_logo, w0: lw0, h0: lh0, pad: lpad, k, w, h,
            cx: sx * (top_w / 2.0 - p.Logo_margin - lpad - w / 2.0),
            cy: sy * (top_d / 2.0 - p.Logo_margin - lpad - h / 2.0),
        };

        // Patterned panels
        let patterned = p.Texture != "none" && p.Texture != "grooves";
        let bevelled = p.Pattern_bevel && (p.Texture == "honeycomb" || p.Texture == "diamond");
        let back_on = p.Texture_back == "on" || (p.Texture_back == "auto" && nh == 0);
        let tm = p.Texture_margin;
        let base_band = [p.Edge_chamfer + tm, if press { (hb - tm).min(snap_z - groove_d - 1.0) } else { hb - tm }];
        let lid_band = [hb + tm, ht - p.Edge_chamfer - tm];
        let (end_w, side_w) = (do_ - 2.0 * r - 2.0 * tm, wo - 2.0 * r - 2.0 * tm);
        let (base_h, lid_h) = (base_band[1] - base_band[0], lid_band[1] - lid_band[0]);
        let (base_zc, lid_zc) = ((base_band[0] + base_band[1]) / 2.0, (lid_band[0] + lid_band[1]) / 2.0);
        let bands = |xs: &[f64], g: f64| xs.iter().map(|x| [*x, 0.0, g / 2.0 + tm, 1000.0]).collect::<Vec<_>>();
        let (lb, hb_) = (bands(&latch_x, gl), bands(&hinge_x, gh));
        let mark = |on: bool, cx, cy, m: &Mark| on.then_some([cx, cy, m.w / 2.0 + m.pad + 2.0, m.h / 2.0 + m.pad + 2.0]);
        let side_box = |face: &str| mark(text_side && p.Text_face == face, 0.0, side_zc - base_zc, &text);
        let with = |a: &[[f64; 4]], b: Option<[f64; 4]>| a.iter().copied().chain(b).collect::<Vec<_>>();
        let pan = |on: bool, id: i64, w: f64, h: f64, rr: f64, zc: f64, boxes: Vec<[f64; 4]>|
            texture::panel(&p, on && patterned && cells, id, w, h, rr, zc, boxes);
        let pans = Pans {
            right_base: pan(p.Texture_ends, 1, end_w, base_h, 0.0, base_zc, with(&[], side_box("right end"))),
            left_base: pan(p.Texture_ends, 1, end_w, base_h, 0.0, base_zc, with(&[], side_box("left end"))),
            ends_lid: pan(p.Texture_ends, 1, end_w, lid_h, 0.0, lid_zc, vec![]),
            front_base: pan(p.Texture_front, 2, side_w, base_h, 0.0, base_zc, with(&lb, side_box("front"))),
            front_lid: pan(p.Texture_front, 2, side_w, lid_h, 0.0, lid_zc, lb.clone()),
            back_base: pan(back_on, 3, side_w, base_h, 0.0, base_zc, with(&hb_, side_box("back"))),
            back_lid: pan(back_on, 3, side_w, lid_h, 0.0, lid_zc, hb_.clone()),
            top: pan(p.Texture_lid_top, 4, wo - 2.0 * (p.Edge_chamfer + tm), do_ - 2.0 * (p.Edge_chamfer + tm),
                (r - p.Edge_chamfer - tm).max(0.0), 0.0,
                [mark(text_top, text.cx, text.cy, &text), mark(has_logo, logo.cx, logo.cy, &logo)].into_iter().flatten().collect()),
        };

        let pin_r = (p.Pivot_bore - p.Pin_clearance) / 2.0;
        Model {
            fnn, wi, di, hi, wo, do_, hb, ht, r, kr, web, yh, gh, kh, yl, gl, k_prong, kl,
            y_front: -do_ / 2.0, arm_t, tab_flare, arm_in: yl - kr + arm_t,
            z_bar, bar_r, bar_flat, prong_r, webp, jaw_in, jaw_out, z_ring, z_latch_bot,
            flat_back, press, nh, hinge_x, nl, latch_x, lip_room,
            use_insert: p.Include_insert && !p.Include_tray,
            use_dividers: p.Dividers_x + p.Dividers_y > 0.0 && !p.Include_tray,
            tray_w, tray_d, cell_w, cell_d, tray_pockets, snap_z, bead_h, groove_d,
            side_inlay: text_side && p.Text_style == "inlay", inlay: text_top && p.Text_style == "inlay",
            text, text_top, text_side, side_zc, text_art, text_box,
            logo_inlay: has_logo && p.Logo_style == "inlay", logo, logo_art,
            patterned, bevelled, pans,
            pins: p.Printed_pins && nh + nl > 0, pin_r, pin_flat: pin_r * 5.0 / 6.0,
            r_knuckle: p.Knuckle_rounding.min(k_prong / 2.0 - 0.5),
            r_body: p.Latch_rounding.min(arm_t / 2.0 - 0.15),
            r_hook: p.Latch_rounding.min(0.4),
            p,
        }
    }

    /// What is wrong with the design, in words, if anything is.
    pub fn check(&self) -> Result<(), String> { self.problem().map_or(Ok(()), |p| Err(p.1)) }
    /// The same, and which rule it breaks. `limits::CURES` is in this order.
    pub fn problem(&self) -> Option<(usize, String)> { self.rules().err() }
    fn rules(&self) -> Result<(), (usize, String)> {
        let p = &self.p;
        let up = |x: f64| g6((x * 10.0).ceil() / 10.0);
        let (nh, nl) = (self.nh as f64, self.nl as f64);
        let pd = p.Pattern_depth;
        let mut rule = 0;
        let mut need = |ok: bool, msg: String| { rule += 1; if ok { Ok(()) } else { Err((rule - 1, msg)) } };
        need(nh == 0.0 || self.hb >= self.web + 1.0, format!("Base is only {} mm tall; the hinge needs {}. Raise Inner_height or lower Lid_height.", g6(self.hb), up(self.web + 1.0)))?;
        need(nl == 0.0 || self.z_bar >= self.webp + 1.0, format!("Base is only {} mm tall; the latch needs {}. Raise Inner_height, or lower Lid_height or Latch_drop.", g6(self.hb), up(p.Latch_drop + self.webp + 1.0)))?;
        let cell = self.cell_w.min(self.cell_d);
        need(!p.Include_tray || cell >= 5.0, format!("Tray pockets would be only {} mm across. Use fewer {}", g6((cell.max(0.0) * 10.0).floor() / 10.0), if self.cell_w < self.cell_d { "columns." } else { "rows." }))?;
        need(!p.Include_tray || self.lip_room >= p.Tray_floor + 3.0, "The base is too shallow for a tray. Raise Inner_height or lower Lid_height.".into())?;
        need(nh == 0.0 || p.Lid_height >= self.web + p.Edge_chamfer + 0.5, format!("Lid_height must be at least {} for the hinge.", up(self.web + p.Edge_chamfer + 0.5)))?;
        need(p.Lid_height - p.Lid_top_thickness >= p.Rim_gap + p.Lip_thickness + 1.0, "Lid is too shallow for its lip; raise Lid_height.".into())?;
        need(self.flat_back >= nh * self.gh + (nh - 1.0) * 4.0, format!("Back wall flat ({} mm) is too short for {} hinge(s) of {} mm. Use a shorter screw, fewer hinges, or a smaller Corner_radius.", g6(round(self.flat_back * 10.0) / 10.0), self.nh, g6(self.gh)))?;
        need(nl == 0.0 || self.kl >= 6.0, "Latch screw too short for a usable latch; pick a longer one.".into())?;
        need(self.flat_back >= nl * (self.gl + 2.0), "Front wall too short for the latch(es).".into())?;
        need(p.Wall >= 1.2, "Wall too thin for the knuckle webs to anchor in.".into())?;
        need(!self.press || p.Lip_height >= 2.0 * self.bead_h + (p.Lip_height / 3.0).min(0.6) + 0.5, format!("Lip_height must be at least {} mm to carry the snap bead.", up(2.0 * self.bead_h + 1.1)))?;
        need(!self.press || p.Wall - self.groove_d >= 1.0, "Wall too thin for the snap groove; raise Wall or lower Snap_bead.".into())?;
        need(!self.press || self.hb - p.Floor_thickness > p.Lip_height + 1.0, "Base too shallow for the lid's lip.".into())?;
        need(!self.patterned || p.Wall - pd >= 1.2, format!("Pattern_depth leaves only {} mm of wall; keep at least 1.2.", g6(p.Wall - pd)))?;
        need(!(self.patterned && p.Texture_lid_top) || p.Lid_top_thickness - pd >= 1.0, "Pattern_depth is too deep for the lid top. Raise Lid_top_thickness or turn off Texture_lid_top.".into())?;
        need(!self.text_top || p.Lid_top_thickness - p.Text_depth >= 0.8, "Text_depth is too deep for the lid top; raise Lid_top_thickness or lower Text_depth.".into())?;
        need(!self.text_side || p.Wall - p.Text_depth >= 1.2, format!("Text_depth leaves only {} mm of wall under side text; keep at least 1.2.", g6(p.Wall - p.Text_depth)))?;
        need(!self.text.on || self.text.k * p.Text_size >= 2.5, format!("There is no room for this text on the {}: it would have to shrink below 2.5 mm tall. Shorten it, or pick another face.", p.Text_face))?;
        need(!self.logo.on || p.Lid_top_thickness - p.Logo_depth >= 0.8, "Logo_depth is too deep for the lid top; raise Lid_top_thickness or lower Logo_depth.".into())?;
        let (t, l) = (&self.text, &self.logo);
        need(!l.on || l.w.min(l.h) >= 3.0, "There is no room for the logo on the lid top; lower Logo_margin or the text beside it.".into())?;
        need(!(l.on && self.text_top)
            || (l.cx - t.cx).abs() >= (l.w + t.w) / 2.0 + l.pad + t.pad + 1.0
            || (l.cy - t.cy).abs() >= (l.h + t.h) / 2.0 + l.pad + t.pad + 1.0,
            "The logo and the lid text overlap. Put one of them in a corner, or make them smaller.".into())?;
        need(!(self.bevelled && p.Texture == "honeycomb") || p.Pattern_size - 2.0 * pd >= 1.0, "Cells too small for a 45 deg bevel at this depth. Raise Pattern_size or lower Pattern_depth.".into())?;
        need(!(self.bevelled && p.Texture == "diamond") || p.Pattern_size / 2.0 - pd * SQRT_2 >= 0.5, "Diamonds too small for a 45 deg bevel at this depth. Raise Pattern_size or lower Pattern_depth.".into())
    }

    pub fn info(&self) -> Info {
        let p = &self.p;
        let (nh, nl) = (self.nh, self.nl);
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let over = if nl > 0 { format!("; {} mm deep over hinge and latch", g6(self.do_ + 4.0 * self.kr + 2.0 * p.Swing_gap)) }
            else if nh > 0 { format!("; {} mm deep over the hinge", g6(self.do_ + 2.0 * self.kr + p.Swing_gap)) } else { String::new() };
        let shrunk = |m: &Mark| m.on && m.k < 0.999;
        let mut fit = Vec::new();
        if shrunk(&self.text) { fit.push(format!("text {} mm tall", g6(round(self.text.k * p.Text_size * 10.0) / 10.0))); }
        if shrunk(&self.logo) { fit.push(format!("logo {} mm wide", g6(round(self.logo.k * p.Logo_width)))); }
        let a = &self.pans;
        let n = |p: &Panel| p.cells.len();
        Info {
            outer: format!("{} x {} x {} mm body{over}", g6(self.wo), g6(self.do_), g6(self.ht)),
            inner: format!("{} x {} x {} mm (lip takes {} mm round the rim)", g6(self.wi), g6(self.di), g6(self.hi), g6(p.Lip_height)),
            base: format!("{} mm tall; LID {} mm", g6(self.hb), g6(p.Lid_height)),
            hardware: if self.pins { format!("none ({} printed pin{})", nh + nl, s(nh + nl)) }
                else if nh + nl > 0 {
                    let l = if nl > 0 { format!(" + {nl} x M3x{}", g6(p.Latch_screw_length)) } else { String::new() };
                    format!("{nh} x M3x{}{l} socket head, {} x M3 hex nut", g6(p.Hinge_screw_length), nh + nl)
                } else { "none (press-fit lid)".into() },
            tray: if p.Include_tray { format!("{} pocket{}, {} mm deep", self.tray_pockets.len(), s(self.tray_pockets.len()), g6(round((self.lip_room - p.Tray_floor) * 10.0) / 10.0)) } else { String::new() },
            texture: if texture::across(&p.Texture) { format!("{}: across each panel", p.Texture) }
                else if self.patterned {
                    format!("{}: base {} cells; lid {} cells", p.Texture, n(&a.right_base) + n(&a.left_base) + n(&a.front_base) + n(&a.back_base),
                        2 * n(&a.ends_lid) + n(&a.front_lid) + n(&a.back_lid) + n(&a.top))
                } else { String::new() },
            fit: fit.join(" · "),
        }
    }

    // ------------------------------------------------------- primitives ---
    fn rrect(&self, w: f64, d: f64, r: f64) -> X {
        let rr = r.min(w / 2.0 - EPS).min(d / 2.0 - EPS).max(EPS);
        // A corner clamped to (near) sharp gets few steps: many round a tiny arc
        // leave corners nanometres apart.
        grow(&square_c(w - 2.0 * rr, d - 2.0 * rr), rr, if rr < 0.05 { 4 } else { self.fnn })
    }
    fn outline(&self, inset: f64) -> X {
        self.rrect(self.wo - 2.0 * inset, self.do_ - 2.0 * inset, self.r - inset)
    }
    fn slab(&self, z0: f64, h: f64, inset: f64) -> M {
        extrude(&self.outline(inset), h).translate(0.0, 0.0, z0)
    }
    /// Body block with 45 degree chamfers top and bottom.
    fn cblock(&self, z0: f64, h: f64, cb: f64, ct: f64) -> M {
        let face = |z: f64, c: f64| extrude(&self.rrect(self.wo - 2.0 * c, self.do_ - 2.0 * c, (self.r - c).max(self.r.min(0.5))), EPS).translate(0.0, 0.0, z);
        hull(&[face(z0, cb), self.slab(z0 + cb, h - cb - ct, 0.0), face(z0 + h - EPS, ct)])
    }
    /// Outside corners rounded by shrinking, then growing back.
    fn rounded_2d(&self, x: &X, r: f64) -> X {
        if r > 0.0 { grow(&miter(x, -r), r, self.fnn) } else { x.clone() }
    }
    /// Prism along X with every edge rounded to r, ends included.
    fn rounded_prism(&self, x: &X, x0: f64, len: f64, r: f64) -> M {
        if r <= 0.0 {
            return xprism(x, x0, len);
        }
        rounded_bar(&miter(x, -r), x0 + r, len - 2.0 * r, &ball_pts(r, 12))
    }
    /// Knuckle on axis (ya, za), anchored to a wall face at y = yw.
    /// side = -1 keeps its web below the parting line (base), +1 above (lid).
    fn knuckle(&self, x0: f64, len: f64, ya: f64, yw: f64, side: f64) -> M {
        let (za, kr, web, r) = (self.hb, self.kr, self.web, self.r_knuckle);
        let (root, gap) = (1.0 + r, if r > 0.0 { 0.2 } else { SEAM_GAP });
        let into = yw > ya;
        let ring = circle(kr, self.fnn).translate(ya, za);
        let anchor = square(if into { yw } else { yw - root }, if side > 0.0 { za } else { za - web }, root, web);
        let keep = square(ya.min(yw) - kr - 2.0, if side > 0.0 { za + gap } else { za - web - 2.0 }, (ya - yw).abs() + 2.0 * kr + 4.0, web + 2.0 - gap);
        let shape = ring.union(&hull2(&[ring.clone(), anchor]).intersection(&keep));
        self.rounded_prism(&self.rounded_2d(&shape, r), x0, len, r)
    }
    /// Pin bore through a joint, with a head counterbore at -X and a nut trap at +X.
    fn pin_holes(&self, xc: f64, g: f64, ya: f64, out: &mut Vec<M>) {
        let p = &self.p;
        let mut bore = |x: f64, r: f64, h: f64, n: usize|
            out.push(cylinder(r, h, n).rotate(0.0, 90.0, 0.0).translate(x, ya, self.hb));
        bore(xc - g / 2.0 - 1.0, p.Pivot_bore / 2.0, g + 2.0, self.fnn);
        bore(xc - g / 2.0 - 1.0, p.Head_bore / 2.0, p.Head_depth + 1.0, self.fnn);
        bore(xc + g / 2.0 - p.Nut_depth, p.Nut_flats / 3f64.sqrt(), p.Nut_depth + 1.0, 6);
    }
    fn end_grooves(&self, z0: f64, z1: f64, cuts: &mut Vec<M>) {
        let len = self.do_ - 2.0 * self.r - 4.0;
        let out = 0.3;
        let s = (self.p.Groove_depth + out) * SQRT_2;
        if len <= 4.0 || z1 <= z0 {
            return;
        }
        let n = ((z1 - z0) / self.p.Groove_pitch + 1e-9).floor() as usize;
        let bar = M::cube(s, len, s, true).rotate(0.0, 45.0, 0.0);
        for side in [-1.0, 1.0] {
            for i in 0..=n {
                cuts.push(bar.translate(side * (self.wo / 2.0 + out), 0.0, z0 + i as f64 * self.p.Groove_pitch));
            }
        }
    }
    /// V-shaped ring pointing outward, for the press-fit bead and its groove.
    fn vring(&self, zc: f64, inset: f64, h: f64, keep: f64) -> M {
        cut(hull(&[self.slab(zc - h, EPS, inset), self.slab(zc - EPS / 2.0, EPS, inset - h), self.slab(zc + h - EPS, EPS, inset)]),
            vec![self.slab(zc - h - 1.0, 2.0 * h + 2.0, keep)])
    }

    // ----------------------------------------------------------- faces ---
    fn on_right(&self, m: &M, zc: f64) -> M {
        m.rotate(90.0, 0.0, 90.0).translate(self.wo / 2.0, 0.0, zc)
    }
    fn on_front(&self, m: &M, zc: f64) -> M {
        m.rotate(90.0, 0.0, 0.0).translate(0.0, -self.do_ / 2.0, zc)
    }
    fn pattern_walls(&self, right: &Panel, left: &Panel, front: &Panel, back: &Panel, cuts: &mut Vec<M>) {
        let cutter = |p: &Panel| texture::cutter(&self.p, p);
        cuts.push(self.on_right(&cutter(right), right.zc));
        cuts.push(self.on_right(&cutter(left), left.zc).mirror([1.0, 0.0, 0.0]));
        cuts.push(self.on_front(&cutter(front), front.zc));
        cuts.push(self.on_front(&cutter(back), back.zc).mirror([0.0, 1.0, 0.0]));
    }
    /// A base wall, the right way round to read from outside.
    fn face_frame(&self, m: &M) -> M {
        let z = self.side_zc;
        match self.p.Text_face.as_str() {
            "front" => m.rotate(90.0, 0.0, 0.0).translate(0.0, -self.do_ / 2.0, z),
            "back" => m.rotate(90.0, 0.0, 180.0).translate(0.0, self.do_ / 2.0, z),
            "right end" => m.rotate(90.0, 0.0, 90.0).translate(self.wo / 2.0, 0.0, z),
            _ => m.rotate(90.0, 0.0, -90.0).translate(-self.wo / 2.0, 0.0, z),
        }
    }

    // ------------------------------------------------------------ base ---
    fn latch_bar(&self, xc: f64, out: &mut Vec<M>) {
        let r = self.r_knuckle;
        let prong = self.rounded_2d(&hull2(&[
            circle(self.prong_r, self.fnn).translate(self.yl, self.z_bar),
            square(self.y_front, self.z_bar - self.webp, 1.0 + r, self.webp + self.prong_r)]), r);
        for x0 in [xc - self.gl / 2.0, xc + self.gl / 2.0 - self.k_prong] {
            out.push(self.rounded_prism(&prong, x0, self.k_prong, r));
        }
        let bar = circle(self.bar_r, self.fnn).intersection(&square(-5.0, -self.bar_flat, 10.0, 10.0)).translate(self.yl, self.z_bar);
        out.push(xprism(&bar, xc - self.gl / 2.0 + 2.0, self.gl - 4.0));
    }
    fn dividers(&self) -> M {
        let p = &self.p;
        let dh = if p.Divider_height > 0.0 { p.Divider_height.min(self.lip_room) } else { self.lip_room };
        let (t, z) = (p.Divider_thickness, p.Floor_thickness - EPS);
        let mut walls = Vec::new();
        let (nx, ny) = (p.Dividers_x as i64, p.Dividers_y as i64);
        for i in 1..=nx {
            walls.push(M::cube(t, self.do_, dh + EPS, false).translate(-self.wi / 2.0 + i as f64 * self.wi / (nx + 1) as f64 - t / 2.0, -self.do_ / 2.0, z));
        }
        for i in 1..=ny {
            walls.push(M::cube(self.wo, t, dh + EPS, false).translate(-self.wo / 2.0, -self.di / 2.0 + i as f64 * self.di / (ny + 1) as f64 - t / 2.0, z));
        }
        self.slab(z, dh + EPS, p.Wall / 2.0).intersection(&union(&walls))
    }
    pub fn base(&self) -> M {
        let p = &self.p;
        let mut body = vec![self.cblock(0.0, self.hb, p.Edge_chamfer, 0.0)];
        let mut cuts = vec![self.slab(p.Floor_thickness, self.hb, p.Wall)];
        for &x in &self.hinge_x {
            body.push(self.knuckle(x - self.gh / 2.0, self.kh, self.yh, self.do_ / 2.0, -1.0));
            body.push(self.knuckle(x + self.gh / 2.0 - self.kh, self.kh, self.yh, self.do_ / 2.0, -1.0));
            self.pin_holes(x, self.gh, self.yh, &mut cuts);
        }
        for &x in &self.latch_x {
            self.latch_bar(x, &mut body);
        }
        if self.press {
            cuts.push(self.vring(self.snap_z, p.Wall, self.groove_d, p.Wall + 1.0));
        }
        if p.Texture == "grooves" {
            self.end_grooves(p.Edge_chamfer + 2.0, if self.press { self.snap_z - self.groove_d - 1.0 } else { self.hb - 2.0 }, &mut cuts);
        }
        if self.patterned {
            let a = &self.pans;
            self.pattern_walls(&a.right_base, &a.left_base, &a.front_base, &a.back_base, &mut cuts);
        }
        if self.text_side {
            let t = extrude(&self.sunk(&self.text_shape(), &self.p.Text_style, self.text.pad), p.Text_depth + 0.5);
            cuts.push(self.face_frame(&t.translate(0.0, 0.0, -p.Text_depth)));
        }
        let m = cut(union(&body), cuts);
        if self.use_dividers { m.union(&self.dividers()) } else { m }
    }

    // --------------------------------------------------- text and logo ---
    /// What is cut for a mark: embossed cuts a recess round it, others the mark.
    fn sunk(&self, x: &X, style: &str, pad: f64) -> X {
        if style == "embossed" { grow(x, pad, self.fnn).difference(x) } else { x.clone() }
    }
    fn text_shape(&self) -> X {
        let b = self.text_box;
        X::from_polygons_with_fill_rule(&self.text_art, FillRule::NonZero)
            .translate(-b[0] - b[2] / 2.0, -b[1] - b[3] / 2.0)
            .scale(self.text.k, self.text.k).rotate(self.p.Text_rotation)
    }
    fn text_2d(&self) -> X {
        self.text_shape().translate(self.text.cx, self.text.cy)
    }
    fn logo_2d(&self) -> X {
        let Some(l) = &self.logo_art else { return X::empty() };
        let w = self.logo.w0 * self.logo.k;
        X::from_polygons_with_fill_rule(&l.loops, FillRule::NonZero).scale(w, w)
            .rotate(self.p.Logo_rotation).translate(self.logo.cx, self.logo.cy)
    }
    /// The side lettering's inlay; it rides with the base.
    pub fn base_inlay(&self) -> M {
        self.face_frame(&extrude(&self.text_shape(), self.p.Text_depth).translate(0.0, 0.0, -self.p.Text_depth))
    }
    /// Everything that fills an inlay on the lid, as one part.
    pub fn lid_inlay(&self) -> M {
        let mut parts = Vec::new();
        for (on, x, d) in [(self.inlay, self.text_2d(), self.p.Text_depth), (self.logo_inlay, self.logo_2d(), self.p.Logo_depth)] {
            if on { parts.push(extrude(&x, d).translate(0.0, 0.0, self.ht - d)); }
        }
        union(&parts)
    }

    // ------------------------------------------------------------- lid ---
    pub fn lid(&self) -> M {
        let p = &self.p;
        let (hb, lip) = (self.hb, p.Lip_height);
        let lip_in = p.Wall + p.Rim_gap + p.Lip_thickness;
        let ch = (lip / 3.0).min(0.6);
        let mut body = vec![
            self.cblock(hb, p.Lid_height, 0.0, p.Edge_chamfer),
            hull(&[self.slab(hb - lip, EPS, p.Wall + p.Rim_gap + ch), self.slab(hb - lip + ch, lip - ch + EPS, p.Wall + p.Rim_gap)]),
        ];
        // Inside the lip, then a 45 degree shoulder out to the lid wall, which is
        // what lets the lid print upside down with no supports.
        let mut cuts = vec![
            self.slab(hb - lip - 1.0, lip + 1.0 + EPS, lip_in),
            hull(&[self.slab(hb, EPS, lip_in), self.slab(hb + lip_in - p.Wall, p.Lid_height - p.Lid_top_thickness - (lip_in - p.Wall), p.Wall)]),
        ];
        if self.press {
            body.push(self.vring(self.snap_z, p.Wall + p.Rim_gap, self.bead_h, p.Wall + p.Rim_gap + p.Lip_thickness / 2.0));
        }
        for &x in &self.hinge_x {
            body.push(self.knuckle(x - self.kh / 2.0, self.kh, self.yh, self.do_ / 2.0, 1.0));
            self.pin_holes(x, self.gh, self.yh, &mut cuts);
        }
        for &x in &self.latch_x {
            body.push(self.knuckle(x - self.gl / 2.0, self.k_prong, self.yl, self.y_front, 1.0));
            body.push(self.knuckle(x + self.gl / 2.0 - self.k_prong, self.k_prong, self.yl, self.y_front, 1.0));
            self.pin_holes(x, self.gl, self.yl, &mut cuts);
        }
        if p.Texture == "grooves" {
            self.end_grooves(hb + 2.0, self.ht - p.Edge_chamfer - 2.0, &mut cuts);
        }
        if self.patterned {
            let a = &self.pans;
            self.pattern_walls(&a.ends_lid, &a.ends_lid, &a.front_lid, &a.back_lid, &mut cuts);
            cuts.push(texture::cutter(p, &a.top).translate(0.0, 0.0, self.ht));
        }
        for (on, x, style, pad, d) in [(self.logo.on, self.logo_2d(), &p.Logo_style, self.logo.pad, p.Logo_depth),
            (self.text_top, self.text_2d(), &p.Text_style, self.text.pad, p.Text_depth)] {
            if on { cuts.push(extrude(&self.sunk(&x, style, pad), d + 0.5).translate(0.0, 0.0, self.ht - d)); }
        }
        cut(union(&body), cuts)
    }

    // ----------------------------------------------------------- latch ---
    pub fn latch(&self, xc: f64) -> M {
        let p = &self.p;
        let (yl, hb, kr, kl, zr) = (self.yl, self.hb, self.kr, self.kl, self.z_ring);
        // Knuckle, arm and thumb tab.
        let foot = zr - self.jaw_out + EPS;
        let arm = X::batch_union(&[
            hull2(&[circle(kr, self.fnn).translate(yl, hb), square(yl - kr, hb - kr, self.arm_t, kr)]),
            square(yl - kr, zr - self.jaw_out, self.arm_t, hb - zr + self.jaw_out),
            poly(&[[self.arm_in, foot], [yl - kr, foot], [yl - kr - self.tab_flare, self.z_latch_bot], [self.arm_in, self.z_latch_bot]]),
        ]);
        // Snap jaw: a C round the bar, open towards the wall.
        let (mt, mb, ym) = (self.bar_r - p.Latch_snap, self.bar_flat - p.Latch_snap, 1.45);
        let jaw = circle(self.jaw_out, self.fnn).union(&square(-kr + 0.6, -self.jaw_out, kr - 0.6, 2.0 * self.jaw_out))
            .difference(&circle(self.jaw_in, self.fnn).intersection(&square(-5.0, -self.bar_flat - 0.1, 5.0 + ym, 10.0)))
            .difference(&poly(&[[0.0, -mb], [ym + 0.4, -mb], [ym + 3.4, -mb - 3.0], [ym + 3.4, mt + 3.0], [ym + 0.4, mt], [0.0, mt]]))
            .translate(yl, zr);
        let body = self.rounded_prism(&self.rounded_2d(&arm, self.r_body), xc - kl / 2.0, kl, self.r_body)
            .union(&self.rounded_prism(&self.rounded_2d(&jaw, self.r_hook), xc - kl / 2.0, kl, self.r_hook));
        let room = circle(self.jaw_in, self.fnn).intersection(&square(-5.0, -self.bar_flat - 0.1, 5.0, 10.0)).translate(yl, zr);
        cut(body, vec![
            cylinder(p.Pivot_bore / 2.0, kl + 2.0, self.fnn).rotate(0.0, 90.0, 0.0).translate(xc - kl / 2.0 - 1.0, yl, hb),
            xprism(&room, xc - kl / 2.0 - 1.0, kl + 2.0)])
    }

    // ---------------------------------------------------- printed pins ---
    /// x = 0 on the pocket floor, shank towards +x, bed towards -z.
    fn pin(&self, g: f64) -> M {
        let p = &self.p;
        let r = self.pin_r;
        let step = g - p.Nut_depth - p.Head_depth;
        let tip = g - p.Nut_depth - 0.3;
        let barb = step + 0.3;
        let out = p.Pivot_bore / 2.0 + 0.35 - r;
        let round = circle(r, self.fnn);
        let sec = |x: f64, dy: f64| xprism(&round.translate(dy, 0.0), x, 0.02);
        let mut parts = vec![
            xprism(&circle((p.Nut_flats - p.Pin_clearance) / 3f64.sqrt(), 6), -(p.Nut_depth - 0.2), p.Nut_depth - 0.2),
            xprism(&round, -0.5, barb + 0.6),
        ];
        for s in [-1.0, 1.0] {
            parts.push(hull(&[sec(barb, s * out), sec(barb + 0.5, s * out), sec(tip - 0.02, -s * 0.3)])
                .intersection(&M::cube(g, 10.0, 10.0, false).translate(0.0, if s > 0.0 { 0.0 } else { -10.0 }, -5.0)));
        }
        let slot = |x: f64| cylinder(0.5, 10.0, 24).translate(x, 0.0, -5.0);
        cut(union(&parts), vec![hull(&[slot(step - 7.0), slot(tip + 2.0)])])
            .intersection(&M::cube(g + 20.0, 20.0, 20.0, false).translate(-10.0, -10.0, -self.pin_flat))
    }
    fn placed_pins(&self, xs: &[f64], g: f64, ya: f64) -> M {
        let pin = self.pin(g).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 180.0);
        union(&xs.iter().map(|x| pin.translate(x + g / 2.0 - self.p.Nut_depth, ya, self.hb)).collect::<Vec<_>>())
    }

    // ---------------------------------------------------------- inside ---
    pub fn insert(&self) -> M {
        let p = &self.p;
        let ih = if p.Insert_height > 0.0 { p.Insert_height.min(self.lip_room) } else { self.lip_room };
        let top = p.Floor_thickness + ih;
        let notch = (ih * 0.6).min(12.0);
        let mut cuts: Vec<M> = p.Pockets.iter().map(|k| {
            let [x, y, w, d, c, r] = k.v;
            let shape = if k.circle { circle(w / 2.0, self.fnn) } else { self.rrect(w, d, r) };
            extrude(&shape, c + 1.0).translate(x, y, top - c)
        }).collect();
        if p.Insert_finger_notches {
            for s in [-1.0, 1.0] {
                cuts.push(cylinder(9.0, notch + 1.0, self.fnn).translate(s * self.wi / 2.0, 0.0, top - notch));
            }
        }
        cut(self.slab(p.Floor_thickness, ih, p.Wall + p.Insert_clearance), cuts)
    }
    /// One tray pocket's outline: a plain block, or cells joined over the walls.
    fn tray_pocket(&self, k: &[[i64; 4]]) -> X {
        let t = self.p.Tray_wall;
        let (cw, cd) = (self.cell_w, self.cell_d);
        let at = |c: i64, r: i64| (-self.tray_w / 2.0 + t + c as f64 * (cw + t), -self.tray_d / 2.0 + t + r as f64 * (cd + t));
        if let [m] = k {
            let (w, d) = (m[2] as f64 * (cw + t) - t, m[3] as f64 * (cd + t) - t);
            let (x, y) = at(m[0], m[1]);
            return self.rrect(w, d, TRAY_FILLET).translate(x + w / 2.0, y + d / 2.0);
        }
        let (over, up) = (t + cw / 2.0, t + cd / 2.0);
        let mut sq = Vec::new();
        for c in 0..self.p.Tray_columns as i64 {
            for r in 0..self.p.Tray_rows as i64 {
                if !in_pocket(k, c, r) {
                    continue;
                }
                let (e, n) = (in_pocket(k, c + 1, r), in_pocket(k, c, r + 1));
                let (x, y) = at(c, r);
                sq.push(square(x, y, cw + if e { over } else { 0.0 }, cd));
                if n { sq.push(square(x, y, cw, cd + up)); }
                if e && n && in_pocket(k, c + 1, r + 1) { sq.push(square(x, y, cw + over, cd + up)); }
            }
        }
        grow(&miter(&X::batch_union(&sq), -TRAY_FILLET), TRAY_FILLET, self.fnn)
    }
    pub fn tray(&self) -> M {
        let p = &self.p;
        let inset = p.Wall + p.Insert_clearance;
        let mut holes = X::batch_union(&self.tray_pockets.iter().map(|k| self.tray_pocket(k)).collect::<Vec<_>>());
        if self.r - inset - p.Tray_wall > TRAY_FILLET + 0.01 {
            holes = holes.intersection(&self.outline(inset + p.Tray_wall));
        }
        cut(self.slab(p.Floor_thickness, self.lip_room, inset), vec![extrude(&holes, self.lip_room).translate(0.0, 0.0, p.Floor_thickness + p.Tray_floor)])
    }

    // --------------------------------------------------------- outputs ---
    /// The parts this design has, in the order they are listed.
    pub fn parts(&self) -> Vec<&'static str> {
        let all = [("base", true), ("lid", true), ("latch", self.nl > 0), ("insert", self.use_insert), ("tray", self.p.Include_tray),
            ("text", self.inlay || self.logo_inlay), ("baseinlay", self.side_inlay), ("pins", self.pins)];
        all.into_iter().filter(|a| a.1).map(|a| a.0).collect()
    }
    /// A part where it sits in the closed case. `latchpins` swing with the lid.
    pub fn placed(&self, part: &str) -> M {
        match part {
            "base" => self.base(),
            "lid" => self.lid(),
            "latch" => {
                let l = self.latch(0.0);
                union(&self.latch_x.iter().map(|x| l.translate(*x, 0.0, 0.0)).collect::<Vec<_>>())
            }
            "insert" => self.insert(),
            "tray" => self.tray(),
            "text" => self.lid_inlay(),
            "baseinlay" => self.base_inlay(),
            "pins" => self.placed_pins(&self.hinge_x, self.gh, self.yh),
            "latchpins" => self.placed_pins(&self.latch_x, self.gl, self.yl),
            _ => M::empty(),
        }
    }
    /// A part turned the way it prints.
    pub fn printed(&self, part: &str) -> M {
        let floor = -self.p.Floor_thickness;
        match part {
            "lid" | "text" => self.placed(part).rotate(180.0, 0.0, 0.0).translate(0.0, 0.0, self.ht),
            "latch" => self.latch(0.0).translate(0.0, -self.yl, -(self.hb + self.z_latch_bot) / 2.0).rotate(0.0, -90.0, 0.0)
                .translate(0.0, 0.0, self.kl / 2.0 - ball_short(self.r_body.min(self.r_hook))),
            "insert" | "tray" => self.placed(part).translate(0.0, 0.0, floor),
            "pins" => {
                let (h, l) = (self.pin(self.gh), self.pin(self.gl));
                let all: Vec<M> = (0..self.nh + self.nl).map(|i| if i < self.nh { &h } else { &l }.translate(0.0, i as f64 * 10.0, self.pin_flat)).collect();
                union(&all)
            }
            _ => self.placed(part),
        }
    }
}
