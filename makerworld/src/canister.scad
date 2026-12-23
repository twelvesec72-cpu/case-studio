// Screw-top canister, in six vintage styles. Units: mm.
// Part of Case Studio. MIT licence.
//
// Both parts print without supports: the body upright, the lid on its top.
// Any lid fits any body made with the same inside width, wall and thread.
// Print the thread test first: two short rings with your exact thread.

/* [Make] */
// What to make. The preview is only for looking at
Make = "body and lid"; // [body and lid, body, lid, letters only, thread test, preview]

/* [Style] */
Body_style = "oil drum"; // [oil drum, grease tin, fuel cap, piston, art deco, plain]
Lid_style = "match"; // [match, oil drum, grease tin, fuel cap, piston, art deco, plain]

/* [Size] */
// Across the opening
Inside_width = 50; // [25:1:150]
// From the floor to the rim
Inside_depth = 45; // [15:1:200]
// At the thinnest, under the texture
Wall = 2; // [1.6:0.1:4]
// Off: wider below the neck, which holds more
Straight_inside = false;

/* [Texture] */
Texture = "tread plate"; // [none, grooves, honeycomb, diamond, dots, ribs, triangles, basket weave, chevron, tread plate, tire tracks, voronoi, topographic]
Pattern_size = 5; // [3:0.5:14]
// Which tire made the tracks
Tire_tread = "mud terrain"; // [mud terrain, rock crawler, tractor, all terrain, sawtooth, rally]
// Voronoi and topographic: every number gives a different layout
Pattern_seed = 1; // [1:1:99]
// Texture on top of the lid too
Texture_lid = false;

/* [Lid text] */
Text = "Screws";
// Second line, along the bottom. Only with text round the edge
Text_bottom = "";
Text_place = "center"; // [center, round the edge]
// Shrinks by itself if it is too big
Text_size = 10; // [4:0.5:40]
Font = "Sans Bold"; // [Sans Bold, Sans]
// Raised: level with the lid, in a sunk outline. Inlay: flush, in a second colour
Finish = "raised"; // [raised, engraved, inlay]

/* [Lid logo] */
// Switch on, then upload an SVG in place of default.svg
Use_logo = false;
Logo_file = "default.svg";
Logo_width = 26; // [8:1:150]
// The artwork's height divided by its width
Logo_shape = 1; // [0.1:0.05:5]

/* [Thread] */
// Raise it if the lid is stiff, lower it if it is sloppy
Thread_gap = 0.35; // [0.15:0.05:0.8]
// From one ridge to the next
Thread_size = 4; // [3:0.5:6]
Thread_turns = 2; // [1.5:0.5:4]

/* [Colors] */
Body_color = "#2C4A63"; // color
Lid_color = "#EFE4CC"; // color
// Leave it the same as the lid to print in one colour
Letter_color = "#EFE4CC"; // color

/* [Hidden] */
FLOOR = 2.4; TOP = 2.8; HEAD = 0.4; E = 1.2; PAD = 1.2;
TEX_D = 0.8;                            // textures, grooves and lettering
ps = Pattern_size;
lid_style = Lid_style == "match" ? Body_style : Lid_style;
function proud(s) = s == "piston" || s == "plain" ? 0 : E;

tooth = 0.3 * Thread_size;
bore = Inside_width / 2;
root = bore + Wall;
crest = root + tooth;
hollow = crest + Thread_gap;
R = hollow + Wall + TEX_D;              // plain outside of body and lid
neck = Thread_turns * Thread_size + 1.5;
depth = max(Inside_depth, neck + 9);    // room for the thread
H = FLOOR + depth - neck;               // the shoulder, where the lid lands
lid_h = neck + HEAD + TOP;
RL = R + proud(lid_style);              // the lid's outside
far = RL + (lid_style == "fuel cap" ? 2.6 : 0);
corner = lid_style == "fuel cap" ? norm([far, 5.5]) : far;   // the lugs' corners reach past their middles
$fn = R < 45 ? 160 : 240;

if (depth > Inside_depth) echo(str("Too shallow for this thread: made ", depth, " mm deep."));
echo(str("OUTSIDE  ", round(20 * max(far, R + proud(Body_style))) / 10, " mm across, ", round(10 * (H + lid_h)) / 10, " mm high with the lid on"));

//@LETTERS@
//@TEXTURES@
// ---------------------------------------------------------------- thread ---
// A right-handed screw from z to z + h, 45 degrees on both sides of the tooth.
// Four lines wind round with it: the edges of the crest and of the root.
module screw(r0, r1, z, h) {
    n = $fn; p = Thread_size; rows = 4 * (ceil(h / p) + 1);
    up = [0, 0.2, 0.5, 0.7];
    pt = function(k, i) let(r = k % 4 < 2 ? r1 : r0, a = 360 * i / n) [r * cos(a), r * sin(a), z + p * (floor(k / 4) - 1 + up[k % 4] + i / n)];
    pts = concat([for (k = [0 : rows + 4]) pt(k, 0)], [for (i = [1 : n - 1], k = [0 : rows]) pt(k, i)],
                 [[0, 0, z - p], [0, 0, z + p * rows / 4]]);
    id = function(k, i) i == 0 ? k : i == n ? k + 4 : rows + 5 + (i - 1) * (rows + 1) + k;
    low = len(pts) - 2; top = len(pts) - 1;
    intersection() {
        polyhedron(pts, concat(
            [for (i = [0 : n - 1], k = [0 : rows - 1]) each [[id(k, i), id(k + 1, i + 1), id(k, i + 1)], [id(k, i), id(k + 1, i), id(k + 1, i + 1)]]],
            [for (i = [0 : n - 1]) each [[low, id(0, i), id(0, i + 1)], [top, id(rows, i + 1), id(rows, i)]]],
            [for (k = [0 : 3]) each [[low, id(k + 1, 0), id(k, 0)], [top, id(rows - 4 + k, n), id(rows - 3 + k, n)]]]), convexity = 10);
        translate([0, 0, z]) cylinder(r = r1 + 5, h = h);
    }
}
module neck_thread() intersection() {
    screw(root, crest, H - 0.5, neck + 0.5);
    // Fades out at the top, to start easily.
    rotate_extrude() polygon([[0, H - 0.5], [crest + 1, H - 0.5], [crest + 1, H + neck - tooth - 1], [root, H + neck], [0, H + neck]]);
}
// Inside a lid whose rim is at z = 0, `deep` up from it.
module lid_thread(deep) {
    c = crest + Thread_gap;
    screw(root + Thread_gap, c, -0.5, deep + 0.5);
    rotate_extrude() polygon([[0, -1], [c + 1.6, -1], [c - tooth, tooth + 0.6], [0, tooth + 0.6]]);
}

// ------------------------------------------------------------------ body ---
module hoop(z0, z1, e, below, above) polygon([[R - 1, z0], [R, z0], [R + e, z0 + (below ? e : 0)], [R + e, z1 - (above ? e : 0)], [R, z1], [R - 1, z1]]);
module foot(high, e) hoop(0, high, e, false, true);
module rim(high, e) hoop(H - high, H, e, true, false);
module roll(zc, e) {
    a = e / (1 - cos(45));
    polygon(concat([[R - 1, zc - a * sin(45)]], [for (t = [-45 : 7.5 : 45]) [R + a * (cos(t) - cos(45)), zc + a * sin(t)]], [[R - 1, zc + a * sin(45)]]));
}
// Hoops on the oil drum: at the thirds, or by the rims of a short one.
drum_at = H > 72 ? [H / 3, H * 2 / 3] : H > 24 ? [6.7, H - 6.7] : [];
drum_e = H > 72 ? E : 0.9;
drum_half = drum_e * sin(45) / (1 - cos(45));
cap_foot = min(12, H * 0.3);
rings_n = H > 30 ? 3 : 1;
// Where on the outside a texture can go.
free = Body_style == "oil drum" ? (len(drum_at) == 0 ? [[4, H - 4]]
        : H > 72 ? [[4, drum_at[0] - drum_half], [drum_at[0] + drum_half, drum_at[1] - drum_half], [drum_at[1] + drum_half, H - 4]]
        : [[drum_at[0] + drum_half, drum_at[1] - drum_half]])
    : Body_style == "grease tin" || Body_style == "art deco" ? [[6, H - 6]]
    : Body_style == "fuel cap" ? [[cap_foot, H - 4]]
    : Body_style == "piston" ? [[2, H - 6 - 4.4 * (rings_n - 1)]] : [[1.5, H - 1.5]];

module skin() intersection() {
    difference() {
        union() {
            square([R, H]);
            if (Body_style == "oil drum") { foot(4, E); rim(4, E); for (z = drum_at) roll(z, drum_e); }
            if (Body_style == "grease tin") { foot(6, E); rim(6, E); }
            if (Body_style == "fuel cap") { foot(cap_foot, E); rim(4, E); }
            if (Body_style == "art deco") { foot(3.5, E); foot(6, E / 2); rim(3.5, E); rim(6, E / 2); }
        }
        if (Body_style == "piston") for (i = [0 : rings_n - 1]) let(z = H - 4 - 4.4 * i)
            polygon([[R - TEX_D, z - 2], [R + 1, z - 2], [R + 1, z + TEX_D + 1], [R, z + TEX_D], [R - TEX_D, z]]);
    }
    // Edges broken: the foot for the bed, and a fine line where the lid meets.
    let(r = R + proud(Body_style), f = R + E + 1)
        polygon([[0, 0], [r - 0.6, 0], [r, 0.6], [f, 0.6], [f, H - 0.4], [r, H - 0.4], [r - 0.4, H], [0, H]]);
}
module cavity() {
    top = H + neck;
    end = H - Wall;
    r = Straight_inside ? bore : min(hollow, bore + max(0, end - FLOOR - 2));
    rotate_extrude() {
        difference() {
            union() {
                translate([0, FLOOR]) square([bore, top + 1 - FLOOR]);
                // Wider below the neck, closing in at 45 degrees under it.
                if (r > bore + 0.1) polygon([[0, FLOOR], [r, FLOOR], [r, end - (r - bore)], [bore, end], [0, end]]);
            }
            polygon([[r - 2, FLOOR - 0.01], [r + 1, FLOOR - 0.01], [r + 1, FLOOR + 3]]);
        }
        polygon([[0, top - 0.6], [bore, top - 0.6], [bore + 1.6, top + 1], [0, top + 1]]);
    }
}
module body() difference() {
    union() { rotate_extrude() skin(); neck_thread(); }
    cavity();
    for (i = [0 : len(free) - 1]) let(a = free[i][0] + 1.2, b = free[i][1] - 1.2)
        if (Texture == "grooves") {
            s = max(2.4, ps); n = floor((b - a) / s);
            if (n > 0) rotate_extrude() for (k = [0 : n - 1]) let(z = (a + b) / 2 + (k - (n - 1) / 2) * s)
                polygon([[R - TEX_D, z], [R + 0.2, z - TEX_D - 0.2], [R + 0.2, z + TEX_D + 0.2]]);
        }
        else if (Texture != "none" && b - a > ps) tex_wrap(R, a, b, i + 1);
}

// ------------------------------------------------------------------- lid ---
module scallops(at, deep, q) difference() {
    circle(RL);
    for (a = at) rotate(a) translate([RL - deep + q, 0]) circle(q, $fn = 48);
}
function around(pitch) = round(2 * PI * RL / pitch);
function even(k) = [for (i = [0 : k - 1]) 360 * i / k];
module lid_outline() {
    if (lid_style == "oil drum") scallops(even(around(4.2)), 0.9, 1.7);
    else if (lid_style == "grease tin") scallops(even(around(12)), 1.5, 6.5);
    else if (lid_style == "piston") scallops(even(around(2.8)), 0.7, 0.9);
    else if (lid_style == "art deco") scallops([for (a = even(around(19)), i = [-1 : 1]) a + i * 3.1 / RL * 180 / PI], 1.1, 1.3);
    else if (lid_style == "fuel cap")
        offset(r = -2, $fn = 32) offset(delta = 2) offset(r = 1.4, $fn = 32) offset(delta = -1.4) {
            circle(RL, $fn = R < 45 ? 160 : 240);
            for (a = even(max(5, around(34)))) rotate(a) translate([0, -5.5]) square([RL + 2.6, 11]);
        }
    else scallops(even(around(9)), 0.7, 5);
}
// The flat top inside the grip, the lines round it, and what is left inside those.
flat = RL - (lid_style == "oil drum" ? 0.9 : lid_style == "grease tin" ? 1.5 : lid_style == "art deco" ? 2.6 : lid_style == "fuel cap" ? 0 : 0.7) - 1;
lines = lid_style == "plain" ? [] : lid_style == "piston" || lid_style == "art deco" ? [flat - 1.8, flat - 4] : [flat - 1.8];
field = len(lines) == 0 ? flat - 1.5 : lines[len(lines) - 1] - 2.2;

pad = Finish == "raised" ? PAD : 0;
reach = field - pad;
edge = Text_place == "round the edge" && (Text != "" || Text_bottom != "");
// Text round the edge: as big as asked, unless it runs too far round.
function sweep(t, s, low) = text_wide(t, s) / (low ? reach - 0.25 * s : reach - s) * 180 / PI;
function edge_size(s) = s < 2 || max(sweep(Text, s, false), sweep(Text_bottom, s, true)) <= (Text_bottom == "" ? 300 : 160) ? s : edge_size(s * 0.97);
es = edge ? edge_size(min(Text_size, reach * 0.45)) : 0;
inner = edge ? field - 1.3 * es - pad - 1 : field;
// In the centre: the logo over the text, the pair scaled to fit the circle.
tw = edge ? 0 : text_wide(Text, Text_size);
th = edge ? 0 : text_high(Text, Text_size);
lw = Use_logo ? Logo_width : 0;
lh = lw * Logo_shape;
between = lw > 0 && tw > 0 ? 0.35 * Text_size + 1 : 0;
high = lh + between + th;
fit = high == 0 ? 1 : min(1, (edge ? inner - 0.5 : reach) / max(norm([lw, high]) / 2, norm([tw, high]) / 2));
ty = (-high / 2 + th / 2) * fit;
ly = (high / 2 - lh / 2) * fit;
marked = edge || high > 0;

module arc(t, s, low) {
    base = low ? reach - 0.25 * s : reach - s;
    x = steps(t, s);
    for (i = [0 : 1 : len(t) - 1]) {
        a = ((x[i] + x[i + 1]) / 2 - x[len(t)] / 2) / base * 180 / PI;
        rotate(low ? a : -a) translate([0, low ? -base : base]) text(t[i], size = s, font = text_font, halign = "center", $fn = 24);
    }
}
module art() {
    if (edge) { arc(Text, es, false); arc(Text_bottom, es, true); }
    else if (Text != "") translate([0, ty]) scale(fit) words(Text, Text_size);
    if (Use_logo) translate([0, ly]) resize([lw * fit, lh * fit]) import(Logo_file, center = true);
}
// What a texture on the lid keeps clear of.
module keep_out() offset(delta = pad + 1) {
    if (!edge && Text != "") translate([0, ty]) square([tw * fit, th * fit], center = true);
    if (Use_logo) translate([0, ly]) square([lw * fit, lh * fit], center = true);
}
module lid_texture() if (inner > 5 && Texture != "none") translate([0, 0, lid_h])
    if (Texture == "grooves") difference() {
        s = max(2.4, ps);
        rotate_extrude() for (q = [inner - s / 2 : -s : 1.5]) polygon([[q, -TEX_D], [q + TEX_D + 0.2, 0.2], [max(0, q - TEX_D - 0.2), 0.2]]);
        translate([0, 0, -2]) linear_extrude(4) keep_out();
    }
    else tex_cut(texture(2 * inner, 2 * inner, false, 9), 2 * inner) difference() { circle(inner); keep_out(); }

// Rim at z = 0, top up.
module lid() difference() {
    step = lid_style == "art deco" ? 1.5 : 0;
    intersection() {
        linear_extrude(lid_h) lid_outline();
        rotate_extrude() polygon([[0, 0], [corner - 0.4, 0], [corner, 0.4], [corner, lid_h - 1 - step], [far - step, lid_h - 1], [far - step - 1, lid_h], [0, lid_h]]);
    }
    lid_thread(neck + HEAD);
    if (len(lines) > 0) rotate_extrude() for (r = lines) polygon([[r - 0.8, lid_h + 0.1], [r - 0.1, lid_h - 0.6], [r + 0.1, lid_h - 0.6], [r + 0.8, lid_h + 0.1]]);
    if (Texture_lid) lid_texture();
    if (marked) translate([0, 0, lid_h - TEX_D]) linear_extrude(TEX_D + 0.5) if (Finish == "raised") offset(r = PAD, $fn = 32) art(); else art();
}
module letters() if (marked && Finish != "engraved") translate([0, 0, lid_h - TEX_D]) linear_extrude(TEX_D) art();

// ---------------------------------------------------------------- output ---
letter_color = Finish == "inlay" && Letter_color == Lid_color ? "#1E2023" : Letter_color;
module whole_lid() { color(Lid_color) lid(); color(letter_color) letters(); }
module top_down() translate([0, 0, lid_h]) rotate([180, 0, 0]) children();
out = max(far, R + proud(Body_style)) + 3;

if (Make == "body and lid") { translate([-out, 0, 0]) color(Body_color) body(); translate([out, 0, 0]) top_down() whole_lid(); }
else if (Make == "body") color(Body_color) body();
else if (Make == "lid") top_down() whole_lid();
else if (Make == "letters only") top_down() color(letter_color) letters();
else if (Make == "thread test") {
    translate([-out, 0, 2 - H]) color(Body_color) difference() {
        union() { translate([0, 0, H - 2]) cylinder(r = R, h = 2); neck_thread(); }
        translate([0, 0, H - 4]) cylinder(r = bore, h = neck + 9);
    }
    translate([out, 0, 0]) color(Lid_color) difference() { linear_extrude(neck) lid_outline(); lid_thread(neck + 1); }
}
else { color(Body_color) body(); translate([0, 0, H + 12]) whole_lid(); }
