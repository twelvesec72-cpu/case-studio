// Hinged storage case with a snap latch, or a press-fit lid. Units: mm.
// Part of Case Studio. MIT licence.
//
// Sizes are INSIDE dimensions: what has to fit. Nothing needs supports.
// The hinge and latch turn on M3 socket head screws with hex nuts, or on
// printed pins; press-fit needs neither.

/* [Make] */
// What to make. The assembly is only for looking at
Part = "case"; // [case:Case with lid and latch, base:Base, lid:Lid, latch:Latch, insert:Insert, tray:Tray, pins:Printed pins, text:Lid inlay only, assembly:Assembly preview]

/* [Size] */
// Presets set the inner size and override the three values below.
Preset = 0; // [0:Custom, 1:Small 80x55x40, 2:Medium 120x80x50, 3:Large 170x110x60, 4:XL 220x160x80]
// Usable width inside, along the hinge
Inner_width = 120; // [30:1:300]
// Usable depth inside, front to back
Inner_depth = 80; // [30:1:300]
// Usable height inside, floor to lid ceiling
Inner_height = 50; // [20:1:250]

/* [Shell] */
// Outer height of the lid. The base takes the rest.
Lid_height = 20; // [14:0.5:80]
Wall = 2.4; // [1.6:0.1:5]
Floor_thickness = 2.0; // [1.2:0.1:5]
Lid_top_thickness = 2.0; // [1.2:0.1:5]
// Vertical corner radius (outside)
Corner_radius = 6; // [1:0.5:25]
// Chamfer on the base's bottom edge and the lid's top edge
Edge_chamfer = 0.8; // [0:0.1:3]
// Locating lip under the lid that drops inside the base
Lip_height = 3; // [2:0.5:8]
Lip_thickness = 1.6; // [1.2:0.1:3]
// Clearance between the lip and the base's inner wall
Rim_gap = 0.3; // [0.1:0.05:0.8]

/* [Lid style] */
// Hinged (pin hinge and latch) or press-fit (separate lid that clicks shut over a bead round its lip)
Lid_style = "hinged"; // [hinged, press-fit]
// Press-fit only: how far the lip's bead overlaps the base wall. More = firmer.
Snap_bead = 0.3; // [0.1:0.05:0.6]

/* [Hinge] */
// 0 = automatic: two on wide cases, one otherwise
Hinge_count = 0; // [0:Auto, 1:One, 2:Two, 3:Three]
// Screw length under the head. Sets the length of each hinge.
Hinge_screw_length = 30; // [16, 20, 25, 30, 35, 40]
// Rounds off the hinge knuckles and the lid's latch prongs. 0 = sharp.
Knuckle_rounding = 1; // [0:0.1:1.5]

// Print the pins instead of buying M3 screws and nuts: one for every hinge and latch, cut to length
Printed_pins = false;
// How loose a printed pin is in its hole (on diameter). Raise it if pins are tight.
Pin_clearance = 0.3; // [0.1:0.05:0.6]

/* [Latch] */
// Off = no latch, bar or prongs; the hinged lid then rests shut on its lip
Include_latch = true;
// 0 = automatic: two on cases 170 mm or wider outside, one otherwise
Latch_count = 0; // [0:Auto, 1:One, 2:Two]
Latch_screw_length = 25; // [16, 20, 25, 30]
// How far below the lid line the bar sits (sets the latch length)
Latch_drop = 10; // [9.5:0.5:25]
// How hard the shut latch pulls the lid down. 0 = no pull, just a catch.
Latch_preload = 0.3; // [0:0.05:0.6]
// How far each jaw overlaps the bar as it snaps on. Raise it for a firmer click.
Latch_snap = 0.2; // [0.1:0.05:0.4]
// Rounds off the latch: its outline corners and the edges of its faces. 0 = sharp.
Latch_rounding = 1; // [0:0.1:1.2]

/* [Dividers] */
// Walls running front to back, evenly spaced across the width
Dividers_x = 0; // [0:1:12]
// Walls running side to side, evenly spaced across the depth
Dividers_y = 0; // [0:1:12]
Divider_thickness = 1.6; // [0.8:0.1:4]
// 0 = as tall as the lid lip allows
Divider_height = 0; // [0:0.5:200]

/* [Insert] */
// A removable block that sits in the base, with pockets cut to your items
Include_insert = false;
// 0 = as tall as the lid lip allows
Insert_height = 0; // [0:0.5:200]
// Gap to the base wall on each side. Raise it if the part is tight.
Insert_clearance = 0.4; // [0.2:0.05:1]
// Two finger notches at the ends so the insert can be lifted out
Insert_finger_notches = true;
// Pockets: ["rect", x, y, width, depth, cut_depth, corner_r] or
//          ["circle", x, y, diameter, 0, cut_depth, 0]
// x, y measured from the centre of the case. Edit as text.
Pockets = [["rect", -25, 0, 50, 50, 15, 3], ["circle", 32, 0, 30, 0, 10, 0]];

/* [Tray] */
// One lift-out tray that fills the base, with thin divider walls. It takes the place of the built-in dividers and the insert.
Include_tray = false;
// Pockets across the width, before any are joined
Tray_columns = 4; // [1:1:10]
// Pockets across the depth, before any are joined
Tray_rows = 3; // [1:1:10]
// Joined pockets: [column, row, columns wide, rows deep]. Counted from 0 at
// the front left. Add four more numbers for each extra block of an L, T or other
// shape: [0,0,1,3, 1,0,2,1] is an L. Anything past the grid is trimmed. Edit as text.
Tray_merges = [[0, 0, 1, 3]];
// Thickness of the tray's walls
Tray_wall = 1.2; // [0.8:0.1:3]
// Thickness of the tray's floor
Tray_floor = 1; // [0.6:0.2:3]

/* [Texture] */
// Surface pattern on the outside of the case
Texture = "honeycomb"; // [none, grooves, honeycomb, diamond, dots, ribs, triangles, basket weave, chevron, tread plate, tire tracks, voronoi, topographic]
// Which tire made the tracks (Texture = tire tracks)
Tire_tread = "mud terrain"; // [mud terrain, rock crawler, tractor, all terrain, sawtooth, rally]
// Pattern on the two end faces
Texture_ends = true;
// Pattern on the front, leaving a plain band round each latch
Texture_front = true;
// Pattern on the back. Auto: on for a press-fit case, off round a hinge
Texture_back = "auto"; // [auto, on, off]
// Pattern on top of the lid
Texture_lid_top = true;
// Plain border kept round every patterned panel
Texture_margin = 3; // [1.5:0.5:12]
// Honeycomb: across flats. Diamond: corner to corner. Dots, ribs: width. Others: overall scale
Pattern_size = 6; // [3:0.5:16]
// Solid land left between neighbouring cells
Pattern_gap = 1.2; // [0.6:0.1:4]
// How deep the pattern is cut
Pattern_depth = 0.8; // [0.3:0.1:1.5]
// Slope the cut walls at 45 deg so they print on every face
Pattern_bevel = true;
// Voronoi and topographic: every number gives a different layout
Pattern_seed = 1; // [1:1:99]
// Grooves (Texture = grooves) run across the two end faces only
Groove_pitch = 3; // [2:0.25:8]
Groove_depth = 0.6; // [0.3:0.05:1.2]

/* [Lid text] */
// Text on top of the lid. Leave empty for none.
Lid_text = "";
// Which face the text goes on. The sides are the base's walls, centred.
Text_face = "lid top"; // [lid top, front, back, left end, right end]
// Where the text sits on the lid top, as seen from the front
Text_position = "center"; // [center, front left, front right, back left, back right]
// Embossed: raised letters in a shallow recess (the lid still prints top-down). Engraved: cut in. Inlay: cut in and filled by a separate Text part, for multi-colour printing
Text_style = "embossed"; // [embossed, engraved, inlay]
// Letter height, roughly (capitals). Shrunk automatically if it will not fit.
Text_size = 10; // [4:0.5:40]
// Turn the text on its face, anticlockwise as you look at it
Text_rotation = 0; // [-180:5:180]
Text_font = "Sans Bold"; // [Sans Bold, Sans]
// How deep the letters go. For inlay use a multiple of your layer height.
Text_depth = 0.6; // [0.2:0.1:2]
// Gap from the edge of the lid top to the text, for the corner positions
Text_margin = 6; // [2:0.5:30]

/* [Lid logo] */
// Switch on, then upload an SVG in place of default.svg
Use_logo = false;
Logo_file = "default.svg";
// The artwork's height divided by its width
Logo_aspect = 1; // [0.05:0.01:20]
Logo_position = "center"; // [center, front left, front right, back left, back right]
// Embossed: raised in a shallow recess. Engraved: cut in. Inlay: cut in and filled by the separate inlay part, for multi-colour printing
Logo_style = "embossed"; // [embossed, engraved, inlay]
// Width of the logo on the lid. Shrunk automatically if it will not fit.
Logo_width = 30; // [5:1:200]
// Turn the logo on the lid, anticlockwise as you look at it
Logo_rotation = 0; // [-180:5:180]
// How deep the logo goes. For inlay use a multiple of your layer height.
Logo_depth = 0.6; // [0.2:0.1:2]
// Gap from the edge of the lid top to the logo, for the corner positions
Logo_margin = 6; // [2:0.5:30]

/* [Colors] */
Base_color = "#3B3F44"; // color
Lid_color = "#5F7F5A"; // color
Latch_color = "#C9A227"; // color
Inside_color = "#D08A3C"; // color
Inlay_color = "#ECE6D6"; // color

/* [Hardware] */
// Bore for the M3 pin (clearance)
Pivot_bore = 3.3; // [3.0:0.05:3.8]
Head_bore = 6.2; // [5.6:0.1:7]
Head_depth = 3.2; // [2.5:0.1:4]
// Nut trap across flats (M3 nut is 5.5)
Nut_flats = 5.8; // [5.5:0.05:6.4]
Nut_depth = 2.6; // [2:0.1:4]
Knuckle_radius = 4.5; // [4:0.25:7]
// Axial gap between knuckles
Joint_gap = 0.4; // [0.2:0.05:1]
// Radial clearance a knuckle swings past
Swing_gap = 0.5; // [0.3:0.05:1.2]


/* [Preview] */
// Lid angle in the assembly preview only
Open_angle = 0; // [0:1:180]
// Latch angle in the assembly preview only
Latch_angle = 0; // [0:1:60]
Resolution = 48; // [24:8:128]
/* [Hidden] */
$fn = Resolution;
eps = 0.01;
// With Part = assembly, draw only one component in its assembled position
// (all, base, lid, latch, insert or tray). Used by case_studio.html.
Show = "all";

PRESETS = [[0, 0, 0], [80, 55, 40], [120, 80, 50], [170, 110, 60], [220, 160, 80]];
Wi = Preset > 0 ? PRESETS[Preset][0] : Inner_width;
Di = Preset > 0 ? PRESETS[Preset][1] : Inner_depth;
Hi = Preset > 0 ? PRESETS[Preset][2] : Inner_height;

Wo = Wi + 2 * Wall;
Do = Di + 2 * Wall;
Hb = Floor_thickness + Hi - (Lid_height - Lid_top_thickness);  // parting line
Ht = Hb + Lid_height;
R = Corner_radius;

kr = Knuckle_radius;
// How far a knuckle's web reaches along the wall so its free side slopes at
// 45 deg and prints without support.
web = kr * sqrt(2) + kr + Swing_gap;

// Rear hinge: axis on the parting line, just behind the back wall.
yh = Do / 2 + kr + Swing_gap;
Gh = Hinge_screw_length + Head_depth;   // shank ends flush with the nut face
kh = (Gh - 2 * Joint_gap) / 3;          // base | lid | base, equal thirds

// Front latch: axis on the parting line, just in front of the front wall.
yl = -(Do / 2 + kr + Swing_gap);
Gl = Latch_screw_length + Head_depth;
k_prong = 6;
kl = Gl - 2 * k_prong - 2 * Joint_gap;  // latch knuckle width

y_front = -Do / 2;
arm_t = 2.5;
tab_h = 5;
tab_flare = 2;
arm_in = yl - kr + arm_t;                // latch arm inner face

// The latch snaps onto a solid bar that is part of the base. The bar sits
// straight below the pivot, so pulling on the lid pulls along the latch and
// cannot swing it open; only spreading the jaw past the bar can.
z_bar = Hb - Latch_drop;
bar_r = 2.2;
bar_flat = 1.9;                          // underside is flat here, to bridge
prong_r = 3.5;                           // bar end supports
webp = prong_r * sqrt(2) + kr + Swing_gap;
jaw_in = bar_r + 0.1;
jaw_t = 1.5;
jaw_out = jaw_in + jaw_t;
z_ring = z_bar + Latch_preload;          // jaw centre before it is pulled down
z_latch_bot = z_ring - jaw_out - tab_h;

flat_back = Wo - 2 * R;
press = Lid_style == "press-fit";
nh = press ? 0 : Hinge_count > 0 ? Hinge_count : (flat_back >= 2 * Gh + 40 ? 2 : 1);
hinge_span = flat_back - Gh - 8;
hinge_x = nh == 0 ? [] : nh == 1 ? [0] : [for (i = [0 : nh - 1]) -hinge_span / 2 + i * hinge_span / (nh - 1)];

nl = press || !Include_latch ? 0 : Latch_count > 0 ? Latch_count : (Wo >= 170 ? 2 : 1);
latch_x = nl == 0 ? [] : nl == 1 ? [0] : [-Wo / 4, Wo / 4];

lip_room = Hb - Floor_thickness - Lip_height - 0.5;  // tallest thing under the lip

// Lift-out tray: a grid of equal cells, some joined into bigger pockets. Each
// pocket is a list of blocks, [column, row, columns wide, rows deep].
use_insert = Include_insert && !Include_tray;
use_dividers = Dividers_x + Dividers_y > 0 && !Include_tray;
tray_w = Wi - 2 * Insert_clearance;
tray_d = Di - 2 * Insert_clearance;
cell_w = (tray_w - (Tray_columns + 1) * Tray_wall) / Tray_columns;
cell_d = (tray_d - (Tray_rows + 1) * Tray_wall) / Tray_rows;
tray_joined = [for (m = Tray_merges)
    let (blocks = [for (k = [0 : 4 : len(m) - 1]) if (m[k] < Tray_columns && m[k + 1] < Tray_rows)
        [m[k], m[k + 1], min(m[k + 2], Tray_columns - m[k]), min(m[k + 3], Tray_rows - m[k + 1])]])
    if (len(blocks) > 0) blocks];
function in_pocket(p, c, r) = len([for (m = p)
    if (c >= m[0] && c < m[0] + m[2] && r >= m[1] && r < m[1] + m[3]) 1]) > 0;
function in_joined(c, r) = len([for (p = tray_joined) if (in_pocket(p, c, r)) 1]) > 0;
tray_pockets = concat(tray_joined, [for (c = [0 : Tray_columns - 1], r = [0 : Tray_rows - 1])
    if (!in_joined(c, r)) [[c, r, 1, 1]]]);

// Press-fit snap: a 45 deg bead round the outside of the lid's lip, and a
// matching V groove in the base's inner wall at the same height when shut.
// The bead stands Rim_gap + Snap_bead off the lip, so it overlaps the wall by
// Snap_bead while it is pushed past; seated, it sits in the groove with
// snap_clear to spare, so a closed lid is held but not under load.
snap_clear = 0.15;
snap_z = Hb - Lip_height / 2;
bead_h = Rim_gap + Snap_bead;
groove_d = Snap_bead + snap_clear;

// Lid text. Its box is worked out from the letters' widths, so the text can be
// centred on its spot and the lid-top pattern kept clear of it.
has_text = Lid_text != "";
KEYS = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~¡¢£¤¥¦§¨©ª«¬®¯°±²³´µ¶·¸¹º»¼½¾¿ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖ×ØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõö÷øùúûüýþÿ";
BOLD = [[278,0,0],[333,0,688],[474,438,688],[556,0,681],[556,-74,742],[889,-8,696],[722,-10,692],[238,438,688],[333,-208,725],[333,-208,725],[389,316,688],[584,79,586],[278,-155,149],[333,200,319],[278,0,149],[278,-20,725],[556,-10,698],[556,0,688],[556,0,698],[556,-11,698],[556,0,688],[556,-10,688],[556,-10,698],[556,0,688],[556,-10,698],[556,-10,698],[333,0,505],[333,-155,505],[584,61,600],[584,142,520],[584,61,600],[611,0,698],[975,-158,710],[722,0,688],[722,0,688],[722,-10,698],[722,0,688],[667,0,688],[611,0,688],[778,-10,698],[722,0,688],[278,0,688],[556,-10,688],[722,0,688],[611,0,688],[833,0,688],[722,0,688],[778,-10,698],[667,0,688],[778,-197,698],[722,0,688],[667,-10,698],[611,0,688],[722,-10,688],[667,0,688],[944,0,688],[667,0,688],[667,0,688],[611,0,688],[333,-208,725],[278,-20,725],[333,-208,725],[584,251,688],[556,-122,-84],[333,578,733],[556,-10,538],[611,-10,725],[556,-10,538],[611,-10,725],[556,-10,538],[333,0,725],[611,-212,539],[611,0,725],[278,0,725],[278,-208,725],[556,0,725],[278,0,725],[889,0,539],[611,0,539],[611,-10,538],[611,-208,540],[611,-208,539],[389,0,539],[556,-10,539],[333,-9,652],[611,-10,528],[556,0,528],[778,0,528],[556,0,528],[556,-208,528],[500,0,528],[389,-208,725],[280,-222,725],[389,-208,725],[584,252,410],[333,-160,528],[556,-15,688],[556,0,698],[556,83,584],[556,0,688],[280,-222,710],[556,-112,697],[333,585,692],[737,-8,698],[370,354,693],[556,69,459],[584,69,387],[737,-8,698],[552,709,755],[400,388,696],[549,0,620],[333,339,696],[333,334,696],[333,578,733],[576,-208,528],[556,-129,688],[333,259,408],[333,-208,0],[333,339,690],[365,354,693],[556,69,459],[834,0,690],[834,0,690],[834,0,696],[611,-170,528],[722,0,886],[722,0,886],[722,0,896],[722,0,890],[722,0,854],[722,0,882],[1000,0,688],[722,-208,698],[667,0,886],[667,0,886],[667,0,896],[667,0,854],[278,0,886],[278,0,886],[278,0,896],[278,0,854],[722,0,688],[722,0,890],[778,-10,886],[778,-10,886],[778,-10,896],[778,-10,890],[778,-10,854],[584,82,583],[778,-36,719],[722,-10,886],[722,-10,886],[722,-10,896],[722,-10,854],[667,0,886],[667,0,688],[611,-10,725],[556,-10,733],[556,-10,733],[556,-10,747],[556,-10,721],[556,-10,692],[556,-10,823],[889,-10,538],[556,-208,538],[556,-10,733],[556,-10,733],[556,-10,747],[556,-10,692],[278,0,733],[278,0,733],[278,0,747],[278,0,692],[611,-9,734],[611,0,721],[611,-10,733],[611,-10,733],[611,-10,747],[611,-10,721],[611,-10,692],[549,83,583],[611,-27,553],[611,-10,733],[611,-10,733],[611,-10,747],[611,-10,692],[556,-208,733],[611,-208,725],[556,-208,692]];
REGULAR = [[278,0,0],[278,0,688],[355,472,688],[556,0,684],[556,-69,740],[889,-6,694],[667,-10,692],[191,472,688],[333,-207,725],[333,-207,725],[389,337,688],[584,88,577],[278,-128,107],[333,227,305],[278,0,107],[278,-10,725],[556,-10,698],[556,0,688],[556,0,698],[556,-10,698],[556,0,688],[556,-10,688],[556,-10,698],[556,0,688],[556,-10,698],[556,-10,698],[278,0,528],[278,-128,528],[584,75,583],[584,168,490],[584,75,583],[556,0,698],[1015,-138,725],[667,0,688],[667,0,688],[722,-10,698],[722,0,688],[667,0,688],[611,0,688],[778,-10,698],[722,0,688],[278,0,688],[500,-10,688],[667,0,688],[556,0,688],[833,0,688],[722,0,688],[778,-10,698],[667,0,688],[778,-189,698],[722,0,688],[667,-10,698],[611,0,688],[722,-10,688],[667,0,688],[944,0,688],[667,0,688],[667,0,688],[611,0,688],[278,-208,725],[278,-10,725],[278,-208,725],[469,329,688],[556,-199,-135],[333,586,736],[556,-10,538],[556,-10,725],[500,-10,538],[556,-10,725],[556,-10,538],[278,0,724],[556,-208,537],[556,0,725],[222,0,725],[222,-208,725],[500,0,725],[222,0,725],[833,0,538],[556,0,538],[556,-10,538],[556,-208,538],[556,-208,538],[333,0,538],[500,-10,537],[278,-8,646],[556,-10,528],[500,0,528],[722,0,528],[500,0,528],[500,-208,528],[500,0,528],[334,-208,725],[260,-212,725],[334,-208,725],[584,270,394],[333,-160,528],[556,-15,688],[556,0,698],[556,110,556],[556,0,688],[260,-212,725],[556,-84,725],[333,595,685],[737,-8,698],[370,318,699],[556,69,459],[584,88,368],[737,-8,698],[552,709,755],[400,420,698],[549,0,595],[333,275,694],[333,269,694],[333,586,736],[576,-208,528],[537,-129,688],[333,218,325],[333,-212,0],[333,275,688],[365,318,699],[556,69,459],[834,0,688],[834,0,688],[834,0,694],[611,-170,528],[667,0,867],[667,0,867],[667,0,874],[667,0,878],[667,0,837],[667,0,873],[1000,0,688],[722,-212,698],[667,0,867],[667,0,867],[667,0,874],[667,0,837],[278,0,867],[278,0,867],[278,0,874],[278,0,837],[722,0,688],[722,0,878],[778,-10,867],[778,-10,867],[778,-10,874],[778,-10,878],[778,-10,837],[584,110,556],[778,-26,716],[722,-10,867],[722,-10,867],[722,-10,874],[722,-10,837],[667,0,867],[667,0,688],[611,-10,725],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,717],[556,-10,685],[556,-10,806],[889,-10,538],[500,-212,538],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,685],[278,0,736],[278,0,736],[278,0,728],[278,0,685],[556,-10,739],[556,0,717],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,717],[556,-10,685],[549,109,557],[611,-19,545],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,685],[500,-208,736],[556,-208,725],[500,-208,685]];
text_font = Text_font == "Sans" ? "Liberation Sans" : "Liberation Sans:style=Bold";
function glyph(c) = let(i = search(c, KEYS)) len(i) > 0 ? (Text_font == "Sans" ? REGULAR : BOLD)[i[0]] : [700, 0, 730];
function sum(v, i = 0) = i >= len(v) ? 0 : v[i] + sum(v, i + 1);
// Left edge of every letter, and of the end, for text of size s.
function steps(t, s) = let(k = s / 720, w = [for (c = t) glyph(c)[0] * k]) [for (i = 0, x = 0; i <= len(t); x = x + (i < len(t) ? w[i] : 0), i = i + 1) x];
function text_wide(t, s) = len(t) == 0 ? 0 : steps(t, s)[len(t)];
function text_low(t, s) = len(t) == 0 ? 0 : min([for (c = t) glyph(c)[1]]) * s / 720;
function text_high(t, s) = len(t) == 0 ? 0 : max([for (c = t) glyph(c)[2]]) * s / 720 - text_low(t, s);
text_w0 = text_wide(Lid_text, Text_size);      // unrotated, at Text_size
text_h0 = text_high(Lid_text, Text_size);
text_pad = Text_style == "embossed" ? 1.5 : 0;   // recess round raised letters
top_w = Wo - 2 * Edge_chamfer;                 // flat top of the lid
top_d = Do - 2 * Edge_chamfer;
text_top = has_text && Text_face == "lid top";
text_side = has_text && !text_top;
side_inlay = text_side && Text_style == "inlay";
inlay = text_top && Text_style == "inlay";   // lid-top lettering inlay
// Side text: centred on the flat of a base wall, between the bottom chamfer
// and whatever is above it - the snap groove, the latch arm hanging over the
// front, or the hinge knuckles' webs on the back.
side_flat = Text_face == "left end" || Text_face == "right end" ? Do - 2 * R : Wo - 2 * R;
side_z0 = Edge_chamfer + 2;
side_z1 = min(press ? snap_z - groove_d - 1 : Hb - 2,
              Text_face == "front" && nl > 0 ? min(z_latch_bot, z_bar - webp) - 1.5 : Hb,
              Text_face == "back" && nh > 0 ? Hb - web - 1.5 : Hb);
side_zc = (side_z0 + side_z1) / 2;

// Width and height of a w x h box turned by a degrees.
function rot_w(w, h, a) = abs(w * cos(a)) + abs(h * sin(a));
function rot_h(w, h, a) = abs(w * sin(a)) + abs(h * cos(a));
// Scale (at most 1) that fits a turned w x h box, plus pad all round, in aw x ah.
function fit_k(w, h, a, pad, aw, ah) =
    (w <= 0 || h <= 0) ? 1 :
    max(0, min(1, (aw - 2 * pad) / rot_w(w, h, a), (ah - 2 * pad) / rot_h(w, h, a)));

// Text that is too big for its face is scaled down to the largest that fits.
text_room = text_top ? [top_w - 2 * Text_margin, top_d - 2 * Text_margin]
                     : [side_flat - 4, side_z1 - side_z0];
text_k = has_text ? fit_k(text_w0, text_h0, Text_rotation, text_pad, text_room[0], text_room[1]) : 1;
text_w = rot_w(text_w0 * text_k, text_h0 * text_k, Text_rotation);   // as placed
text_h = rot_h(text_w0 * text_k, text_h0 * text_k, Text_rotation);
text_sx = Text_position == "front left" || Text_position == "back left" ? -1
        : Text_position == "center" ? 0 : 1;
text_sy = Text_position == "front left" || Text_position == "front right" ? -1
        : Text_position == "center" ? 0 : 1;
text_cx = text_sx * (top_w / 2 - Text_margin - text_pad - text_w / 2);
text_cy = text_sy * (top_d / 2 - Text_margin - text_pad - text_h / 2);

// Patterns: each panel is the flat part of a face less Texture_margin all
// round. Only whole cells are placed, so no slivers at the panel edges.
honeycomb = Texture == "honeycomb";
patterned = Texture != "none" && Texture != "grooves";
bevelled = Pattern_bevel && (honeycomb || Texture == "diamond");
back_on = Texture_back == "on" || (Texture_back == "auto" && nh == 0);
tm = Texture_margin;
ps = Pattern_size;
pd = Pattern_depth;
hex_r = ps / sqrt(3);                // circumradius of a flat-top cell
hex_pitch = ps + Pattern_gap;        // centre to centre, across a flat
dia_a = ps / 2;                      // diamond: centre to corner
dia_q = dia_a + Pattern_gap / sqrt(2);  // diamond lattice step (u and v)
// dots and ribs are cut by a ball / rounded bar whose cap is ps wide, pd deep
cap_r = ((ps / 2) * (ps / 2) + pd * pd) / (2 * pd);
rib_pitch = ps + Pattern_gap;
pg = Pattern_gap;
// Bevel inset for the patterns below: 45 deg, or steeper where a cut is so
// narrow that 45 deg slopes would meet before reaching full depth.
function bev(room) = Pattern_bevel ? max(0, min(pd, room)) : 0;
// Triangles: three-sided pyramids sunk into the face, on a triangular grid.
tri_s = 1.5 * ps + sqrt(3) * pg;     // grid triangle's side
tri_h = tri_s * sqrt(3) / 2;
tri_r = 2 * (tri_h / 3 - pg / 2);    // sunk triangle: centre to corner
// Basket weave: square blocks of three bars, alternating direction.
bar_w = ps / 2;
bar_b = 3 * (bar_w + pg);            // block side
bar_l = bar_b - pg;
// Chevron: zigzag grooves at 45 deg.
chev_w = 0.45 * ps;                  // groove width, square to its run
chev_u = 1.25 * ps;                  // half a zigzag, along and up
// Tread plate: raised lozenges at +-45 deg, the ground between them cut away.
tread_a = 0.55 * ps;                 // centre to tip
tread_w = 0.42 * ps;
tread_b = bev(pd);
tread_e = (tread_a + 0.5) / sqrt(2) + tread_b + 0.6;   // half the space one takes up
// Lattice step: each tip points at the side of a neighbour turned 90 deg, with
// Pattern_gap of clear ground between their feet.
tread_p = (tread_a + 0.5 + tread_w / 2 + 2 * tread_b + pg) / sqrt(2);
// Voronoi: seed points on a hex grid, each shifted at random.
vor_p = 1.6 * ps;
// Topographic: engraved contour lines of a random smooth landscape.
topo_w = 0.3 + 0.16 * ps;            // line width
topo_step = 1.7 * (topo_w + pg);     // typical distance between lines
// z range on the base walls (kept below the snap groove on a press-fit case)
base_band = [Edge_chamfer + tm, press ? min(Hb - tm, snap_z - groove_d - 1) : Hb - tm];
lid_band = [Hb + tm, Ht - Edge_chamfer - tm];   // z range on the lid walls
end_w = Do - 2 * R - 2 * tm;
side_w = Wo - 2 * R - 2 * tm;
latch_keepout = [for (x = latch_x) [x - Gl / 2 - tm, x + Gl / 2 + tm]];
hinge_keepout = [for (x = hinge_x) [x - Gh / 2 - tm, x + Gh / 2 + tm]];

base_h = base_band[1] - base_band[0];
lid_h = lid_band[1] - lid_band[0];
// Lid logo, sized by width; its height comes from the artwork's aspect.
has_logo = Use_logo;
logo_inlay = has_logo && Logo_style == "inlay";
logo_pad = Logo_style == "embossed" ? 1.5 : 0;
logo_w0 = has_logo ? Logo_width : 0;           // unrotated, as asked for
logo_h0 = has_logo ? Logo_width * Logo_aspect : 0;
logo_k = has_logo ? fit_k(logo_w0, logo_h0, Logo_rotation, logo_pad,
                          top_w - 2 * Logo_margin, top_d - 2 * Logo_margin) : 1;
logo_w = rot_w(logo_w0 * logo_k, logo_h0 * logo_k, Logo_rotation);   // as placed
logo_h = rot_h(logo_w0 * logo_k, logo_h0 * logo_k, Logo_rotation);
logo_sx = Logo_position == "front left" || Logo_position == "back left" ? -1
        : Logo_position == "center" ? 0 : 1;
logo_sy = Logo_position == "front left" || Logo_position == "front right" ? -1
        : Logo_position == "center" ? 0 : 1;
logo_cx = logo_sx * (top_w / 2 - Logo_margin - logo_pad - logo_w / 2);
logo_cy = logo_sy * (top_d / 2 - Logo_margin - logo_pad - logo_h / 2);
any_inlay = inlay || logo_inlay;     // parts that ride on the lid

// One patterned panel: [w, h, corner radius, keep-out boxes, id, height of its
// centre on the case, on?, cells]. A box is [centre u, centre v, half w, half h].
function panel(on, id, w, h, rr, zc, boxes) =
    let(fits = Texture == "tire tracks" ? min(w, h) > 9 : w > ps && h > ps,   // tracks shrink to fit
        use = on && patterned && fits)
    [w, h, rr, boxes, id, zc, use, use ? pattern_cells(w, h, rr, boxes, id) : []];
function bands(k) = [for (b = k) [(b[0] + b[1]) / 2, 0, (b[1] - b[0]) / 2, 1000]];
// Text and logos keep 2 mm of plain surface round them (and their recess).
function mark_box(on, cx, cy, w, h, pad) = on ? [[cx, cy, w / 2 + pad + 2, h / 2 + pad + 2]] : [];
base_zc = (base_band[0] + base_band[1]) / 2;
lid_zc = (lid_band[0] + lid_band[1]) / 2;
function side_box(face) =
    mark_box(text_side && Text_face == face, 0, side_zc - base_zc, text_w, text_h, text_pad);

pan_right_base = panel(Texture_ends, 1, end_w, base_h, 0, base_zc, side_box("right end"));
pan_left_base = panel(Texture_ends, 1, end_w, base_h, 0, base_zc, side_box("left end"));
pan_ends_lid = panel(Texture_ends, 1, end_w, lid_h, 0, lid_zc, []);
pan_front_base = panel(Texture_front, 2, side_w, base_h, 0, base_zc, concat(bands(latch_keepout), side_box("front")));
pan_front_lid = panel(Texture_front, 2, side_w, lid_h, 0, lid_zc, bands(latch_keepout));
pan_back_base = panel(back_on, 3, side_w, base_h, 0, base_zc, concat(bands(hinge_keepout), side_box("back")));
pan_back_lid = panel(back_on, 3, side_w, lid_h, 0, lid_zc, bands(hinge_keepout));
pan_top = panel(Texture_lid_top, 4, Wo - 2 * (Edge_chamfer + tm), Do - 2 * (Edge_chamfer + tm),
                max(0, R - Edge_chamfer - tm), 0,
                concat(mark_box(text_top, text_cx, text_cy, text_w, text_h, text_pad),
                       mark_box(has_logo, logo_cx, logo_cy, logo_w, logo_h, logo_pad)));

// Is (x, y) inside a w x h rectangle, centred on the origin, corner radius rr?
function in_panel(x, y, w, h, rr) =
    let(ax = abs(x), ay = abs(y), cx = w / 2 - rr, cy = h / 2 - rr)
    ax <= w / 2 && ay <= h / 2 &&
    (ax <= cx || ay <= cy || norm([ax - cx, ay - cy]) <= rr);

// How far a cell reaches from its centre along u and v.
function reach(c) =
    Texture == "honeycomb" ? [hex_r, hex_r] :
    Texture == "diamond" ? [dia_a, dia_a] :
    Texture == "ribs" ? [ps / 2, c[2] / 2 + ps / 2] :
    Texture == "triangles" ? [tri_r, tri_r] :
    Texture == "basket weave" ? (c[2] ? [bar_l / 2, bar_w / 2] : [bar_w / 2, bar_l / 2]) :
    Texture == "tread plate" ? [tread_e, tread_e] :
    [ps / 2, ps / 2];

// Every whole cell that fits a w x h panel and stays out of the boxes.
// Chevron, tire tracks and topographic have no cells: they are cut across the panel.
function pattern_cells(w, h, rr, boxes, id) =
    Texture == "chevron" || Texture == "topographic" || Texture == "tire tracks" ? [] :
    Texture == "voronoi" ? voronoi_cells(w, h, rr, boxes, id) :
    let(all = Texture == "diamond" ? diamond_cells(w, h, rr) :
              Texture == "ribs" ? rib_cells(w, h, rr) :
              Texture == "triangles" ? triangle_cells(w, h, rr) :
              Texture == "basket weave" ? basket_cells(w, h, rr) :
              Texture == "tread plate" ? tread_cells(w, h, rr) :
              hex_cells(w, h, rr))     // honeycomb, and dots on the same grid
    [for (c = all) let(r = reach(c))
        if (len([for (b = boxes)
                if (abs(c[0] - b[0]) < b[2] + r[0] && abs(c[1] - b[1]) < b[3] + r[1]) 1]) == 0) c];

// A cell sits on the panel centre and the columns alternate half a pitch, so
// the pattern is symmetric both ways.
function hex_cells(w, h, rr) =
    let(dx = hex_pitch * sqrt(3) / 2,
        ni = ceil(w / (2 * dx)) + 1,
        nj = ceil(h / (2 * hex_pitch)) + 1)
    [for (i = [-ni : ni], j = [-nj : nj])
        let(u = i * dx, v = j * hex_pitch + (abs(i) % 2) * hex_pitch / 2)
        if (min([for (k = [0 : 5])
                    in_panel(u + hex_r * cos(60 * k), v + hex_r * sin(60 * k), w, h, rr) ? 1 : 0]) == 1)
            [u, v]];

// Diamonds on a square lattice turned 45 deg: centres where i + j is even,
// so every diamond is surrounded by four others across a Pattern_gap land.
function diamond_cells(w, h, rr) =
    let(ni = ceil(w / (2 * dia_q)) + 1, nj = ceil(h / (2 * dia_q)) + 1)
    [for (i = [-ni : ni], j = [-nj : nj])
        if ((i + j) % 2 == 0)
        let(u = i * dia_q, v = j * dia_q)
        if (in_panel(u + dia_a, v, w, h, rr) && in_panel(u - dia_a, v, w, h, rr)
            && in_panel(u, v + dia_a, w, h, rr) && in_panel(u, v - dia_a, w, h, rr))
            [u, v]];

// Ribs: flutes running up the panel, [u, 0, length between end centres].
// On a panel with rounded corners each flute is shortened to stay inside.
function rib_cells(w, h, rr) =
    let(n = floor((w - ps) / (2 * rib_pitch)))
    h < 2 * ps ? [] :
    [for (i = [-n : n])
        let(u = i * rib_pitch,
            k = abs(u) + ps / 2 - (w / 2 - rr),
            ext = k <= 0 ? h / 2 : h / 2 - rr + sqrt(max(0, rr * rr - k * k)),
            len = 2 * ext - ps)
        if (len > 0)
            [u, 0, len]];

// Grid positions centred on the panel: on a cell when an odd number fits,
// on the line between two when an even number does.
function centred(size, pitch) =
    let(n = max(1, floor(size / pitch)), m = ceil(size / pitch) + 2, odd = n % 2)
    [for (i = [-m : m]) (i + (odd == 1 ? 0 : 0.5)) * pitch];

// Triangles: [u, v, +1 pointing up / -1 down].
function triangle_cells(w, h, rr) =
    let(rows = centred(h + pg, tri_h), n = ceil(w / tri_s) + 1)
    [for (j = [0 : len(rows) - 1], i = [-n : n])
        let(up = abs(i + j) % 2 == 0 ? 1 : -1,
            u = i * tri_s / 2,
            v = rows[j] - up * tri_h / 6)
        if (min([for (k = [0 : 2]) in_panel(u + tri_r * cos(120 * k + 90), v + up * tri_r * sin(120 * k + 90),
                                            w, h, rr) ? 1 : 0]) == 1)
            [u, v, up]];

// Basket weave: one entry per bar, [u, v, lies along u?].
function basket_cells(w, h, rr) =
    let(us = centred(w + pg, bar_b), vs = centred(h + pg, bar_b))
    [for (i = [0 : len(us) - 1], j = [0 : len(vs) - 1], k = [-1 : 1])
        let(flat = (i + j) % 2 == 0,
            u = us[i] + (flat ? 0 : k * (bar_w + pg)),
            v = vs[j] + (flat ? k * (bar_w + pg) : 0),
            a = (flat ? bar_l : bar_w) / 2, b = (flat ? bar_w : bar_l) / 2)
        if (in_panel(abs(u) + a, abs(v) + b, w, h, rr))
            [u, v, flat]];

// Tread plate: the raised lozenges, [u, v, +1 leaning right / -1 left].
function tread_cells(w, h, rr) =
    let(us = centred(w - 2 * tread_e + tread_p, tread_p), vs = centred(h - 2 * tread_e + tread_p, tread_p))
    [for (i = [0 : len(us) - 1], j = [0 : len(vs) - 1])
        if ((i + j) % 2 == 0 && in_panel(abs(us[i]) + tread_e, abs(vs[j]) + tread_e, w, h, rr))
            [us[i], vs[j], i % 2 == 0 ? 1 : -1]];

// The part of convex polygon P where n * p <= d.
function clip(P, n, d) = len(P) < 3 ? [] :
    [for (i = [0 : len(P) - 1])
        let(a = P[i], b = P[(i + 1) % len(P)], da = n * a - d, db = n * b - d)
        each concat(da <= 0 ? [a] : [],
                    (da < 0 && db > 0) || (da > 0 && db < 0) ? [a + (b - a) * da / (da - db)] : [])];
function clip_all(P, planes, i = 0) =
    i == len(planes) || len(P) < 3 ? P : clip_all(clip(P, planes[i][0], planes[i][1]), planes, i + 1);
// Drops corners closer than 0.2 mm to the one before: too small to print, and
// near-coincident points can break the mesh once an STL rounds them.
function tidy(P) = [for (i = [0 : len(P) - 1])
    if (norm(P[i] - P[(i + len(P) - 1) % len(P)]) > 0.2) P[i]];

// Voronoi: [centre u, centre v, corners about the centre, centre to nearest
// edge]. Each cell is what is left of the panel after cutting halfway to its
// neighbours, less half the gap; it is also cut back from any keep-out box.
function voronoi_cells(w, h, rr, boxes, id) =
    let(ni = ceil(w / vor_p / 2) + 2, dv = vor_p * sqrt(3) / 2, nj = ceil(h / dv / 2) + 2,
        nu = 2 * ni + 1, nv = 2 * nj + 1,
        rnd = rands(-0.36, 0.36, 2 * nu * nv, Pattern_seed * 101 + id * 7 + round(h)),
        pts = [for (j = [0 : nv - 1]) [for (i = [0 : nu - 1])
            [(i - ni + (j % 2) / 2 + rnd[2 * (j * nu + i)]) * vor_p,
             (j - nj) * dv + rnd[2 * (j * nu + i) + 1] * vor_p]]],
        edge = [for (a = rr > 0 ? [0 : 15 : 345] : [0 : 90 : 270])
            [[cos(a), sin(a)], (w / 2 - rr) * abs(cos(a)) + (h / 2 - rr) * abs(sin(a)) + rr]])
    [for (j = [2 : nv - 3], i = [1 : nu - 2])
        let(p = pts[j][i],
            near = [for (dj = [-2 : 2], di = [-2 : 2])
                if ((di != 0 || dj != 0) && i + di >= 0 && i + di < nu)
                    let(q = pts[j + dj][i + di], n = (q - p) / norm(q - p))
                    [n, n * (p + q) / 2 - pg / 2]],
            // from each box, keep the side the seed point is furthest beyond
            box = [for (b = boxes)
                let(du = abs(p[0] - b[0]) - b[2], dv = abs(p[1] - b[1]) - b[3])
                du >= dv ? [[p[0] < b[0] ? 1 : -1, 0], (p[0] < b[0] ? b[0] : -b[0]) - b[2]]
                         : [[0, p[1] < b[1] ? 1 : -1], (p[1] < b[1] ? b[1] : -b[1]) - b[3]]],
            c = tidy(clip_all([[-w, -h], [w, -h], [w, h], [-w, h]], concat(near, edge, box))))
        if (len(c) >= 3)
        let(m = [for (k = [0 : len(c) - 1]) 1] * c / len(c),
            r = min([for (k = [0 : len(c) - 1])
                let(a = c[k], e = c[(k + 1) % len(c)] - a) cross(e, m - a) / norm(e)]))
        if (r > 0.7)
            [m[0], m[1], [for (q = c) q - m], r]];

// ---------------------------------------------------------------- checks ---
assert(nh == 0 || Hb >= web + 1,
    str("Base is only ", Hb, " mm tall; the hinge needs ", ceil((web + 1) * 10) / 10,
        ". Raise Inner_height or lower Lid_height."));
assert(nl == 0 || z_bar >= webp + 1,
    str("Base is only ", Hb, " mm tall; the latch needs ", ceil((Latch_drop + webp + 1) * 10) / 10,
        ". Raise Inner_height, or lower Lid_height or Latch_drop."));
assert(!Include_tray || min(cell_w, cell_d) >= 5,
    str("Tray pockets would be only ", floor(max(0, min(cell_w, cell_d)) * 10) / 10,
        " mm across. Use fewer ", cell_w < cell_d ? "columns." : "rows."));
assert(!Include_tray || lip_room >= Tray_floor + 3,
    "The base is too shallow for a tray. Raise Inner_height or lower Lid_height.");
assert(nh == 0 || Lid_height >= web + Edge_chamfer + 0.5,
    str("Lid_height must be at least ", ceil((web + Edge_chamfer + 0.5) * 10) / 10, " for the hinge."));
assert(Lid_height - Lid_top_thickness >= Rim_gap + Lip_thickness + 1,
    "Lid is too shallow for its lip; raise Lid_height.");
assert(flat_back >= nh * Gh + (nh - 1) * 4,
    str("Back wall flat (", round(flat_back * 10) / 10, " mm) is too short for ", nh, " hinge(s) of ",
        Gh, " mm. Use a shorter screw, fewer hinges, or a smaller Corner_radius."));
assert(nl == 0 || kl >= 6, "Latch screw too short for a usable latch; pick a longer one.");
assert(flat_back >= nl * (Gl + 2), "Front wall too short for the latch(es).");
assert(Wall >= 1.2, "Wall too thin for the knuckle webs to anchor in.");
assert(!press || Lip_height >= 2 * bead_h + min(0.6, Lip_height / 3) + 0.5,
    str("Lip_height must be at least ", ceil((2 * bead_h + 1.1) * 10) / 10,
        " mm to carry the snap bead."));
assert(!press || Wall - groove_d >= 1,
    "Wall too thin for the snap groove; raise Wall or lower Snap_bead.");
assert(!press || Hb - Floor_thickness > Lip_height + 1, "Base too shallow for the lid's lip.");
assert(!patterned || Wall - pd >= 1.2,
    str("Pattern_depth leaves only ", Wall - pd, " mm of wall; keep at least 1.2."));
assert(!(patterned && Texture_lid_top) || Lid_top_thickness - pd >= 1,
    "Pattern_depth is too deep for the lid top. Raise Lid_top_thickness or turn off Texture_lid_top.");
assert(!text_top || Lid_top_thickness - Text_depth >= 0.8,
    "Text_depth is too deep for the lid top; raise Lid_top_thickness or lower Text_depth.");
assert(!text_side || Wall - Text_depth >= 1.2,
    str("Text_depth leaves only ", Wall - Text_depth, " mm of wall under side text; keep at least 1.2."));
assert(!has_text || text_k * Text_size >= 2.5,
    str("There is no room for this text on the ", Text_face,
        ": it would have to shrink below 2.5 mm tall. Shorten it, or pick another face."));
assert(!has_logo || Lid_top_thickness - Logo_depth >= 0.8,
    "Logo_depth is too deep for the lid top; raise Lid_top_thickness or lower Logo_depth.");
assert(!has_logo || min(logo_w, logo_h) >= 3,
    "There is no room for the logo on the lid top; lower Logo_margin or the text beside it.");
assert(!(has_logo && text_top)
       || abs(logo_cx - text_cx) >= (logo_w + text_w) / 2 + logo_pad + text_pad + 1
       || abs(logo_cy - text_cy) >= (logo_h + text_h) / 2 + logo_pad + text_pad + 1,
    "The logo and the lid text overlap. Put one of them in a corner, or make them smaller.");
assert(!(bevelled && honeycomb) || ps - 2 * pd >= 1,
    "Cells too small for a 45 deg bevel at this depth. Raise Pattern_size or lower Pattern_depth.");
assert(!(bevelled && Texture == "diamond") || dia_a - pd * sqrt(2) >= 0.5,
    "Diamonds too small for a 45 deg bevel at this depth. Raise Pattern_size or lower Pattern_depth.");

echo(str("OUTER  ", Wo, " x ", Do, " x ", Ht, " mm body",
         nl > 0 ? str("; ", Do + 4 * kr + 2 * Swing_gap, " mm deep over hinge and latch")
         : nh > 0 ? str("; ", Do + 2 * kr + Swing_gap, " mm deep over the hinge") : ""));
echo(str("INNER  ", Wi, " x ", Di, " x ", Hi, " mm (lip takes ", Lip_height,
         " mm round the rim)"));
echo(str("BASE   ", Hb, " mm tall; LID ", Lid_height, " mm"));
echo(str("LATCHES  ", nl));
if (Include_tray)
    echo(str("TRAY  ", len(tray_pockets), len(tray_pockets) == 1 ? " pocket, " : " pockets, ",
             round((lip_room - Tray_floor) * 10) / 10, " mm deep"));
if (pins)
    echo(str("HARDWARE  none (", nh + nl, " printed pin", nh + nl > 1 ? "s)" : ")"));
else if (nh + nl > 0)
    echo(str("HARDWARE  ", nh, " x M3x", Hinge_screw_length,
             nl > 0 ? str(" + ", nl, " x M3x", Latch_screw_length) : "",
             " socket head, ", nh + nl, " x M3 hex nut"));
else echo("HARDWARE  none (press-fit lid)");
echo(str("AXES  hinge y=", yh, " z=", Hb, "; latch y=", yl, " z=", Hb));
if ((has_text && text_k < 0.999) || (has_logo && logo_k < 0.999))
    echo(str("FIT  ",
             has_text && text_k < 0.999 ? str("text ", round(text_k * Text_size * 10) / 10, " mm tall") : "",
             has_text && text_k < 0.999 && has_logo && logo_k < 0.999 ? " · " : "",
             has_logo && logo_k < 0.999 ? str("logo ", round(logo_k * Logo_width), " mm wide") : ""));
if (Texture == "chevron" || Texture == "topographic" || Texture == "tire tracks")
    echo(str("TEXTURE  ", Texture, ": across each panel"));
else if (patterned)
    echo(str("TEXTURE  ", Texture, ": base ",
             len(pan_right_base[7]) + len(pan_left_base[7]) + len(pan_front_base[7]) + len(pan_back_base[7]),
             " cells; lid ",
             2 * len(pan_ends_lid[7]) + len(pan_front_lid[7]) + len(pan_back_lid[7]) + len(pan_top[7]),
             " cells"));

// ------------------------------------------------------------- primitives ---
function rclamp(w, d, r) = max(eps, min(r, w / 2 - eps, d / 2 - eps));

module rrect(w, d, r) {
    rr = rclamp(w, d, r);
    // A corner clamped to (near) sharp gets 4 steps, not 48: 48 round a
    // 0.01 mm arc leave vertices nanometres apart (a broken STL).
    offset(r = rr, $fn = rr < 0.05 ? 4 : $fn) square([w - 2 * rr, d - 2 * rr], center = true);
}

module outline(inset = 0) rrect(Wo - 2 * inset, Do - 2 * inset, R - inset);

module slab(z0, h, inset = 0)
    translate([0, 0, z0]) linear_extrude(h) outline(inset);

// Body block with 45 deg chamfers top and bottom.
// The chamfer's inset outline keeps a corner radius of at least 0.5 mm: with
// a chamfer close to the corner radius the arc shrinks to a fraction of a mm,
// and 48 steps round it leave vertices nanometres apart (a broken STL).
module chamfer_face(z0, c)
    translate([0, 0, z0]) linear_extrude(eps)
        rrect(Wo - 2 * c, Do - 2 * c, max(R - c, min(R, 0.5)));
module cblock(z0, h, cb, ct) hull() {
    chamfer_face(z0, cb);
    slab(z0 + cb, h - cb - ct, 0);
    chamfer_face(z0 + h - eps, ct);
}

// Extrude a 2D profile drawn in (Y, Z) along +X, from x0 for len.
module xprism(x0, len)
    translate([x0, 0, 0]) rotate([90, 0, 90]) linear_extrude(len) children();

// Knuckle on axis (ya, za), anchored to a wall face at y = yw. side = -1 keeps
// the web below the parting line (base), +1 above it (lid).
// The web stops seam_gap short of the parting line. Ending it exactly on the
// line lays its face on the part's own face, and OpenSCAD's 2D rounding then
// leaves zero-thickness slivers in the mesh whenever the parting height is
// not a round number.
seam_gap = 0.02;
module knuckle_2d(ya, za, yw, side, root = 1, gap = seam_gap) {
    into = yw > ya ? 1 : -1;
    z_web = side > 0 ? za : za - web;
    union() {
        translate([ya, za]) circle(kr);
        intersection() {
            hull() {
                translate([ya, za]) circle(kr);
                translate([into > 0 ? yw : yw - root, z_web]) square([root, web]);
            }
            translate([min(ya, yw) - kr - 2, side > 0 ? za + gap : za - web - 2])
                square([abs(ya - yw) + 2 * kr + 4, web + 2 - gap]);
        }
    }
}

// A knuckle of length len from x0, rounded the same way as the latch (see
// rounded_prism). Its root runs 1 + r into the wall so the rounding of the
// buried end stays inside the wall instead of notching the joint; whatever
// reaches past the wall is cut away again with the cavity. Rounded webs stop
// 0.2 mm short of the parting line: at 0.02 the web's end meets the barrel
// almost exactly at its tangent, and rounding that leaves vertices a few
// nanometres apart (they collapse into a broken STL).
r_knuckle = min(Knuckle_rounding, k_prong / 2 - 0.5);
module knuckle(x0, len, ya, za, yw, side)
    rounded_prism(x0, len, r_knuckle) rounded_2d(r_knuckle)
        knuckle_2d(ya, za, yw, side, 1 + r_knuckle, r_knuckle > 0 ? 0.2 : seam_gap);

// Pin bore through a whole joint, with a head counterbore at -X and a nut
// trap (point up, so it prints without support) at +X.
module pin_holes(xc, G, ya, za) {
    translate([xc - G / 2 - 1, ya, za]) rotate([0, 90, 0])
        cylinder(d = Pivot_bore, h = G + 2);
    translate([xc - G / 2 - 1, ya, za]) rotate([0, 90, 0])
        cylinder(d = Head_bore, h = Head_depth + 1);
    translate([xc + G / 2 - Nut_depth, ya, za]) rotate([0, 90, 0])
        cylinder(r = Nut_flats / sqrt(3), h = Nut_depth + 1, $fn = 6);
}

// V grooves. Each cutter is a square bar turned 45 deg, centred `out` beyond
// the face so its side corners are in the air rather than on the face.
module end_grooves(z0, z1) {
    len = Do - 2 * R - 4;
    out = 0.3;
    s = (Groove_depth + out) * sqrt(2);
    if (len > 4 && z1 > z0)
        for (side = [-1, 1], z = [z0 : Groove_pitch : z1])
            translate([side * (Wo / 2 + out), 0, z]) rotate([0, 45, 0])
                cube([s, len, s], center = true);
}

// One honeycomb cell cutter in panel space: the face is z = 0, material below.
// A single sloped prism carried 0.5 mm out through the face, so the face cuts
// it cleanly. A crease or step lying exactly on the face leaves vertices a
// few nanometres apart, which collapse into a broken mesh in an STL.
// The diamond is the same with 4 sides: corner radius dia_a, and a 45 deg
// bevel pulls each corner in by depth * sqrt(2).
module prism_cell(r_face, r_floor, sides) {
    over = 0.5;
    r_top = r_face + (r_face - r_floor) * over / pd;
    translate([0, 0, -pd])
        linear_extrude(pd + over, scale = r_top / r_floor) circle(r = r_floor, $fn = sides);
}

// Dots: a ball whose cap is ps wide and pd deep. The ball's surface crosses
// the face at an angle, so there is no crease lying on it.
module dot_cell() translate([0, 0, cap_r - pd]) sphere(r = cap_r, $fn = 32);

// Ribs: a rounded bar, the dot's ball swept up the panel for len.
module rib_cell(len) hull()
    for (s = [-1, 1]) translate([0, s * len / 2, cap_r - pd]) sphere(r = cap_r, $fn = 32);

module cell_cutter(c) translate([c[0], c[1], 0])
    if (honeycomb) prism_cell(hex_r, bevelled ? (ps - 2 * pd) / sqrt(3) : hex_r, 6);
    else if (Texture == "diamond") prism_cell(dia_a, bevelled ? dia_a - pd * sqrt(2) : dia_a, 4);
    else if (Texture == "dots") dot_cell();
    else if (Texture == "ribs") rib_cell(c[2]);
    else if (Texture == "triangles") triangle_cell(c[2]);
    else if (Texture == "basket weave") bar_cell(c[2]);
    else if (Texture == "voronoi") voronoi_cell(c[2], c[3]);

// A three-sided pyramid, point down. Barely proud of the face, because its
// corners run outwards fast and must not reach a hinge or latch.
module triangle_cell(up) translate([0, 0, -pd]) rotate(up * 90)
    cylinder(r1 = 0, r2 = tri_r * (pd + 0.05) / pd, h = pd + 0.05, $fn = 3);

module bar_cell(flat) rotate(flat ? 0 : 90) {
    b = bev((bar_w - 0.5) / 2);
    o = 0.5 * b / pd;
    hull() {
        translate([0, 0, -pd + 0.005]) cube([bar_l - 2 * b, bar_w - 2 * b, 0.01], center = true);
        translate([0, 0, 0.5]) cube([bar_l + 2 * o, bar_w + 2 * o, 0.01], center = true);
    }
}

// Shrinks towards its centre with depth: 45 deg at the nearest edge, gentler
// elsewhere, and no edge can vanish on the way down.
module voronoi_cell(corners, r) {
    k = 1 - bev(0.6 * r) / r;
    translate([0, 0, -pd]) linear_extrude(pd + 0.5, scale = (1 + (1 - k) * 0.5 / pd) / k)
        polygon(corners * k);
}

// The panel's outline less its keep-out boxes, for patterns cut across it.
module panel_2d(P) difference() {
    offset(r = P[2]) square([P[0] - 2 * P[2], P[1] - 2 * P[2]], center = true);
    for (b = P[3]) translate([b[0], b[1]]) square([2 * b[2], 2 * b[3]], center = true);
}

// One zigzag groove at height v0 across [-n, n] half-zigzags, as one solid.
module chevron_row(v0, n) {
    b = bev((chev_w - 0.5) / 2);
    lo = (chev_w / 2 - b) * sqrt(2);
    hi = (chev_w / 2 + 0.5 * b / pd) * sqrt(2);
    m = 2 * n;
    pts = [for (i = [0 : m])
        let(u = (i - n) * chev_u, v = v0 + (abs(i - n) % 2 == 0 ? 0.5 : -0.5) * chev_u)
        each [[u, v - lo, -pd], [u, v + lo, -pd], [u, v + hi, 0.5], [u, v - hi, 0.5]]];
    polyhedron(pts, concat([[0, 1, 2, 3], [for (k = [3 : -1 : 0]) 4 * m + k]],
        [for (i = [0 : m - 1], k = [0 : 3])
            [4 * i + k, 4 * (i + 1) + k, 4 * (i + 1) + (k + 1) % 4, 4 * i + (k + 1) % 4]]));
}
module chevron_cut(P) intersection() {
    pitch = (chev_w + pg) * sqrt(2);
    nr = ceil((P[1] + chev_u) / pitch / 2) + 1;
    for (j = [-nr : nr]) chevron_row(j * pitch, ceil(P[0] / chev_u / 2) + 1);
    translate([0, 0, -pd - 1]) linear_extrude(pd + 3) panel_2d(P);
}

module lozenge_2d() hull() {
    circle(d = tread_w, $fn = 24);
    for (s = [-1, 1]) translate([s * tread_a, 0]) circle(r = 0.5, $fn = 12);
}
module tread_cut(P) difference() {
    translate([0, 0, -pd]) linear_extrude(pd + 0.5) panel_2d(P);
    for (c = P[7]) translate([c[0], c[1], 0]) rotate(45 * c[2]) hull() {
        translate([0, 0, -pd - 0.3]) linear_extrude(0.01) offset(delta = tread_b * (1 + 0.3 / pd)) lozenge_2d();
        translate([0, 0, 0.2]) linear_extrude(0.01) offset(delta = -tread_b * 0.2 / pd) lozenge_2d();
    }
}

// Tire tracks: the print an off-road tyre leaves, its lugs sunk into the face.
// One or more tracks run the long way along the panel, sized to fill it.
//
// Each tread is one half of the tyre over one repeat, as
// [repeat length, lean, thinnest part of a lug, lugs], all in half-widths.
// Lug corners are [along 0..1 of the repeat, across 0 (middle) .. 1 (edge)],
// anticlockwise. The other half is the mirror image half a repeat further on,
// so a lug may reach over the middle (across < 0) where the other side leaves
// room. Lean tilts both halves into a V; a lug that crosses the middle needs a
// corner at across = 0, where it bends.
treads = [
    ["mud terrain", 1.25, 0.45, 0.32, [
        [[0, 0], [0, -0.14], [0.5, -0.14], [0.5, 0], [0.5, 0.27], [0.3, 0.27], [0.3, 0.82], [0.2, 0.92], [0, 0.92]],
        [[0.5, 0.14], [1, 0.14], [1, 0.62], [0.3, 0.62], [0.3, 0.27], [0.5, 0.27]],
        [[0.36, 0.62], [0.94, 0.62], [0.94, 0.9], [0.84, 1], [0.46, 1], [0.36, 0.9]]]],
    ["rock crawler", 1.35, 0.12, 0.38, [
        [[0, 0], [0.04, -0.16], [0.46, -0.16], [0.5, 0], [0.5, 0.2], [0.3, 0.36], [0, 0.26]],
        [[0.52, 0.3], [0.64, 0.16], [0.9, 0.16], [1, 0.3], [0.98, 0.52], [0.78, 0.6], [0.54, 0.54]],
        [[0, 0.3], [0.3, 0.4], [0.5, 0.26], [0.5, 0.56], [0.42, 0.7], [0.42, 1], [0.08, 1], [-0.04, 0.86]],
        [[0.48, 0.68], [0.56, 0.57], [0.78, 0.63], [0.95, 0.57], [0.92, 0.94], [0.5, 0.94]]]],
    ["tractor", 1, 0.8, 0.34, [
        [[0, 0], [0, -0.16], [0.5, -0.16], [0.5, 0], [0.5, 0.16], [0.6, 0.3], [0.6, 0.84], [0.42, 1], [0, 1]]]],
    ["all terrain", 1, 0.75, 0.38, [
        [[0, 0], [0, -0.15], [0.5, -0.15], [0.5, 0], [0.5, 0.36], [0, 0.36]],
        [[0.5, 0.15], [1, 0.15], [1, 0.62], [0.5, 0.62]],
        [[0, 0.36], [0.5, 0.36], [0.5, 0.88], [0, 0.88]],
        [[0.5, 0.62], [1, 0.62], [1, 0.9], [0.9, 1], [0.5, 1]]]],
    ["sawtooth", 1.05, 0, 0.3, [
        [[0, -0.17], [0.5, -0.17], [0.5, 0.17], [0.66, 0.29], [0.5, 0.41], [0, 0.41]],
        for (x = [0, 0.5])
            [[x, 0.42], [x + 0.48, 0.42], [x + 0.6, 0.6], [x + 0.46, 0.8], [x + 0.56, 1],
             [x + 0.08, 1], [x - 0.02, 0.8], [x + 0.12, 0.6]]]],
    ["rally", 1, 0, 0.32, [
        for (x = [0, 0.5]) each [
            [[x, 0], [x + 0.48, 0], [x + 0.68, 0.27], [x + 0.48, 0.54], [x, 0.54], [x + 0.2, 0.27]],
            [[x, 0.56], [x + 0.48, 0.56], [x + 0.42, 1], [x - 0.06, 1]]]]]];
tread = treads[search([Tire_tread], treads)[0]];

// How each corner of polygon P moves when its sides all move in by 1.
function mitres(P) = [for (i = [0 : len(P) - 1])
    let(n = len(P), a = P[i] - P[(i + n - 1) % n], b = P[(i + 1) % n] - P[i],
        na = [-a[1], a[0]] / norm(a), nb = [-b[1], b[0]] / norm(b))
    (na + nb) / (1 + na * nb)];
function inset(P, d) = P + d * mitres(P);
// The furthest P's sides can move in before one of them shrinks to nothing.
function inset_max(P) =
    let(m = mitres(P), n = len(P))
    min([for (i = [0 : n - 1])
        let(e = P[(i + 1) % n] - P[i], r = (m[i] - m[(i + 1) % n]) * e / norm(e))
        r > 0.01 ? (norm(e) - 0.1) / r : 1000]);

// A sunk lug of any outline, its sides sloping in by b over the depth.
module lug_cell(P, b) {
    n = len(P);
    polyhedron(concat([for (q = inset(P, b)) [q[0], q[1], -pd]],
                      [for (q = inset(P, -0.5 * b / pd)) [q[0], q[1], 0.5]]),
        concat([[for (i = [0 : n - 1]) i], [for (i = [n - 1 : -1 : 0]) n + i]],
               [for (i = [0 : n - 1]) [i, n + i, n + (i + 1) % n, (i + 1) % n]]));
}

module tire_cut(P) {
    along = max(P[0], P[1]);
    across = min(P[0], P[1]);
    n = max(1, round(across / (4.5 * ps)));              // tracks side by side
    lane = across / n;
    half = n > 1 ? 0.44 * lane : lane / 2;
    rep = tread[1] * half;                            // length of one repeat
    lugs = [for (g = tread[4]) [for (c = g) [c[0] * rep - tread[2] * abs(c[1]) * half, c[1] * half]]];
    // Moving a lug's sides in makes first the gap, then the slope: together no
    // more than its shape allows, and never leaving a floor under 0.5 mm wide.
    room = 0.9 * min((tread[3] * half - 0.5) / 2, min([for (g = lugs) inset_max(g)]));
    gap = min(max(0.6, 0.11 * pg * half), 1.6 * room);    // wider on a bigger tyre
    b = bev(room - gap / 2);
    m = ceil(along / rep / 2) + 2;
    // Slide the tread along so no lug corner, at the face or the floor, falls
    // almost on a line where the panel is trimmed: that breaks the mesh.
    ax = P[0] >= P[1] ? 0 : 1;
    trims = concat([-along / 2, along / 2], [for (t = P[3], k = [-1, 1]) t[ax] + k * t[ax + 2]]);
    ends = [for (g = lugs, d = [gap / 2, gap / 2 + b], c = inset(g, d)) c[0]];
    function clear(shift) = min([for (t = trims, c = ends)
        let(d = t - c - shift, r = rep / 2) abs(d - r * round(d / r))]);
    shifts = [for (k = [0 : 12]) let(v = k * rep / 26) [clear(v), v]];
    best = max([for (v = shifts) v[0]]);
    slide = [for (v = shifts) if (v[0] == best) v[1]][0];
    if (gap >= 0.5) intersection() {
        rotate(P[0] >= P[1] ? 0 : 90)
            for (g = lugs) {
                r = inset(g, gap / 2);
                for (k = [0 : n - 1], i = [-m : m], s = [0, 1])
                    translate([(i + s / 2) * rep + slide, (k - (n - 1) / 2) * lane, 0])
                        mirror([0, s, 0]) lug_cell(r, b);
            }
        translate([0, 0, -pd - 1]) linear_extrude(pd + 3) panel_2d(P);
    }
}

// Contour lines by marching squares over a sum of random waves. The walls
// share one landscape in height, so lines carry on from the base to the lid.
topo_n = 6;
function topo_waves(id) =
    let(r = rands(0, 1, 3 * topo_n, Pattern_seed * 131 + id * 17))
    [for (i = [0 : topo_n - 1])
        let(a = 180 * (i + r[3 * i]) / topo_n, l = ps * (6 + 7 * r[3 * i + 1]))
        [360 * cos(a) / l, 360 * sin(a) / l, 360 * r[3 * i + 2], l / (2 * PI * sqrt(topo_n / 2)) / topo_step]];

// The line's two edge points at p on a contour, taken across it from the
// landscape's own slope. Neighbouring pieces work out the same two points, so
// they share an edge exactly and join without slivers. The line thins where
// it bends tighter than its width, and where the next line comes close, so
// lines never fold over or run into each other. [] where nothing is left.
function topo_edge(waves, p, zc) =
    let(rad = PI / 180,
        t = [for (q = waves) let(a = q[0] * p[0] + q[1] * (p[1] + zc) + q[2])
            [q[3] * cos(a) * q[0], q[3] * cos(a) * q[1],
             q[3] * sin(a) * q[0] * q[0], q[3] * sin(a) * q[0] * q[1], q[3] * sin(a) * q[1] * q[1]]],
        d = [for (q = waves) 1] * t,
        gx = d[0] * rad, gy = d[1] * rad, g = max(1e-6, norm([gx, gy])),
        curve = abs(d[2] * gy * gy - 2 * d[3] * gx * gy + d[4] * gx * gx) * rad * rad / (g * g * g),
        hw = min(topo_w / 2, 0.7 / max(curve, 1e-6), (1 / g - 0.6) / 2))
    hw < 0.2 ? [] : [p + [gx, gy] * hw / g, p - [gx, gy] * hw / g];

// Is the strip a-b a plain four-sided piece? Where a contour doubles back at a
// pass between two hills its ends can face different ways and the strip would
// cross itself; the line is left open there instead.
function topo_plain(a, b) =
    let(na = (a[0] - a[1]) / norm(a[0] - a[1]), nb = (b[0] - b[1]) / norm(b[0] - b[1]),
        t = b[0] + b[1] - a[0] - a[1], l = norm(t))
    na * nb > 0.5 && abs(na * t) < 0.8 * l && abs(nb * t) < 0.8 * l;

// Moves x off any of the lines at es it all but touches, so trimming a strip
// at the panel's edge never leaves two corners almost on top of each other.
function off_lines(x, es, i = 0) =
    i == len(es) ? x : abs(x - es[i]) < 0.02 ? es[i] + 0.03 : off_lines(x, es, i + 1);

module topo_cut(P) {
    eu = concat([-P[0] / 2, P[0] / 2], [for (b = P[3], k = [-1, 1]) b[0] + k * b[2]]);
    ev = concat([-P[1] / 2, P[1] / 2], [for (b = P[3], k = [-1, 1]) b[1] + k * b[3]]);
    waves = topo_waves(P[4]);
    st = max(ps / 4, P[0] / 120, P[1] / 120);
    nu = ceil(P[0] / st / 2) + 1;
    nv = ceil(P[1] / st / 2) + 1;
    f = [for (j = [-nv : nv]) [for (i = [-nu : nu])
        let(u = i * st, v = j * st + P[5])
        [for (q = waves) q[3] * sin(q[0] * u + q[1] * v + q[2])] * [for (q = waves) 1]]];
    // Where level l crosses the grid edge from q to r. Always worked out from
    // the lower-left end, so both squares on that edge get the same point, and
    // kept off the ends, so two crossings are never almost on top of each other.
    function cross_at(q, r, a, b, l) =
        q[0] > r[0] || q[1] > r[1] ? cross_at(r, q, b, a, l) :
        (q + (r - q) * max(0.06, min(0.94, (l - a) / (b - a)))) * st;
    strips = [for (j = [0 : 2 * nv - 1], i = [0 : 2 * nu - 1])
        let(c = [f[j][i], f[j][i + 1], f[j + 1][i + 1], f[j + 1][i]],
            q = [[i - nu, j - nv], [i + 1 - nu, j - nv], [i + 1 - nu, j + 1 - nv], [i - nu, j + 1 - nv]])
        for (l = [ceil(min(c)) : 1 : floor(max(c))])
            let(x = [for (k = [0 : 3]) let(k1 = (k + 1) % 4)
                    if ((c[k] < l) != (c[k1] < l)) topo_edge(waves, cross_at(q[k], q[k1], c[k], c[k1], l), P[5])])
            for (m = [0 : 2 : len(x) - 2])
                let(a = x[m], b = x[m + 1])
                if (len(a) == 2 && len(b) == 2 && topo_plain(a, b))
                    [for (e = [a[0], a[1], b[1], b[0]]) [off_lines(e[0], eu), off_lines(e[1], ev)]]];
    translate([0, 0, -pd]) linear_extrude(pd + 0.5) intersection() {
        union() for (g = strips) polygon(g);
        panel_2d(P);
    }
}

module panel_cut(P) if (P[6]) {
    if (Texture == "chevron") chevron_cut(P);
    else if (Texture == "tread plate") tread_cut(P);
    else if (Texture == "topographic") topo_cut(P);
    else if (Texture == "tire tracks") tire_cut(P);
    else for (c = P[7]) cell_cutter(c);
}

// Panel space onto each face: u along the face, v up, +z out of the case.
module on_end_r(zc) translate([Wo / 2, 0, zc]) rotate([90, 0, 90]) children();
module on_end_l(zc) mirror([1, 0, 0]) on_end_r(zc) children();
module on_ends(zc) { on_end_r(zc) children(); on_end_l(zc) children(); }

// Same faces, but the right way round to read from outside (on_back and
// on_end_l mirror, which is fine for patterns and wrong for lettering).
module face_frame(face, zc)
    if (face == "front") translate([0, -Do / 2, zc]) rotate([90, 0, 0]) children();
    else if (face == "back") translate([0, Do / 2, zc]) rotate([90, 0, 180]) children();
    else if (face == "right end") translate([Wo / 2, 0, zc]) rotate([90, 0, 90]) children();
    else if (face == "left end") translate([-Wo / 2, 0, zc]) rotate([90, 0, -90]) children();
module on_front(zc) translate([0, -Do / 2, zc]) rotate([90, 0, 0]) children();
module on_back(zc) mirror([0, 1, 0]) on_front(zc) children();

module pattern_walls(right, left, front, back) {
    on_end_r(right[5]) panel_cut(right);
    on_end_l(left[5]) panel_cut(left);
    on_front(front[5]) panel_cut(front);
    on_back(back[5]) panel_cut(back);
}

// V-profile ring pointing outward: its flat side on the outline inset by
// `inset`, its tip h further out, 45 deg flanks h above and below zc. Only the
// part outside keep_inset is kept, so it is a ring, not a plate.
module vring(zc, inset, h, keep_inset) difference() {
    hull() {
        slab(zc - h, eps, inset);
        slab(zc - eps / 2, eps, inset - h);
        slab(zc + h - eps, eps, inset);
    }
    slab(zc - h - 1, 2 * h + 2, keep_inset);
}

// ------------------------------------------------------------------- base ---
module bar_2d() translate([yl, z_bar]) intersection() {
    circle(bar_r);
    translate([-5, -bar_flat]) square([10, 10]);
}

// The latch bar and the two prongs that carry it, 45 deg underneath.
module latch_bar(xc) {
    for (x0 = [xc - Gl / 2, xc + Gl / 2 - k_prong])
        rounded_prism(x0, k_prong, r_knuckle) rounded_2d(r_knuckle) hull() {
            translate([yl, z_bar]) circle(prong_r);
            translate([y_front, z_bar - webp]) square([1 + r_knuckle, webp + prong_r]);
        }
    xprism(xc - Gl / 2 + 2, Gl - 4) bar_2d();
}

module dividers() {
    dh = Divider_height > 0 ? min(Divider_height, lip_room) : lip_room;
    t = Divider_thickness;
    intersection() {
        slab(Floor_thickness - eps, dh + eps, Wall / 2);
        union() {
            if (Dividers_x > 0) for (i = [1 : Dividers_x])
                translate([-Wi / 2 + i * Wi / (Dividers_x + 1) - t / 2, -Do / 2, Floor_thickness - eps])
                    cube([t, Do, dh + eps]);
            if (Dividers_y > 0) for (i = [1 : Dividers_y])
                translate([-Wo / 2, -Di / 2 + i * Di / (Dividers_y + 1) - t / 2, Floor_thickness - eps])
                    cube([Wo, t, dh + eps]);
        }
    }
}

module base() {
    difference() {
        union() {
            cblock(0, Hb, Edge_chamfer, 0);
            for (x = hinge_x) {
                knuckle(x - Gh / 2, kh, yh, Hb, Do / 2, -1);
                knuckle(x + Gh / 2 - kh, kh, yh, Hb, Do / 2, -1);
            }
            for (x = latch_x) latch_bar(x);
        }
        slab(Floor_thickness, Hb, Wall);
        for (x = hinge_x) pin_holes(x, Gh, yh, Hb);
        if (press) vring(snap_z, Wall, groove_d, Wall + 1);
        if (Texture == "grooves") end_grooves(Edge_chamfer + 2, press ? snap_z - groove_d - 1 : Hb - 2);
        if (patterned)
            pattern_walls(pan_right_base, pan_left_base, pan_front_base, pan_back_base);
        if (text_side) side_text_cut();
    }
    if (use_dividers) dividers();
}

// ------------------------------------------------------------------- text ---
// Letters centred on the origin, by their own box, shrunk
// to fit and turned. Placed on the lid top or a side by the callers.
module text_shape() rotate(Text_rotation) scale(text_k)
    translate([0, -text_low(Lid_text, Text_size) - text_h0 / 2])
        text(Lid_text, size = Text_size, font = text_font, halign = "center");
module text_2d() translate([text_cx, text_cy]) text_shape();

// What is cut from the lid top, carried 0.5 mm out through the top face.
// Embossed cuts a recess round the letters and leaves the letters standing,
// their tops flush with the lid top, so the lid still prints top-down with
// the letters on the bed holding up the short bridges between them.
module text_cut() translate([0, 0, Ht - Text_depth]) linear_extrude(Text_depth + 0.5)
    if (Text_style == "embossed") difference() { offset(r = text_pad) text_2d(); text_2d(); }
    else text_2d();

// Side text, in the face's own frame: face at z = 0, material below.
module side_text_2d() text_shape();
module side_text_cut() face_frame(Text_face, side_zc)
    translate([0, 0, -Text_depth]) linear_extrude(Text_depth + 0.5)
        if (Text_style == "embossed") difference() { offset(r = text_pad) side_text_2d(); side_text_2d(); }
        else side_text_2d();
// The side inlay rides with the base, which prints upright as it stands.
module base_inlay_part() if (side_inlay) face_frame(Text_face, side_zc)
    translate([0, 0, -Text_depth]) linear_extrude(Text_depth) side_text_2d();

// The inlay: exactly fills the engraving. Load it with the lid as one object
// in two parts and give it its own filament.
module text_part() translate([0, 0, Ht - Text_depth]) linear_extrude(Text_depth) text_2d();

// ------------------------------------------------------------------- logo ---
module logo_2d() translate([logo_cx, logo_cy]) rotate(Logo_rotation)
    resize([logo_w0 * logo_k, logo_h0 * logo_k]) import(Logo_file, center = true);

module logo_cut() translate([0, 0, Ht - Logo_depth]) linear_extrude(Logo_depth + 0.5)
    if (Logo_style == "embossed") difference() { offset(r = logo_pad) logo_2d(); logo_2d(); }
    else logo_2d();

module logo_part() translate([0, 0, Ht - Logo_depth]) linear_extrude(Logo_depth) logo_2d();

// Everything that fills an inlay, as one part: the lettering and the logo.
module inlay_part() {
    if (inlay) text_part();
    if (logo_inlay) logo_part();
}

// -------------------------------------------------------------------- lid ---
module lid() {
    lip_in = Wall + Rim_gap + Lip_thickness;
    ch = min(0.6, Lip_height / 3);
    difference() {
        union() {
            cblock(Hb, Lid_height, 0, Edge_chamfer);
            // locating lip, with a lead-in chamfer on its outer bottom edge
            hull() {
                slab(Hb - Lip_height, eps, Wall + Rim_gap + ch);
                slab(Hb - Lip_height + ch, Lip_height - ch + eps, Wall + Rim_gap);
            }
            if (press)
                vring(snap_z, Wall + Rim_gap, bead_h, Wall + Rim_gap + Lip_thickness / 2);
            for (x = hinge_x)
                knuckle(x - kh / 2, kh, yh, Hb, Do / 2, 1);
            for (x = latch_x) {
                knuckle(x - Gl / 2, k_prong, yl, Hb, y_front, 1);
                knuckle(x + Gl / 2 - k_prong, k_prong, yl, Hb, y_front, 1);
            }
        }
        // cavity: inside the lip, then a 45 deg shoulder out to the lid wall
        // (the shoulder is what lets the lid print upside down unsupported)
        slab(Hb - Lip_height - 1, Lip_height + 1 + eps, lip_in);
        hull() {
            slab(Hb, eps, lip_in);
            slab(Hb + lip_in - Wall, Lid_height - Lid_top_thickness - (lip_in - Wall), Wall);
        }
        for (x = hinge_x) pin_holes(x, Gh, yh, Hb);
        for (x = latch_x) pin_holes(x, Gl, yl, Hb);
        if (Texture == "grooves") end_grooves(Hb + 2, Ht - Edge_chamfer - 2);
        if (patterned) {
            pattern_walls(pan_ends_lid, pan_ends_lid, pan_front_lid, pan_back_lid);
            translate([0, 0, Ht]) panel_cut(pan_top);
        }
        if (has_logo) logo_cut();
        if (text_top) {
            text_cut();
        }
    }
}

// ------------------------------------------------------------------ latch ---
// The latch is rounded by "opening" its shape: shrink it by r, then grow it
// back by r. That rounds every outside corner and edge and can only ever
// remove material, so the rounded latch never reaches anywhere the sharp one
// did not - the fit and swing checks still hold. The jaw is rounded less
// than the body: it is only jaw_t (1.5 mm) thick, and shrinking it by more
// than half that would erase it.
r_body = min(Latch_rounding, arm_t / 2 - 0.15);
r_hook = min(Latch_rounding, 0.4);

module rounded_2d(r) if (r > 0) offset(r = r) offset(delta = -r) children(); else children();

// The rounding ball. OpenSCAD's sphere() has no vertex on its axes: its
// extremes sit at r * cos(15) for $fn = 12, so rounded flat faces end up
// r * (1 - cos 15) = 3.4% of r short of where they were (always inside the
// original, never beyond it). Where that matters - a face that must sit on the
// print bed - the placement adds it back (see ball_short). A ball with exact
// axis vertices (a hull of three circles) fixed that but left near-duplicate
// vertices all over the hinge parts, so it was dropped.
function ball_short(r) = r * (1 - cos(15));

// Prism of a profile along X with every edge rounded to r (sides included).
module rounded_prism(x0, len, r) {
    if (r > 0)
        minkowski() {
            xprism(x0 + r, len - 2 * r) offset(delta = -r) children();
            sphere(r, $fn = 12);
        }
    else xprism(x0, len) children();
}

// Knuckle, arm and thumb tab. y grows towards the wall.
module latch_body_2d() union() {
    hull() {
        translate([yl, Hb]) circle(kr);
        translate([yl - kr, Hb - kr]) square([arm_t, kr]);
    }
    translate([yl - kr, z_ring - jaw_out]) square([arm_t, Hb - z_ring + jaw_out]);
    polygon([[arm_in, z_ring - jaw_out + eps], [arm_in, z_latch_bot],
             [yl - kr - tab_flare, z_latch_bot], [yl - kr, z_ring - jaw_out + eps]]);
}

// Snap jaw: a C round the bar, open towards the wall. Its mouth is Latch_snap
// narrower than the bar on each side and flares out as a lead-in.
module latch_hook_2d() {
    mt = bar_r - Latch_snap; mb = bar_flat - Latch_snap; ym = 1.45;   // the flat of the bar ends at 1.1
    translate([yl, z_ring]) difference() {
        union() {
            circle(jaw_out);
            translate([-kr + 0.6, -jaw_out]) square([kr - 0.6, 2 * jaw_out]);
        }
        intersection() { circle(jaw_in); translate([-5, -bar_flat - 0.1]) square([5 + ym, 10]); }
        polygon([[0, -mb], [ym + 0.4, -mb], [ym + 3.4, -mb - 3], [ym + 3.4, mt + 3], [ym + 0.4, mt], [0, mt]]);
    }
}

// ------------------------------------------------------------ printed pins ---
// A pin that replaces the M3 screw and nut. The hex head seats in the nut
// pocket; the split tip snaps out behind the step in the screw-head
// counterbore. It prints lying down with one flat along its whole length, so
// it needs no support and its layers run along the pin, not across it.
pins = Printed_pins && nh + nl > 0;
pin_r = (Pivot_bore - Pin_clearance) / 2;
pin_flat = pin_r * 5 / 6;                    // axis to the flat it prints on
pin_catch = 0.35;                            // each barb's reach past the bore
pin_slot = 1;

// Local frame: x = 0 on the pocket floor, shank towards +x, bed towards -z.
module pin(G) {
    step = G - Nut_depth - Head_depth;       // where the counterbore opens out
    tip = G - Nut_depth - 0.3;               // just inside the far face
    barb = step + 0.3;
    out = Pivot_bore / 2 + pin_catch - pin_r;
    module sec(x, dy) xprism(x, 0.02) translate([dy, 0]) circle(r = pin_r);
    intersection() {
        difference() {
            union() {
                xprism(-(Nut_depth - 0.2), Nut_depth - 0.2)
                    circle(r = (Nut_flats - Pin_clearance) / sqrt(3), $fn = 6);
                xprism(-0.5, barb + 0.6) circle(r = pin_r);
                // Each half of the tip on its own side of the slot, or the
                // inward taper of one would stick out past the other.
                for (s = [-1, 1]) intersection() {
                    hull() { sec(barb, s * out); sec(barb + 0.5, s * out); sec(tip - 0.02, -s * 0.3); }
                    translate([0, s > 0 ? 0 : -10, -5]) cube([G, 10, 10]);
                }
            }
            hull() for (x = [step - 7, tip + 2])
                translate([x, 0, -5]) cylinder(d = pin_slot, h = 10, $fn = 24);
        }
        translate([-10, -10, -pin_flat]) cube([G + 20, 20, 20]);
    }
}

// In the case: head in the nut pocket at +x, turned so the hexes line up.
module placed_pin(xc, G, ya) translate([xc + G / 2 - Nut_depth, ya, Hb])
    rotate([0, 0, 180]) rotate([90, 0, 0]) pin(G);

// Every pin the case needs, side by side on the bed.
module print_pins() translate([0, 0, pin_flat]) {
    for (i = [0 : 1 : nh - 1]) translate([0, i * 10, 0]) pin(Gh);
    for (i = [0 : 1 : nl - 1]) translate([0, (nh + i) * 10, 0]) pin(Gl);
}

module latch(xc) difference() {
    union() {
        rounded_prism(xc - kl / 2, kl, r_body) rounded_2d(r_body) latch_body_2d();
        rounded_prism(xc - kl / 2, kl, r_hook) rounded_2d(r_hook) latch_hook_2d();
    }
    translate([xc - kl / 2 - 1, yl, Hb]) rotate([0, 90, 0])
        cylinder(d = Pivot_bore, h = kl + 2);
    // room for the bar where it reaches into the arm
    xprism(xc - kl / 2 - 1, kl + 2) translate([yl, z_ring]) intersection() {
        circle(jaw_in);
        translate([-5, -bar_flat - 0.1]) square([5, 10]);
    }
}

// ----------------------------------------------------------------- insert ---
module pocket(p, top) {
    shape = p[0]; x = p[1]; y = p[2]; w = p[3]; d = p[4]; cut = p[5]; r = p[6];
    translate([x, y, top - cut])
        if (shape == "circle") cylinder(d = w, h = cut + 1);
        else linear_extrude(cut + 1) rrect(w, d, r);
}

module insert() {
    ih = Insert_height > 0 ? min(Insert_height, lip_room) : lip_room;
    top = Floor_thickness + ih;
    notch = min(12, ih * 0.6);
    difference() {
        slab(Floor_thickness, ih, Wall + Insert_clearance);
        for (p = Pockets) pocket(p, top);
        if (Insert_finger_notches) for (s = [-1, 1])
            translate([s * Wi / 2, 0, top - notch]) cylinder(r = 9, h = notch + 1);
    }
}

// ------------------------------------------------------------------- tray ---
// Rounded pocket corners make the thin walls stiffer. Where the case's own
// corners are rounder than that, clipping to the tray's inner outline keeps a
// full wall there. Cut from one block: stacking walls on a floor with the same
// outline left near-duplicate vertices along the seam.
tray_fillet = 1;
module tray_block(m) {
    w = m[2] * (cell_w + Tray_wall) - Tray_wall;
    d = m[3] * (cell_d + Tray_wall) - Tray_wall;
    translate([-tray_w / 2 + Tray_wall + m[0] * (cell_w + Tray_wall) + w / 2,
               -tray_d / 2 + Tray_wall + m[1] * (cell_d + Tray_wall) + d / 2]) rrect(w, d, tray_fillet);
}
// An L, T or other shape: its cells, each reaching over the wall into any
// neighbour in the same pocket, with the outer corners rounded afterwards.
module tray_shape(p) offset(r = tray_fillet) offset(delta = -tray_fillet)
    for (c = [0 : Tray_columns - 1], r = [0 : Tray_rows - 1]) if (in_pocket(p, c, r)) {
        e = in_pocket(p, c + 1, r);
        n = in_pocket(p, c, r + 1);
        over = Tray_wall + cell_w / 2;
        up = Tray_wall + cell_d / 2;
        translate([-tray_w / 2 + Tray_wall + c * (cell_w + Tray_wall),
                   -tray_d / 2 + Tray_wall + r * (cell_d + Tray_wall)]) {
            square([cell_w + (e ? over : 0), cell_d]);
            if (n) square([cell_w, cell_d + up]);
            if (e && n && in_pocket(p, c + 1, r + 1)) square([cell_w + over, cell_d + up]);
        }
    }
module tray_pockets_2d() for (p = tray_pockets) if (len(p) == 1) tray_block(p[0]); else tray_shape(p);
module tray() {
    inset = Wall + Insert_clearance;
    difference() {
        slab(Floor_thickness, lip_room, inset);
        translate([0, 0, Floor_thickness + Tray_floor]) linear_extrude(lip_room)
            if (R - inset - Tray_wall > tray_fillet + 0.01) intersection() {
                outline(inset + Tray_wall);
                tray_pockets_2d();
            }
            else tray_pockets_2d();
    }
}

// ---------------------------------------------------------------- outputs ---
module about_hinge(a) translate([0, yh, Hb]) rotate([-a, 0, 0]) translate([0, -yh, -Hb]) children();
module about_latch(a) translate([0, yl, Hb]) rotate([-a, 0, 0]) translate([0, -yl, -Hb]) children();

module assembly() {
    if (Show == "all" || Show == "base") color(Base_color) base();
    if (side_inlay && (Show == "all" || Show == "baseinlay")) color(Inlay_color) base_inlay_part();
    if (use_insert && (Show == "all" || Show == "insert")) color(Inside_color) insert();
    if (Include_tray && (Show == "all" || Show == "tray")) color(Inside_color) tray();
    if (pins && (Show == "all" || Show == "pins"))
        for (x = hinge_x) color(Latch_color) placed_pin(x, Gh, yh);
    about_hinge(Open_angle) {
        if (pins && (Show == "all" || Show == "latchpins"))
            for (x = latch_x) color(Latch_color) placed_pin(x, Gl, yl);
        if (Show == "all" || Show == "lid") color(Lid_color) lid();
        if (any_inlay && (Show == "all" || Show == "text")) color(Inlay_color) inlay_part();
        if (Show == "all" || Show == "latch")
            for (x = latch_x) color(Latch_color) about_latch(Latch_angle) latch(x);
    }
}

module print_base() base();
module print_lid() translate([0, 0, Ht]) rotate([180, 0, 0]) lid();
// The latch's end faces are rounded, which leaves them ball_short short of
// kl / 2; drop it by the smaller shortfall so it sits on the bed.
module print_latch() translate([0, 0, kl / 2 - ball_short(min(r_body, r_hook))]) rotate([0, -90, 0])
    translate([0, -yl, -(Hb + z_latch_bot) / 2]) latch(0);
// Same transform as print_lid, so the two files line up when loaded together.
module print_text() translate([0, 0, Ht]) rotate([180, 0, 0]) inlay_part();
module print_insert() translate([0, 0, -Floor_thickness]) insert();
module print_tray() translate([0, 0, -Floor_thickness]) tray();

// Everything that goes with the base or the lid, laid out to fit a small bed.
module lid_set() { color(Lid_color) print_lid(); if (any_inlay) color(Inlay_color) print_text(); }
module base_set() { color(Base_color) print_base(); if (side_inlay) color(Inlay_color) base_inlay_part(); }
room = 6;
beside = 2 * Wo + 50 <= 240;                     // is there room for the insert or tray too?
if (!beside && (Include_tray || Include_insert)) echo("The insert or tray does not fit beside the case: choose it under Make and print it on its own.");
base_y0 = nl > 0 ? yl - kr : -Do / 2;            // how far base and lid reach
base_y1 = nh > 0 ? yh + kr : Do / 2;
module everything() {
    translate([0, room / 2 - base_y0, 0]) base_set();
    // Turned over, the lid's front faces the other way.
    translate([0, -room / 2 + base_y0, 0]) lid_set();
    // Latches and pins down the right-hand side.
    for (i = [0 : 1 : nl - 1]) translate([Wo / 2 + 20, 20 + i * 35, 0]) color(Latch_color) print_latch();
    if (pins) translate([Wo / 2 + 20, -30, 0]) color(Latch_color) rotate(90) print_pins();
    if (use_insert && beside) translate([-Wo - 10, 0, 0]) color(Inside_color) print_insert();
    if (Include_tray && beside) translate([-Wo - 10, 0, 0]) color(Inside_color) print_tray();
}
if (Part == "assembly") assembly();
else if (Part == "base") base_set();
else if (Part == "lid") lid_set();
else if (Part == "latch" && nl > 0) color(Latch_color) print_latch();
else if (Part == "insert" && Include_insert && !Include_tray) color(Inside_color) print_insert();
else if (Part == "tray" && Include_tray) color(Inside_color) print_tray();
else if (Part == "pins" && pins) color(Latch_color) print_pins();
else if (Part == "text" && (any_inlay || side_inlay)) color(Inlay_color) { if (any_inlay) print_text(); else base_inlay_part(); }
else everything();
