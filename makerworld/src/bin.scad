// Stackable parts bin with a vintage auto-shop look. Units: mm.
// Part of Case Studio. MIT licence.
//
// Every bin covers whole 40 mm squares, so any size stacks on any other that
// was made with this file. Nothing needs supports. Print the stacking test
// first: two small bins and a nameplate that prove the gaps suit your printer.

/* [Make] */
// What to make. The mat and feet are for flexible filament (TPU)
Make = "bin and nameplates"; // [bin and nameplates, bin, nameplates, letters only, mat and feet, wall strip, stacking test, preview]

/* [Size] */
// In 40 mm squares, side to side
Squares_wide = 2; // [1:1:6]
// In 40 mm squares, front to back
Squares_deep = 2; // [1:1:6]
Height = 50; // [25:1:150]
Wall = 2; // [1.6:0.1:3]

/* [Style] */
Style = "stamped steel"; // [stamped steel, riveted plate, fuel can, hot rod, service station, plain]
// Only for the plain style
Texture = "honeycomb"; // [none, grooves, honeycomb, diamond, dots, ribs, triangles, basket weave, chevron, tread plate, tire tracks, voronoi, topographic]
Pattern_size = 5; // [3:0.5:14]
// Which tire made the tracks
Tire_tread = "mud terrain"; // [mud terrain, rock crawler, tractor, all terrain, sawtooth, rally]
// Voronoi and topographic: every number gives a different layout
Pattern_seed = 1; // [1:1:99]

/* [Shape] */
Front = "open"; // [open, closed]
Front_height = 22; // [12:1:100]
// A curved front inside, so small parts slide out. Takes the place of the mat
Scoop_front = false;
Scoop_radius = 16; // [5:1:40]
// Holds up narrower bins stacked on a wide one. None leaves it open inside
Dividers = "part way"; // [none, part way, full]

/* [Nameplate] */
// Separate names with commas to get a plate for each
Names = "Washers";
Plate = "slides in"; // [slides in, built in, none]
Plate_design = "match style"; // [match style, data plate, badge, double line, stripes, rivets, plain]
Lettering = "raised"; // [raised, engraved, inlay]
Plate_height = 14; // [8:1:30]
// Shrinks by itself if it is too big
Text_size = 7; // [4:0.5:24]
Font = "Sans Bold"; // [Sans Bold, Sans]

/* [Mat and feet] */
Mat_ribs = true;
Mat_thickness = 1.6; // [1:0.2:4]
// Holes underneath for push-in TPU feet
Feet = true;

/* [Wall mount] */
// The cleat is a slot across the back that hooks on anywhere along the wall strip. Snap the thin fins out of it after printing. Lock a bin in place with a 3 x 6 mm countersunk screw from inside, through a small hole in the back into the strip
Mount = "none"; // [none, french cleat, screw holes]
// Length of the wall strip, in 40 mm squares
Strip_squares = 2; // [1:1:6]
Screw_size = 4.2; // [3:0.1:5]

/* [Fit] */
Stacking_gap = 0.25; // [0.1:0.05:0.5]
Plate_gap = 0.2; // [0.05:0.05:0.5]
Mat_gap = 0.4; // [0.1:0.1:1]

/* [Colors] */
Bin_color = "#6F8A80"; // color
Plate_color = "#EFE4CC"; // color
Letter_color = "#1E2023"; // color
Soft_color = "#2A2C2F"; // color

/* [Hidden] */
$fn = 48;
test = Make == "stacking test";
wide = test ? 1 : Squares_wide;
deep = test ? 1 : Squares_deep;
scoop = Scoop_front && !test;
tex = test ? "none" : Texture;
ps = Pattern_size;
TEX_D = 0.6;

UNIT = 40; GAP = 0.25; BAND = 5; LINE = GAP + BAND / 2; CORNER = 5; FLOOR = 3.6;
LUG = [8, 2.4, 2]; LUG_TOP = 0.6; LUGS = [UNIT / 4, UNIT * 0.75];
FULL = 23.5; FOOT = 12.5; FOOT_HIGH = 1.5; PLATE_IN = 1; PLATE_T = 1.8; LETTER = 0.6;
D = 1.2; ROUND = 7; LOW = 5.5; TOP = 5;
HOOK = 3; BACKING = 1.6; SKIN = 1.6; HOOK_HIGH = 15; CROTCH = HOOK_HIGH - HOOK; PLAY = 0.3; LIFT = 2.5;
STRIP_DOWN = HOOK_HIGH + PLAY + 2.9; LOCK_UP = 6.5; LOCK_IN = UNIT * 0.28; LOCK_R = 1.6; LOCK_HEAD = 3;
e0 = 0.01;

w = wide * UNIT; d = deep * UNIT;
is_open = test || Front == "open";
slides = Plate == "slides in"; built = Plate == "built in"; has_plate = slides || built;
cleat = Mount == "french cleat"; screws = Mount == "screw holes" && is_open && !test; mounted = cleat || screws;
plate_h = test ? min(Plate_height, 14) : Plate_height;
// Heights that cannot work are raised to ones that do.
front_h = max(test ? 20 : Front_height, 4 + (has_plate ? plate_h : 4));
h = max(test ? (cleat ? 40 : 30) : Height, is_open ? front_h + 8 : has_plate ? plate_h + 4 : 8, cleat ? ceil(STRIP_DOWN + LIFT + PLAY + 4) : 0, screws ? front_h + 18 : 0);
if (!test && h > Height) echo(str("Too low for these settings: made ", h, " mm high."));
echo(str("OUTSIDE  ", w - 2 * GAP, " x ", d - 2 * GAP, " x ", h, " mm"));
if (Mount == "screw holes" && !is_open) echo("A screwdriver cannot reach the back of a closed bin, so it has no screw holes.");
locks = cleat && is_open && h > front_h + STRIP_DOWN - LOCK_UP + 5.99;
if (cleat && !locks) echo("A screwdriver cannot reach the back over the front, so there are no holes for lock screws.");

plain = Style == "plain";
rounded = !plain && Style != "riveted plate";
side = Wall + (plain ? 0 : D);
back = max(side, cleat ? BACKING + HOOK + PLAY + SKIN : screws ? BAND : 0);
front_top = is_open ? front_h : h;
full_from = !is_open ? 0 : deep > 1 ? FULL : GAP + BAND;
divided = Dividers != "none" && wide > 1;
rib_from = Dividers == "full" || !is_open || deep <= 1 ? GAP + BAND - e0
    : LUGS[0] + floor((d / 2 - LUGS[0]) / (UNIT / 2)) * UNIT / 2 - LUG[0] / 2 - 1;

function split(s, i = 0, w = "") = i >= len(s) ? (trim(w) == "" ? [] : [trim(w)])
    : s[i] == "," ? concat(trim(w) == "" ? [] : [trim(w)], split(s, i + 1)) : split(s, i + 1, str(w, s[i]));
function part_of(s, a, b, r = "") = a > b ? r : part_of(s, a + 1, b, str(r, s[a]));
function trim(s) = let(k = [for (i = [0 : 1 : len(s) - 1]) if (s[i] != " ") i]) len(k) == 0 ? "" : part_of(s, k[0], k[len(k) - 1]);
all_names = split(Names);
names = len(all_names) == 0 ? [""] : built || test ? [all_names[0]] : all_names;

//@LETTERS@
//@TEXTURES@
// ---------------------------------------------------------------- shapes ---
function octagon(x0, y0, x1, y1, front, bk) = let(a = max(0.3, front), b = max(0.3, bk))
    [[x0 + a, y0], [x1 - a, y0], [x1, y0 + a], [x1, y1 - b], [x1 - b, y1], [x0 + b, y1], [x0, y1 - b], [x0, y0 + a]];
module slab(z, t) translate([0, 0, z]) linear_extrude(t) children();
module box(x0, y0, x1, y1) translate([x0, y0]) square([x1 - x0, y1 - y0]);
module mid(a, b) square([a, b], center = true);
// A profile in (y, z), run along x.
module xprism(x, long) translate([x, 0, 0]) rotate([90, 0, 90]) linear_extrude(long) children();
// A block whose top is `by` smaller all round.
module wedge(long, broad, by, z, t) hull() {
    translate([0, 0, z]) linear_extrude(1e-4) mid(long, broad);
    translate([0, 0, z + t - 1e-4]) linear_extrude(1e-4) mid(long - 2 * by, broad - 2 * by);
}
// A round peg from [height, radius] steps.
module turned(p) rotate_extrude() polygon(concat([[0, p[0][0]]], [for (q = p) [q[1], q[0]]], [[0, p[len(p) - 1][0]]]));
module smooth(r) offset(r = r, $fn = 32) offset(delta = -r) children();
// Takes a shape (across, up) out of a wall to depth t; z is the depth. Only
// where there is also a hole that much higher up, for a 45 degree ceiling, and
// half that leaning too, so that thin lines are not undercut.
module sink(t) intersection() {
    slab(-1, t + 1) children();
    for_lean(1) slab(-1, t + 1) children();
    for_lean(0.5) slab(-1, t + 1) children();
}
module for_lean(by) multmatrix([[1, 0, 0, 0], [0, 1, -by, 0], [0, 0, 1, 0], [0, 0, 0, 1]]) children();
module dome(r, t) rotate_extrude($fn = 24) polygon([[0, -0.3], [r, -0.3], [r, 0], [0.88 * r, 0.45 * t], [0.62 * r, 0.8 * t], [0.3 * r, t], [0, t]]);

module outline(less = 0) if (rounded) translate([ROUND + GAP, ROUND + GAP]) offset(r = ROUND - less, $fn = 64) square([w - 2 * (ROUND + GAP), d - 2 * (ROUND + GAP)]);
    else polygon(octagon(GAP + less, GAP + less, w - GAP - less, d - GAP - less, CORNER - less * 0.586, CORNER - less * 0.586));
module inside(t, less = 0) {
    c = CORNER + (t + less) * sqrt(2); s = t + less; f = BAND + less;
    b = max(t, cleat || screws ? back : 0) + less;
    polygon(octagon(GAP + s, GAP + f, w - GAP - s, d - GAP - b, c - s - f, c - s - b));
}

// -------------------------------------------------------------- stacking ---
module lug() { wedge(LUG[0], LUG[1], LUG_TOP, 0, LUG[2]); wedge(LUG[0], LUG[1], 0, -0.5, 0.52); }
function along(n) = [for (k = [0 : n - 1], l = LUGS) k * UNIT + l];
module lugs() translate([0, 0, h]) {
    for (y = along(deep)) {
        if (y - LUG[0] / 2 >= full_from) for (x = [LINE, w - LINE]) translate([x, y]) rotate(90) lug();
        if (divided && y - LUG[0] / 2 >= max(rib_from, full_from)) for (i = [1 : 1 : wide - 1], o = [-LINE, LINE]) translate([i * UNIT + o, y]) rotate(90) lug();
    }
    for (x = along(wide)) {
        translate([x, d - LINE]) lug();
        // A nameplate slides out through the front's top edge.
        if (!is_open && !slides) translate([x, LINE]) lug();
    }
}
module socket() {
    a = LUG[0] + 2 * Stacking_gap; b = LUG[1] + 2 * Stacking_gap;
    wedge(a, b, LUG_TOP, 0, LUG[2]);
    wedge(a + 0.02, b + 0.02, 0, -1, 1.01);
    wedge(a - 2 * LUG_TOP, b - 2 * LUG_TOP, 0, LUG[2] - e0, 0.3);
}
module sockets() for (i = [0 : wide - 1], j = [0 : deep - 1], l = LUGS, o = [LINE, UNIT - LINE]) {
    translate([i * UNIT + o, j * UNIT + l]) rotate(90) socket();
    translate([i * UNIT + l, j * UNIT + o]) socket();
}

// ------------------------------------------------------------- nameplate ---
design = Plate_design != "match style" ? Plate_design : plain ? "plain" : Style == "service station" || Style == "hot rod" ? "badge" : "data plate";
plate_half = (w - 2 * GAP) / 2 - CORNER - 3.4;
plate_tall = plate_h - (built ? 1.6 : 0.2);
plate_z = front_top - plate_h;
low_plate = plate_h < 12;
two_bars = design == "double line" || design == "stripes";
// Lettering keeps this far, in all, from the plate's [sides, top and bottom]; any one will do.
margins = design == "plain" ? [[3, 2.6]] : design == "badge" ? [[5, 4.4]] : two_bars && low_plate ? [[5, 4.2]]
    : design == "double line" ? [[7.2, 6.8]] : design == "stripes" ? [[3, 6.6]] : [[10, 4.4], [5, 8.6]];
module name_2d(t) if (t != "") {
    k = min(1, max([for (m = margins) min((2 * plate_half - m[0]) / text_wide(t, Text_size), (plate_tall - m[1]) / text_high(t, Text_size))]));
    scale(k) words(t, Text_size);
}
module trim_2d() {
    a = plate_half - 0.6; b = plate_tall / 2 - 0.6;
    module sharp(i) mid(2 * (a - i), 2 * (b - i));
    module scooped(i) difference() { sharp(i); for (p = [-a, a], q = [-b, b]) translate([p, q]) circle(3 + i, $fn = 32); }
    if (design == "badge") difference() { smooth(2.6) sharp(0); smooth(1.9) sharp(0.7); }
    else if (design == "data plate") difference() { scooped(0); scooped(0.7); }
    else if (design == "double line") { difference() { sharp(0); sharp(0.8); } if (!low_plate) difference() { sharp(1.7); sharp(2.2); } }
    else if (design == "stripes") for (k = [-1, 1])
        if (low_plate) translate([0, k * (b - 0.4)]) mid(2 * a, 0.8);
        else { translate([0, k * (b - 0.45)]) mid(2 * a, 0.9); translate([0, k * (b - 1.75)]) mid(2 * a, 0.5); }
}
rivets_at = design != "data plate" && design != "rivets" ? [] : [for (p = [-1, 1], q = [-1, 1]) [p * (plate_half - 1.8), q * (plate_tall / 2 - 1.7)]];
module rivets() for (p = rivets_at) translate(p) dome(1.15, LETTER);
module front_art(t, dots) { name_2d(t); trim_2d(); if (dots) for (p = rivets_at) translate(p) circle(1, $fn = 24); }

// The plate as it prints: on its back, from y = 0 up.
module blank() {
    a = plate_half + PLATE_IN - 0.8 - Plate_gap * sqrt(2); t = plate_h - 0.2; z = plate_h - 4.1;
    difference() {
        translate([0, t, 0]) rotate([90, 0, 0]) linear_extrude(t) polygon([[-a - PLATE_T, 0], [a + PLATE_T, 0], [a, PLATE_T], [-a, PLATE_T]]);
        // A groove that clicks over the ridge in the slot.
        xprism(-a - 5, 2 * a + 10) polygon([[z - 0.75, -0.1], [z + 0.75, -0.1], [z, 0.6]]);
    }
}
// Everything on the plate in the second colour.
module plate_marks(t) translate([0, (plate_h - 0.2) / 2, 0]) {
    slab(PLATE_T, LETTER) { trim_2d(); if (Lettering == "raised") name_2d(t); }
    translate([0, 0, PLATE_T]) intersection() { rivets(); translate([-500, -50, 0]) cube([1000, 100, 5]); }
    if (Lettering == "inlay") slab(PLATE_T - LETTER, LETTER) name_2d(t);
}
module plate_body(t) difference() {
    blank();
    if (Lettering != "raised") translate([0, (plate_h - 0.2) / 2, 0]) slab(PLATE_T - LETTER, 2) name_2d(t);
}
module in_slot() translate([w / 2, GAP + PLATE_IN + PLATE_T, plate_z + 0.1]) rotate([90, 0, 0]) children();
// (across, up, depth) onto the front wall, about the middle of the plate.
module on_front() multmatrix([[1, 0, 0, w / 2], [0, 0, 1, GAP], [0, 1, 0, plate_z + plate_tall / 2], [0, 0, 0, 1]]) children();
module front_prism(z, t) translate([w / 2, GAP, z]) linear_extrude(t) children();
module plate_slot() {
    a = plate_half; b = PLATE_IN + PLATE_T + 0.2; c = a + b - 0.8;
    front_prism(plate_z, plate_h + 5) polygon([[-a, -1], [a, -1], [a, 0.8], [c, b], [-c, b], [-a, 0.8]]);
}
module plate_ridge() difference() {
    z = front_top - 4; y = PLATE_IN + PLATE_T + 0.2; a = plate_half - 0.5;
    translate([0, GAP, 0]) xprism(w / 2 - a, 2 * a) polygon([[y + 0.3, z - 0.7], [y, z - 0.4], [y - 0.4, z], [y, z + 0.4], [y + 0.3, z + 0.7]]);
    front_prism(z - 2, 4) box(-7, 0, 7, 9);
}

// ---------------------------------------------------------------- styles ---
// The top edge of an open bin's side, from the low front to full height, as (y, z).
edge_y0 = deep > 1 ? GAP + BAND + 1.5 : full_from;
edge = let(y0 = edge_y0, y1 = full_from, n = deep > 1 ? 24 : 1, up = h - front_h) [for (i = [0 : n]) let(s = i / n)
    n > 1 && (Style == "stamped steel" || Style == "fuel can") ? [y0 + (y1 - y0) * sin(90 * s), front_h + up * (1 - cos(90 * s))]
    : n > 1 && (Style == "hot rod" || Style == "service station") ? [y0 + (y1 - y0) * s, front_h + up * s * s * (3 - 2 * s)]
    : [y0 + (y1 - y0) * s, front_h + up * s]];
f0 = GAP + ROUND + 0.8;                  // the flat of a wall, between its corners
z0 = LOW; z1 = h - TOP;
module flat_2d(long) box(f0, z0, long - f0, z1);
// What the open front leaves of a side, `margin` in from its edge.
module side_area(margin) if (is_open) intersection() {
    flat_2d(d);
    offset(r = -margin, $fn = 32) polygon(concat([[-50, -50], [d + 50, -50], [d + 50, h + 50], [full_from, h + 50]], [for (i = [len(edge) - 1 : -1 : 0]) edge[i]], [[-50, front_h]]));
}
else flat_2d(d);
module area(is_side) if (is_side) side_area(Style == "riveted plate" ? 2 : 3.2); else flat_2d(w);

module stamped(long, is_side) {
    n = max(1, floor((z1 - z0 - 3) / 7.5)); pitch = (z1 - z0) / n;
    sink(D) difference() {
        smooth(2) area(is_side);
        for (i = [0 : n - 1]) smooth(1.5) intersection() {
            offset(delta = -2.6) smooth(2) area(is_side);
            box(f0, z0 + (i + 0.5) * pitch - 1.7, long - f0, z0 + (i + 0.5) * pitch + 1.7);
        }
    }
}
module bar(a, b, r) hull() { translate(a) circle(r, $fn = 24); translate(b) circle(r, $fn = 24); }
module fuel_can(long, is_side) {
    from = is_side && is_open ? max(full_from, f0) : f0;
    // The side's area can start a little behind the full height.
    n = max(1, round((long - f0 - from) / ((z1 - z0) * 1.5))); step = (long - f0 - from + 3) / n;
    sink(D) for (i = [0 : n - 1]) let(a = from + i * step, l = a + 2, r = a + step - 5) difference() {
        smooth(3) box(a, z0, a + step - 3, z1);
        bar([l, z0 + 2], [r, z1 - 2], 2.1);
        bar([l, z1 - 2], [r, z0 + 2], 2.1);
    }
}
// Riveted plate. The straps' middle line: the wall's area, 3 mm in, as corners.
function strap(long, is_side) =
    let(xl = f0 + 3, xr = long - f0 - 3, zl = z0 + 3, zt = z1 - 3)
    !(is_side && is_open) ? [[xl, zl], [xr, zl], [xr, zt], [xl, zt]] :
    let(m = 5, s = [full_from - edge_y0, h - front_h], u = s / norm(s), n = [u[1], -u[0]],
        // The slope moved m into the wall, and where it meets a level.
        at_z = function(z) let(q = [edge_y0, front_h] + n * m) q[0] + (z - q[1]) * u[0] / u[1],
        zf = front_h - m)
    at_z(zl) <= xl && at_z(zt) <= xl ? [[xl, zl], [xr, zl], [xr, zt], [xl, zt]] :
    zf > zl + 0.5 ? (at_z(zf) > xl ? [[xl, zl], [xr, zl], [xr, zt], [at_z(zt), zt], [at_z(zf), zf], [xl, zf]] : [[xl, zl], [xr, zl], [xr, zt], [at_z(zt), zt]])
    : [[max(xl, at_z(zl)), zl], [xr, zl], [xr, zt], [at_z(zt), zt]];
function spaced(p, all, i = 0, out = []) = i >= len(all) ? out
    : spaced(p, all, i + 1, len([for (q = out) if (norm(q - all[i]) <= 5) 1]) > 0 ? out : concat(out, [all[i]]));
posts = function(long) let(n = max(1, ceil(long / UNIT / 1.5)), step = (long - 2 * f0 - 6) / n) [for (i = [1 : 1 : n - 1]) f0 + 3 + i * step];
module riveted(long, is_side) {
    sink(0.6) area(is_side);
    sink(D) difference() { offset(delta = -6) area(is_side); for (x = posts(long)) box(x - 3, z0, x + 3, z1); }
}
module riveted_heads(long, is_side) {
    l = strap(long, is_side); k = max(1, round((z1 - z0 - 6) / 9));
    at = spaced(0, concat(l, [for (i = [0 : len(l) - 1]) let(a = l[i], b = l[(i + 1) % len(l)], n = max(1, round(norm(b - a) / 9))) for (j = [1 : 1 : n - 1]) a + (b - a) * j / n],
        [for (x = posts(long), j = [1 : 1 : k - 1]) [x, z0 + 3 + (z1 - z0 - 6) * j / k]]));
    for (p = at) translate([p[0], p[1], 0.6]) mirror([0, 0, 1]) dome(1.7, 0.6);
}
// Hot rod: louvres that get taller along the edge.
function gap_to(p, a, b) = let(v = b - a, t = max(0, min(1, (p - a) * v / (v * v)))) norm(p - a - v * t);
function louvre_fits(a, top, is_side) = !(is_side && is_open) ? true :
    let(s = (top - z0 - 1) * 0.22, tl = [a + s, top], bl = [a, z0 + 1], tr = [a + 4.6 + s, top],
        // Not already in the opening, and 3.2 mm clear of its edge.
        up = [for (i = [0 : 1 : len(edge) - 2]) if (edge[i][0] <= tl[0] && tl[0] <= edge[i + 1][0]) edge[i][1] + (edge[i + 1][1] - edge[i][1]) * (tl[0] - edge[i][0]) / max(1e-6, edge[i + 1][0] - edge[i][0])],
        limit = tl[0] < edge_y0 ? front_h : len(up) > 0 ? up[0] : 1e6)
    top < limit && (tl[0] >= edge_y0 || top <= front_h - 3.2) &&
    min([for (i = [0 : len(edge) - 1], j = [0 : 3]) let(q = i < len(edge) - 1 ? edge[i] + (edge[i + 1] - edge[i]) * j / 4 : edge[i] + [0, j * 5]) min(gap_to(q, bl, tl), gap_to(q, tl, tr))]) >= 3.2;
function louvre_top(a, long, is_side, tallest, top) = top <= max(z0 + 8, tallest - 0.1) ? 0
    : a + 4.6 + (top - z0 - 1) * 0.22 <= long - f0 && louvre_fits(a, top, is_side) ? top : louvre_top(a, long, is_side, tallest, top - 0.5);
function louvres(long, is_side, a, tallest = 0) = a + 4.6 >= long - f0 - 1 ? []
    : let(t = louvre_top(a, long, is_side, tallest, z1 - 1)) concat(t > 0 ? [[a, t]] : [], louvres(long, is_side, a + 7, max(tallest, t)));
module hot_rod(long, is_side) for (l = louvres(long, is_side, f0 + 1)) {
    a = l[0]; t = l[1]; s = (t - z0 - 1) * 0.22;
    deep_at = function(z) [a + 4.25 + (z - z0 - 1) * 0.22, z, D];
    hull() polyhedron(concat([for (z = [0, -1], p = [[a, z0 + 1], [a + 4.6, z0 + 1], [a + 4.6 + s, t], [a + s, t]]) [p[0], p[1], z]], [deep_at(z0 + 2.2), deep_at(t - D - 0.6)]),
        [[0, 1, 2, 3], [7, 6, 5, 4], [0, 4, 5, 1], [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0], [0, 8, 9]]);
}
module details(long, is_side) {
    if (Style == "stamped steel") stamped(long, is_side);
    else if (Style == "fuel can") fuel_can(long, is_side);
    else if (Style == "riveted plate") riveted(long, is_side);
    else if (Style == "hot rod") hot_rod(long, is_side);
}
// (across, up, depth) onto the two sides, and onto the back.
module on_sides() { translate([GAP, 0, 0]) rotate([90, 0, 90]) children(); translate([w - GAP, 0, 0]) mirror([1, 0, 0]) rotate([90, 0, 90]) children(); }
module on_back() translate([0, d - GAP, 0]) rotate([90, 0, 0]) children();

module speed_lines() {
    to = mounted ? d - back - 1 : d + 9; zm = (LOW + h - TOP) / 2;
    module ring(z, t, from) difference() {
        slab(z, t) box(-9, from, w + 9, to);
        slab(z - 0.1, t - D + 0.11) outline(D);
        hull() { slab(z + t - D, e0) outline(D); slab(z + t, e0) outline(0); }
    }
    for (i = [0 : 2]) ring(zm + (1 - i) * 5.2 - 1.5, 3, GAP + ROUND + 2 + i * 5);
    if (!has_plate || plate_z >= LOW + 2.2) ring(LOW - 0.4, 2.2, -9);
}
module patterns() {
    y0 = max(full_from, CORNER + 1) + 2; y1 = d - CORNER - 2; tall = h - 8; zc = (5 + h - 3) / 2;
    module cutter(id, long) if (tex == "grooves") {
        n = max(1, floor(tall / ps));
        for (k = [0 : n - 1]) translate([0, (k - (n - 1) / 2) * ps, 0]) xprism(-long / 2, long) polygon([[-0.62, 0.02], [0.62, 0.02], [0, -0.6]]);
    }
    else tex_panel(long, tall, id);
    if (y1 - y0 > 8) {
        translate([w - GAP, (y0 + y1) / 2, zc]) rotate([90, 0, 90]) cutter(1, y1 - y0);
        translate([GAP, (y0 + y1) / 2, zc]) mirror([1, 0, 0]) rotate([90, 0, 90]) cutter(2, y1 - y0);
    }
    if (!mounted) translate([w / 2, d - GAP, zc]) rotate([90, 0, 180]) cutter(3, w - 2 * CORNER - 4);
}

// ------------------------------------------------------------ wall mount ---
module screw_hole(t) { r = Screw_size / 2; k = Screw_size + 0.3; turned([[-t - 1, r], [r - k - 0.3, r], [-0.3, k], [1, k]]); }
module mount_cuts() {
    if (screws) for (x = wide == 1 ? [UNIT * 0.28, UNIT * 0.72] : [for (i = [0 : wide - 1]) (i + 0.5) * UNIT])
        translate([x, d - GAP - BAND, h - 12]) rotate([90, 0, 0]) screw_hole(BAND);
    // In (depth from the wall, height above the strip's foot).
    // Small screws from inside into the strip, to lock the bin where it hangs.
    if (locks) for (x = [LOCK_IN, w - LOCK_IN]) translate([x, d - GAP - back, h - STRIP_DOWN + LOCK_UP]) rotate([90, 0, 0])
        turned([[-SKIN - 1, LOCK_R], [LOCK_R - LOCK_HEAD, LOCK_R], [0, LOCK_HEAD], [1, LOCK_HEAD]]);
    if (cleat) translate([0, d - GAP, h - STRIP_DOWN]) mirror([0, 1, 0]) {
        p = BACKING + PLAY; foot = -LIFT - PLAY; tip = p + 0.8; end = BACKING + HOOK + PLAY;
        xprism(-1, w + 2) polygon([[-1, foot], [p, foot], [p, CROTCH + 1 + PLAY], [0, CROTCH + 1 + PLAY + p], [-1, CROTCH + 1 + PLAY + p]]);
        // The roof that hangs on the hook: a short flat to start the bridge, then 45 degrees.
        xprism(-1, w + 2)
            polygon([[0, foot], [end, foot], [end, CROTCH + end - BACKING], [tip, CROTCH + tip - BACKING], [0, CROTCH + tip - BACKING]]);
    }
}
// Thin fins hold up the lip of the slot while the bin prints, and snap out.
module fins() if (cleat) intersection() {
    slab(0, h) outline();
    translate([0, d - GAP, h - STRIP_DOWN]) mirror([0, 1, 0]) {
        p = BACKING + PLAY; foot = -LIFT - PLAY; tip = p + 0.8; top = CROTCH + PLAY + 0.8;
        from = GAP + 3.4; long = w - 2 * from; n = ceil(long / 13);
        for (i = [0 : n]) xprism(from + long * i / n - 0.4, 0.8) polygon([[1.8, foot - e0], [2.8, foot - e0], [2.8, foot + 0.2], [3.8, foot + 1.2],
            [3.8, top - 4 + tip], [tip, top - 0.2], [tip, top + e0], [p, top + e0], [p, top - 0.2], [0.4, top + 0.2 - p], [0.4, foot + 1.6], [1.8, foot + 0.2]]);
    }
}
// The strip for the wall as it prints, on its back.
module strip(n) difference() {
    t = BACKING + HOOK;
    union() {
        linear_extrude(BACKING) offset(r = 1, $fn = 32) box(GAP + 1, 1, n * UNIT - GAP - 1, CROTCH);
        xprism(GAP, n * UNIT - 2 * GAP)
            polygon([[CROTCH - e0, BACKING - e0], [HOOK_HIGH - 0.6, t - 0.6], [HOOK_HIGH, t], [0, t], [0, BACKING - e0]]);
    }
    for (i = [0 : n - 1]) translate([(i + 0.5) * UNIT, 6.5, t]) screw_hole(t);
    // The tip of a lock screw drops into this, wherever the bin is.
    xprism(-1, n * UNIT + 2) polygon([[LOCK_UP + 0.7, t + 0.1], [LOCK_UP, t - 0.6], [LOCK_UP - 0.7, t + 0.1]]);
}

// ------------------------------------------------------------------- bin ---
module rib(x) {
    t = Wall / 2; b = GAP + BAND;
    polygon([[x - t, FLOOR - 1], [x + t, FLOOR - 1], [x + t, h - 1.2 - b + t], [x + b, h - 1.2], [x + b, h], [x - b, h], [x - b, h - 1.2], [x - t, h - 1.2 - b + t]]);
}
module shell() difference() {
    union() {
        difference() {
            slab(0, h) outline();
            z = h - 1.2 - (BAND - side);
            slab(FLOOR, z - FLOOR) inside(side);
            hull() { slab(z - e0, e0) inside(side); slab(h - 1.2, e0) inside(BAND); }
            slab(h - 1.2, 9) inside(BAND);
        }
        if (divided) intersection() {
            slab(0, h) outline();
            for (i = [1 : wide - 1]) translate([0, d - 1, 0]) rotate([90, 0, 0]) linear_extrude(d - 1 - rib_from) rib(i * UNIT);
        }
        if (scoop) intersection() {
            r = min(Scoop_radius, front_top - (is_open ? 0.5 : 7) - FLOOR, d - 2 * GAP - BAND - back - 3); y = GAP + BAND;
            slab(0, h) outline(0.5);
            xprism(GAP + 1, w - 2 * GAP - 2) polygon(concat([[y - 1, FLOOR + r], [y - 1, FLOOR - 1], [y + r, FLOOR - 1]],
                [for (a = [0 : 90 / 32 : 90]) [y + r - r * sin(a), FLOOR + r - r * cos(a)]]));
        }
    }
    if (is_open) xprism(-5, w + 10) polygon(concat([[-5, front_h]], edge, [[full_from, h + 9], [-5, h + 9]]));
}
feet_at = [for (x = [FOOT, w - FOOT], y = [FOOT, d - FOOT]) [x, y]];
module bin() {
    difference() {
        union() { shell(); lugs(); }
        sockets();
        if (Feet) for (p = feet_at) translate(p) turned([[-1, 4], [0.6, 4], [1.2, 4.6], [2.6, 4.6]]);
        if (plain) { if (tex != "none") patterns(); }
        else if (Style == "service station") speed_lines();
        else { on_sides() details(d, true); if (!mounted) on_back() details(w, false); }
        mount_cuts();
        if (slides) {
            plate_slot();
            // Room for a fingertip behind the plate's top edge.
            intersection() {
                translate([w / 2, GAP + 1.5, front_top + 1.5]) rotate([-90, 0, 0]) cylinder(r = 6, h = BAND);
                slab(0, front_top + 9) box(0, 0, w, GAP + BAND);
            }
        }
        if (built) on_front()
            if (Lettering == "raised") sink(LETTER) difference() { mid(2 * plate_half, plate_tall); front_art(names[0], false); }
            else if (Lettering == "engraved") sink(LETTER) front_art(names[0], true);
            else slab(-1, 1 + LETTER) front_art(names[0], true);
    }
    if (Style == "riveted plate") { on_sides() riveted_heads(d, true); if (!mounted) on_back() riveted_heads(w, false); }
    if (built && Lettering == "raised") translate([w / 2, GAP + LETTER, plate_z + plate_tall / 2]) rotate([90, 0, 0]) rivets();
    if (slides) plate_ridge();
    fins();
}
// The second colour of a name that is built in.
module built_letters() if (built && Lettering == "inlay") on_front() slab(0, LETTER) front_art(names[0], true);

module foot() difference() {
    z = FOOT_HIGH;
    union() { turned([[0, 5], [0.5, 5.5], [z, 5.5]]); turned([[z - e0, 3.8], [z + 0.6, 3.8], [z + 1.2, 4.35], [z + 1.8, 4.35], [z + 2.4, 3.7]]); }
    // Split, so that it gives as it goes in.
    translate([0, 0, z + 2.6]) cube([1.4, 12, 4], center = true);
}
module mat_2d() difference() {
    inside(side, Mat_gap);
    if (divided) for (i = [1 : wide - 1]) let(t = Wall / 2 + Mat_gap)
        box(i * UNIT - t, Dividers == "full" || deep <= 1 || !is_open ? 0 : rib_from - Mat_gap, i * UNIT + t, d + 9);
}
module mat() {
    base = Mat_ribs ? max(0.6, Mat_thickness - 0.6) : Mat_thickness;
    linear_extrude(base) mat_2d();
    if (Mat_ribs) slab(base - e0, Mat_thickness - base + e0) {
        difference() { mat_2d(); offset(delta = -1.2) mat_2d(); }
        intersection() { mat_2d(); translate([w, 0]) rotate(45) for (k = [0 : ceil((w + d) / 3)]) translate([-w - d, k * 3]) square([2 * (w + d), 1.4]); }
    }
}

// ---------------------------------------------------------------- output ---
module plates() for (i = [0 : len(names) - 1]) translate([w / 2, -i * (plate_h + 4), 0]) {
    color(Plate_color) plate_body(names[i]);
    color(Letter_color) plate_marks(names[i]);
}
module whole_bin() { color(Bin_color) bin(); color(Letter_color) built_letters(); }

if (Make == "bin and nameplates") { whole_bin(); if (slides) translate([0, -plate_h - 6, 0]) plates(); }
else if (Make == "bin") whole_bin();
else if (Make == "nameplates") { if (slides) plates(); else whole_bin(); }
else if (Make == "letters only") color(Letter_color) {
    if (built) built_letters(); else for (i = [0 : len(names) - 1]) translate([w / 2, -i * (plate_h + 4), 0]) plate_marks(names[i]); }
else if (Make == "mat and feet") color(Soft_color) {
    if (!scoop) mat();
    if (Feet || scoop) for (i = [0 : 3]) translate([10 + i * 14, -10, 0]) foot();
}
else if (Make == "wall strip") color(Bin_color) strip(Strip_squares);
else if (test) {
    for (i = [0, 1]) translate([i * (w + 8), 0, 0]) whole_bin();
    if (slides) translate([0, -plate_h - 6, 0]) plates();
    if (cleat) translate([w + 8, -HOOK_HIGH - 6, 0]) color(Bin_color) strip(1);
}
else {
    whole_bin();
    if (slides) in_slot() { color(Plate_color) plate_body(names[0]); color(Letter_color) plate_marks(names[0]); }
    if (!scoop) color(Soft_color) translate([0, 0, FLOOR]) mat();
}
