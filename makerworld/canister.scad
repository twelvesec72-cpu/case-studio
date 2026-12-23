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

// ------------------------------------------------------------- lettering ---
// Letter widths, bottoms and tops in thousandths of an em, for Liberation Sans.
// Measuring text is still an experimental OpenSCAD feature, so it is done here.
KEYS = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~¡¢£¤¥¦§¨©ª«¬®¯°±²³´µ¶·¸¹º»¼½¾¿ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏÐÑÒÓÔÕÖ×ØÙÚÛÜÝÞßàáâãäåæçèéêëìíîïðñòóôõö÷øùúûüýþÿ";
BOLD = [[278,0,0],[333,0,688],[474,438,688],[556,0,681],[556,-74,742],[889,-8,696],[722,-10,692],[238,438,688],[333,-208,725],[333,-208,725],[389,316,688],[584,79,586],[278,-155,149],[333,200,319],[278,0,149],[278,-20,725],[556,-10,698],[556,0,688],[556,0,698],[556,-11,698],[556,0,688],[556,-10,688],[556,-10,698],[556,0,688],[556,-10,698],[556,-10,698],[333,0,505],[333,-155,505],[584,61,600],[584,142,520],[584,61,600],[611,0,698],[975,-158,710],[722,0,688],[722,0,688],[722,-10,698],[722,0,688],[667,0,688],[611,0,688],[778,-10,698],[722,0,688],[278,0,688],[556,-10,688],[722,0,688],[611,0,688],[833,0,688],[722,0,688],[778,-10,698],[667,0,688],[778,-197,698],[722,0,688],[667,-10,698],[611,0,688],[722,-10,688],[667,0,688],[944,0,688],[667,0,688],[667,0,688],[611,0,688],[333,-208,725],[278,-20,725],[333,-208,725],[584,251,688],[556,-122,-84],[333,578,733],[556,-10,538],[611,-10,725],[556,-10,538],[611,-10,725],[556,-10,538],[333,0,725],[611,-212,539],[611,0,725],[278,0,725],[278,-208,725],[556,0,725],[278,0,725],[889,0,539],[611,0,539],[611,-10,538],[611,-208,540],[611,-208,539],[389,0,539],[556,-10,539],[333,-9,652],[611,-10,528],[556,0,528],[778,0,528],[556,0,528],[556,-208,528],[500,0,528],[389,-208,725],[280,-222,725],[389,-208,725],[584,252,410],[333,-160,528],[556,-15,688],[556,0,698],[556,83,584],[556,0,688],[280,-222,710],[556,-112,697],[333,585,692],[737,-8,698],[370,354,693],[556,69,459],[584,69,387],[737,-8,698],[552,709,755],[400,388,696],[549,0,620],[333,339,696],[333,334,696],[333,578,733],[576,-208,528],[556,-129,688],[333,259,408],[333,-208,0],[333,339,690],[365,354,693],[556,69,459],[834,0,690],[834,0,690],[834,0,696],[611,-170,528],[722,0,886],[722,0,886],[722,0,896],[722,0,890],[722,0,854],[722,0,882],[1000,0,688],[722,-208,698],[667,0,886],[667,0,886],[667,0,896],[667,0,854],[278,0,886],[278,0,886],[278,0,896],[278,0,854],[722,0,688],[722,0,890],[778,-10,886],[778,-10,886],[778,-10,896],[778,-10,890],[778,-10,854],[584,82,583],[778,-36,719],[722,-10,886],[722,-10,886],[722,-10,896],[722,-10,854],[667,0,886],[667,0,688],[611,-10,725],[556,-10,733],[556,-10,733],[556,-10,747],[556,-10,721],[556,-10,692],[556,-10,823],[889,-10,538],[556,-208,538],[556,-10,733],[556,-10,733],[556,-10,747],[556,-10,692],[278,0,733],[278,0,733],[278,0,747],[278,0,692],[611,-9,734],[611,0,721],[611,-10,733],[611,-10,733],[611,-10,747],[611,-10,721],[611,-10,692],[549,83,583],[611,-27,553],[611,-10,733],[611,-10,733],[611,-10,747],[611,-10,692],[556,-208,733],[611,-208,725],[556,-208,692]];
REGULAR = [[278,0,0],[278,0,688],[355,472,688],[556,0,684],[556,-69,740],[889,-6,694],[667,-10,692],[191,472,688],[333,-207,725],[333,-207,725],[389,337,688],[584,88,577],[278,-128,107],[333,227,305],[278,0,107],[278,-10,725],[556,-10,698],[556,0,688],[556,0,698],[556,-10,698],[556,0,688],[556,-10,688],[556,-10,698],[556,0,688],[556,-10,698],[556,-10,698],[278,0,528],[278,-128,528],[584,75,583],[584,168,490],[584,75,583],[556,0,698],[1015,-138,725],[667,0,688],[667,0,688],[722,-10,698],[722,0,688],[667,0,688],[611,0,688],[778,-10,698],[722,0,688],[278,0,688],[500,-10,688],[667,0,688],[556,0,688],[833,0,688],[722,0,688],[778,-10,698],[667,0,688],[778,-189,698],[722,0,688],[667,-10,698],[611,0,688],[722,-10,688],[667,0,688],[944,0,688],[667,0,688],[667,0,688],[611,0,688],[278,-208,725],[278,-10,725],[278,-208,725],[469,329,688],[556,-199,-135],[333,586,736],[556,-10,538],[556,-10,725],[500,-10,538],[556,-10,725],[556,-10,538],[278,0,724],[556,-208,537],[556,0,725],[222,0,725],[222,-208,725],[500,0,725],[222,0,725],[833,0,538],[556,0,538],[556,-10,538],[556,-208,538],[556,-208,538],[333,0,538],[500,-10,537],[278,-8,646],[556,-10,528],[500,0,528],[722,0,528],[500,0,528],[500,-208,528],[500,0,528],[334,-208,725],[260,-212,725],[334,-208,725],[584,270,394],[333,-160,528],[556,-15,688],[556,0,698],[556,110,556],[556,0,688],[260,-212,725],[556,-84,725],[333,595,685],[737,-8,698],[370,318,699],[556,69,459],[584,88,368],[737,-8,698],[552,709,755],[400,420,698],[549,0,595],[333,275,694],[333,269,694],[333,586,736],[576,-208,528],[537,-129,688],[333,218,325],[333,-212,0],[333,275,688],[365,318,699],[556,69,459],[834,0,688],[834,0,688],[834,0,694],[611,-170,528],[667,0,867],[667,0,867],[667,0,874],[667,0,878],[667,0,837],[667,0,873],[1000,0,688],[722,-212,698],[667,0,867],[667,0,867],[667,0,874],[667,0,837],[278,0,867],[278,0,867],[278,0,874],[278,0,837],[722,0,688],[722,0,878],[778,-10,867],[778,-10,867],[778,-10,874],[778,-10,878],[778,-10,837],[584,110,556],[778,-26,716],[722,-10,867],[722,-10,867],[722,-10,874],[722,-10,837],[667,0,867],[667,0,688],[611,-10,725],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,717],[556,-10,685],[556,-10,806],[889,-10,538],[500,-212,538],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,685],[278,0,736],[278,0,736],[278,0,728],[278,0,685],[556,-10,739],[556,0,717],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,717],[556,-10,685],[549,109,557],[611,-19,545],[556,-10,736],[556,-10,736],[556,-10,728],[556,-10,685],[500,-208,736],[556,-208,725],[500,-208,685]];
text_font = Font == "Sans" ? "Liberation Sans" : "Liberation Sans:style=Bold";
function glyph(c) = let(i = search(c, KEYS)) len(i) > 0 ? (Font == "Sans" ? REGULAR : BOLD)[i[0]] : [700, 0, 730];
function sum(v, i = 0) = i >= len(v) ? 0 : v[i] + sum(v, i + 1);
// Left edge of every letter, and of the end, for text of size s.
function steps(t, s) = let(k = s / 720, w = [for (c = t) glyph(c)[0] * k]) [for (i = 0, x = 0; i <= len(t); x = x + (i < len(t) ? w[i] : 0), i = i + 1) x];
function text_wide(t, s) = len(t) == 0 ? 0 : steps(t, s)[len(t)];
function text_low(t, s) = len(t) == 0 ? 0 : min([for (c = t) glyph(c)[1]]) * s / 720;
function text_high(t, s) = len(t) == 0 ? 0 : max([for (c = t) glyph(c)[2]]) * s / 720 - text_low(t, s);
// Text about the origin, by its own box.
module words(t, s) translate([0, -text_low(t, s) - text_high(t, s) / 2]) text(t, size = s, font = text_font, halign = "center", $fn = 24);

// -------------------------------------------------------------- textures ---
// A texture is a list of flat polygons over W x H, centred on the origin. They
// are cut in steps that narrow with depth, which is a 45 degree slope in print.
// With `rnd`, it repeats a whole number of times across W so its ends meet.
pg = 1.2;                               // land left between cells
tri_s = 1.5 * ps + sqrt(3) * pg;
tri_h = tri_s * sqrt(3) / 2;
tri_r = 2 * (tri_h / 3 - pg / 2);
bar_b = 3 * (ps / 2 + pg);
tread_a = 0.55 * ps;
tread_p = (tread_a + 0.5 + 0.21 * ps + 2 * TEX_D + pg) / sqrt(2);
topo_w = 0.3 + 0.16 * ps;
raised = Texture == "tread plate";      // the polygons stay, the rest is cut
// How far each polygon grows (or shrinks) before it is cut, on a face H high.
function tire_half(H) = let(n = max(1, round(H / (4.5 * ps)))) H / n * (n > 1 ? 0.44 : 0.5);
function tex_grow(H) = Texture == "voronoi" ? -pg / 2 : Texture == "tire tracks" ? -max(0.3, 0.066 * tire_half(H)) : Texture == "topographic" ? topo_w / 2 : 0;

function ngon(r, n, a = 0) = [for (i = [0 : n - 1]) r * [cos(a + 360 * i / n), sin(a + 360 * i / n)]];
function at(P, u, v) = [for (p = P) [p[0] + u, p[1] + v]];
function turn2(P, a) = [for (p = P) [p[0] * cos(a) - p[1] * sin(a), p[0] * sin(a) + p[1] * cos(a)]];
function clip(P, n, d) = [for (i = [0 : 1 : len(P) - 1])
    let(a = P[i], b = P[(i + 1) % len(P)], da = a * n - d, db = b * n - d)
    each concat(da <= 0 ? [a] : [], da * db < 0 ? [a + (b - a) * da / (da - db)] : [])];
function clip_all(P, c, i = 0) = i >= len(c) ? P : clip_all(clip(P, c[i][0], c[i][1]), c, i + 1);
function lozenge() = let(w = 0.21 * ps) [
    for (t = [-60 : 30 : 60]) [tread_a + 0.5 * cos(t), 0.5 * sin(t)], for (t = [70 : 10 : 110]) w * [cos(t), sin(t)],
    for (t = [120 : 30 : 240]) [0.5 * cos(t) - tread_a, 0.5 * sin(t)], for (t = [250 : 10 : 290]) w * [cos(t), sin(t)]];

// Columns: whole repeats when round, else only cells that fit whole.
function cols(W, per, ex, rnd) = rnd ? let(n = max(3, round(W / per))) [for (i = [-1 : n]) (i - n / 2) * W / n]
    : let(n = floor((W - 2 * ex) / per) + 1) n < 1 ? [] : [for (i = [0 : n - 1]) (i - (n - 1) / 2) * per];
// Rows `q` apart with one through the middle, every other one shifted by half a repeat.
function stagger(P, per, q, ex, ey, W, H, rnd) =
    let(m = 2 * floor((H / 2 - ey) / q) + 1) m < 1 ? [] :
    [for (j = [0 : m - 1], u = cols(W, per, ex + (rnd ? 0 : per / 4), rnd))
        let(step = rnd ? W / max(3, round(W / per)) : per) at(P, u + (rnd ? (j % 2) / 2 : (j % 2) / 2 - 0.25) * step, (j - (m - 1) / 2) * q)];

function ribs(W, H, rnd) = let(n = 1, l = (H + pg) / n - pg - ps)
    [for (u = cols(W, ps + pg, ps / 2, rnd), j = [0 : n - 1]) let(v = (j - (n - 1) / 2) * (H + pg) / n)
        concat([for (a = [0 : 30 : 180]) [u + ps / 2 * cos(a), v + max(0, l) / 2 + ps / 2 * sin(a)]],
               [for (a = [180 : 30 : 360]) [u + ps / 2 * cos(a), v - max(0, l) / 2 + ps / 2 * sin(a)]])];
function triangles(W, H, rnd) = let(m = floor((H + pg) / tri_h))
    m < 1 ? [] : [for (j = [0 : m - 1], u = cols(W, tri_s, tri_s, rnd), k = [0, 1])
        let(up = (j + k) % 2 == 0) at(ngon(tri_r, 3, up ? 90 : -90), u + k * tri_s / 2, (j - (m - 1) / 2) * tri_h + (up ? -1 : 1) * tri_h / 6)];
function basket(W, H, rnd) = let(m = floor((H + pg) / bar_b), l = bar_b - pg, w = ps / 2)
    m < 1 ? [] : [for (j = [0 : m - 1], u = cols(W, 2 * bar_b, 1.5 * bar_b - pg / 2, rnd), k = [0, 1], i = [-1 : 1])
        let(flat = (j + k) % 2 == 0, s = [[-l, -w], [l, -w], [l, w], [-l, w]] / 2)
        at(flat ? at(s, 0, i * (w + pg)) : at(turn2(s, 90), i * (w + pg), 0), u + (k - (rnd ? 0 : 0.5)) * bar_b, (j - (m - 1) / 2) * bar_b)];
function tread_plate(W, H, rnd) = let(e = (tread_a + 0.5) / sqrt(2) + TEX_D + 0.6, m = floor((H - 2 * e) / tread_p) + 1)
    m < 1 ? [] : [for (j = [0 : m - 1], u = cols(W, 2 * tread_p, e + (rnd ? 0 : tread_p / 2), rnd))
        at(turn2(lozenge(), j % 2 == 0 ? 45 : -45), u + (j % 2 - (rnd ? 0 : 0.5)) * tread_p, (j - (m - 1) / 2) * tread_p)];
function chevron(W, H, rnd) =
    let(n = max(3, ceil(W / (2.5 * ps)) + (rnd ? 0 : 1)), z = rnd ? W / (2 * max(3, round(W / (2.5 * ps)))) : 1.25 * ps, h = 0.45 * ps / sqrt(2),
        pitch = (0.45 * ps + pg) * sqrt(2), m = ceil((H + 1.25 * ps) / pitch / 2) + 1)
    [for (j = [-m : m], i = [-n - 1 : n]) let(s = i % 2 == 0 ? 1 : -1, v = j * pitch, a = 0.625 * ps)
        [[i * z, v - s * a - h], [(i + 1) * z, v + s * a - h], [(i + 1) * z, v + s * a + h], [i * z, v - s * a + h]]];

// Seeds on a staggered grid, each shifted at random; a cell is what is nearest.
function voronoi(W, H, rnd, id) =
    let(p = 1.6 * ps, n = max(4, round(W / p)), m = ceil(H / p / 0.87) + 5, r = rands(-0.32, 0.32, 2 * n * m, Pattern_seed * 31 + id),
        s = function(i, j) let(k = ((i % n) + n) % n + n * j) [(i - n / 2 + (j % 2) / 2 + r[2 * k]) * W / n, (j - (m - 1) / 2 + r[2 * k + 1]) * p * 0.87])
    [for (j = [2 : m - 3], i = [rnd ? -2 : 0 : rnd ? n + 1 : n - 1])
        let(c = s(i, j), near = [for (a = [-2 : 2], b = [-2 : 2]) if (a != 0 || b != 0) let(q = s(i + a, j + b)) [q - c, (q * q - c * c) / 2]],
            P = clip_all(concat([for (x = [[-1, -1], [1, -1], [1, 1], [-1, 1]]) c + 2 * p * x]), concat(near,
                [[[0, 1], H / 2], [[0, -1], H / 2]], rnd ? [] : [[[1, 0], W / 2], [[-1, 0], W / 2]])))
        if (len(P) > 2) P];

// Contour lines of a random smooth landscape, as thin strips.
function topographic(W, H, rnd, id) =
    let(r = rands(0, 1, 18, Pattern_seed * 131 + id * 17), step = 1.7 * (topo_w + pg),
        wave = [for (i = [0 : 5]) let(a = 30 * (i + r[3 * i]), l = ps * (6 + 7 * r[3 * i + 1]), k = cos(a) / l)
            [360 * (rnd ? round(k * W) / W : k), 360 * sin(a) / l, 360 * r[3 * i + 2], l / (2 * PI * sqrt(3)) / step]],
        st = max(ps / 3, W / 160, H / 100), nu = ceil(W / st), nv = ceil(H / st), du = W / nu, dv = H / nv,
        f = [for (j = [0 : nv]) [for (i = [0 : nu]) let(u = i * du - W / 2, v = j * dv - H / 2)
            sum([for (q = wave) q[3] * sin(q[0] * u + q[1] * v + q[2])])]])
    [for (j = [0 : nv - 1], i = [0 : nu - 1])
        let(c = [f[j][i], f[j][i + 1], f[j + 1][i + 1], f[j + 1][i]], q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]])
        for (l = [ceil(min(c)) : 1 : floor(max(c))])
            let(x = [for (k = [0 : 3]) let(k1 = (k + 1) % 4) if ((c[k] < l) != (c[k1] < l))
                let(p = q[k] + (q[k1] - q[k]) * (l - c[k]) / (c[k1] - c[k])) [p[0] * du - W / 2, p[1] * dv - H / 2]])
            for (m = [0 : 2 : len(x) - 2]) let(a = x[m], b = x[m + 1], d = norm(b - a))
                if (d > 0.01) let(t = (b - a) / d * 0.03, n = [-t[1], t[0]]) [a - t - n, b + t - n, b + t + n, a - t + n]];

// Tyre treads. Each is one half of the tyre over one repeat: [name, repeat
// length, lean, lugs], in half-widths, corners as [along, across]. The other
// half is its mirror image, half a repeat further on.
treads = [
    ["mud terrain", 1.25, 0.45, [
        [[0, 0], [0, -0.14], [0.5, -0.14], [0.5, 0], [0.5, 0.27], [0.3, 0.27], [0.3, 0.82], [0.2, 0.92], [0, 0.92]],
        [[0.5, 0.14], [1, 0.14], [1, 0.62], [0.3, 0.62], [0.3, 0.27], [0.5, 0.27]],
        [[0.36, 0.62], [0.94, 0.62], [0.94, 0.9], [0.84, 1], [0.46, 1], [0.36, 0.9]]]],
    ["rock crawler", 1.35, 0.12, [
        [[0, 0], [0.04, -0.16], [0.46, -0.16], [0.5, 0], [0.5, 0.2], [0.3, 0.36], [0, 0.26]],
        [[0.52, 0.3], [0.64, 0.16], [0.9, 0.16], [1, 0.3], [0.98, 0.52], [0.78, 0.6], [0.54, 0.54]],
        [[0, 0.3], [0.3, 0.4], [0.5, 0.26], [0.5, 0.56], [0.42, 0.7], [0.42, 1], [0.08, 1], [-0.04, 0.86]],
        [[0.48, 0.68], [0.56, 0.57], [0.78, 0.63], [0.95, 0.57], [0.92, 0.94], [0.5, 0.94]]]],
    ["tractor", 1, 0.8, [
        [[0, 0], [0, -0.16], [0.5, -0.16], [0.5, 0], [0.5, 0.16], [0.6, 0.3], [0.6, 0.84], [0.42, 1], [0, 1]]]],
    ["all terrain", 1, 0.75, [
        [[0, 0], [0, -0.15], [0.5, -0.15], [0.5, 0], [0.5, 0.36], [0, 0.36]],
        [[0.5, 0.15], [1, 0.15], [1, 0.62], [0.5, 0.62]],
        [[0, 0.36], [0.5, 0.36], [0.5, 0.88], [0, 0.88]],
        [[0.5, 0.62], [1, 0.62], [1, 0.9], [0.9, 1], [0.5, 1]]]],
    ["sawtooth", 1.05, 0, [
        [[0, -0.17], [0.5, -0.17], [0.5, 0.17], [0.66, 0.29], [0.5, 0.41], [0, 0.41]],
        for (x = [0, 0.5])
            [[x, 0.42], [x + 0.48, 0.42], [x + 0.6, 0.6], [x + 0.46, 0.8], [x + 0.56, 1],
             [x + 0.08, 1], [x - 0.02, 0.8], [x + 0.12, 0.6]]]],
    ["rally", 1, 0, [
        for (x = [0, 0.5]) each [
            [[x, 0], [x + 0.48, 0], [x + 0.68, 0.27], [x + 0.48, 0.54], [x, 0.54], [x + 0.2, 0.27]],
            [[x, 0.56], [x + 0.48, 0.56], [x + 0.42, 1], [x - 0.06, 1]]]]]];
function tire(W, H, rnd) =
    let(t = treads[search([Tire_tread], treads)[0]], n = max(1, round(H / (4.5 * ps))), lane = H / n, half = n > 1 ? 0.44 * lane : lane / 2,
        k = max(rnd ? 3 : 1, round(W / (t[1] * half))), rep = rnd ? W / k : t[1] * half, m = ceil(W / rep / 2) + 2)
    [for (g = t[3], y = [0 : n - 1], i = [-m : m], s = [0, 1])
        [for (c = g) [(c[0] + i + s / 2) * rep - t[2] * abs(c[1]) * half, (s == 0 ? 1 : -1) * c[1] * half + (y - (n - 1) / 2) * lane]]];

function texture(W, H, rnd, id) = H < ps + 0.5 || (Texture == "tire tracks" && H < 9) ? [] :
    Texture == "honeycomb" ? stagger(ngon(ps / sqrt(3), 6), (ps + pg) * sqrt(3), (ps + pg) / 2, ps / sqrt(3), ps / 2, W, H, rnd) :
    Texture == "diamond" ? let(q = ps / 2 + pg / sqrt(2)) stagger(ngon(ps / 2, 4), 2 * q, q, ps / 2, ps / 2, W, H, rnd) :
    Texture == "dots" ? stagger(ngon(ps / 2, 20), (ps + pg) * sqrt(3), (ps + pg) / 2, ps / 2, ps / 2, W, H, rnd) :
    Texture == "ribs" ? ribs(W, H, rnd) :
    Texture == "triangles" ? triangles(W, H, rnd) :
    Texture == "basket weave" ? basket(W, H, rnd) :
    Texture == "chevron" ? chevron(W, H, rnd) :
    Texture == "tread plate" ? tread_plate(W, H, rnd) :
    Texture == "tire tracks" ? tire(W, H, rnd) :
    Texture == "voronoi" ? voronoi(W, H, rnd, id) :
    Texture == "topographic" ? topographic(W, H, rnd, id) : [];

TEX_STEPS = 4;
joined = Texture == "chevron" || Texture == "topographic";   // pieces of one long line
module grown(T, by) if (joined) offset(delta = by) for (p = T) polygon(p); else for (p = T) offset(delta = by) polygon(p);
// How far step k has narrowed, taken at its middle: 45 degree sides for most,
// round bottoms for dots and ribs, a point for triangles, upright for map lines.
cap_r = (ps * ps / 4 + TEX_D * TEX_D) / (2 * TEX_D);
function tex_in(k) = let(t = (k + 0.5) / TEX_STEPS, z = TEX_D * t)
    Texture == "dots" || Texture == "ribs" ? ps / 2 - sqrt(cap_r * cap_r - pow(cap_r - TEX_D + z, 2))
    : Texture == "triangles" ? t * tri_r / 2 : Texture == "topographic" ? 0
    : Texture == "basket weave" ? t * min(TEX_D, (ps / 2 - 0.5) / 2) : Texture == "chevron" ? t * min(TEX_D, (0.45 * ps - 0.5) / 2) : z;
// Cuts polygons T into z = 0 downwards, inside the shape given as a child. H is
// the height of the face.
module tex_cut(T, H, u = 0) for (k = [0 : TEX_STEPS - 1]) {
    in = tex_in(k);
    translate([0, 0, -TEX_D * (k + 1) / TEX_STEPS]) linear_extrude(TEX_D * (k + 1) / TEX_STEPS + 0.4)
        if (raised) difference() { children(); translate([-u, 0]) grown(T, in); }
        else intersection() { children(); translate([-u, 0]) grown(T, tex_grow(H) - in); }
}
// A flat panel, W x H.
module tex_panel(W, H, id) { T = texture(W, H, false, id); if (len(T) > 0) tex_cut(T, H) square([W, H], center = true); }
// Round a cylinder of radius r, from z0 to z1, as many narrow flat strips.
module tex_wrap(r, z0, z1, id) {
    W = 2 * PI * r; H = z1 - z0;
    T = texture(W, H, true, id);
    N = 8 * ceil(W / 2.6 / 8);
    w = 2 * r * tan(180 / N) + 0.02;
    ends = [for (p = T) let(u = [for (q = p) q[0]]) [min(u), max(u)]];
    if (len(T) > 0) for (i = [0 : N - 1]) {
        u = W * ((i + 0.5) / N - 0.5);
        near = [for (k = [0 : len(T) - 1]) if (ends[k][1] > u - w / 2 - ps && ends[k][0] < u + w / 2 + ps) T[k]];
        rotate(360 * (i + 0.5) / N) translate([r, 0, (z0 + z1) / 2]) rotate([90, 0, 90])
            if (raised || len(near) > 0) tex_cut(near, H, u) square([w, H], center = true);
    }
}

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
