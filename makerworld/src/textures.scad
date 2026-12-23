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
//@TREADS@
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
