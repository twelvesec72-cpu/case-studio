"""Checks the Rust model against hinged_case.scad, part by part.

    python tests/compare.py            every setup (needs OpenSCAD)
    python tests/compare.py 0/4        the first quarter of them

Each part must match OpenSCAD's in volume (0.1%), in size (0.02 mm) and in shape
(the two solids' difference under 0.1% of the volume), and its STL must be closed.
OpenSCAD's parts are cached in the temp folder, keyed by the .scad and settings.
"""
import hashlib, json, os, re, struct, subprocess, sys, tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
SCAD = os.path.join(HERE, "..", "..", "hinged_case.scad")
RENDER = os.environ.get("RENDER", os.path.join(HERE, "..", "target", "release", "render.exe"))
OPENSCAD = os.environ.get("OPENSCAD", r"C:\Program Files\OpenSCAD (Nightly)\openscad.com")
CACHE = os.path.join(tempfile.gettempdir(), "case-studio-compare")
os.makedirs(CACHE, exist_ok=True)
TEX = ["none", "grooves", "honeycomb", "diamond", "dots", "ribs", "triangles", "basket weave", "chevron",
       "tread plate", "tire tracks", "voronoi", "topographic"]
S = dict(Inner_width=80, Inner_depth=55, Inner_height=40)
L = dict(Inner_width=170, Inner_depth=110, Inner_height=60)
XL = dict(Inner_width=220, Inner_depth=160, Inner_height=80)
PRESS = dict(Lid_style="press-fit")
MIX = [["rect", -30, 8, 40, 30, 15, 3], ["circle", 32, 0, 30, 0, 10, 0], ["rect", -25, -25, 20, 6, 60, 0]]


def cases():
    out = [("default", {})]
    for t in TEX:
        out += [(t, dict(Texture=t)), (t + " press", dict(Texture=t, **PRESS)), (t + " small", dict(Texture=t, Pattern_size=4, **S)),
                (t + " big", dict(Texture=t, Pattern_size=12, Pattern_gap=2, Pattern_depth=1.2, Lid_top_thickness=2.6, **L)),
                (t + " plain sides", dict(Texture=t, Pattern_bevel=False, Texture_back="on", Corner_radius=14))]
    for t in ["mud terrain", "rock crawler", "tractor", "all terrain", "sawtooth", "rally"]:
        out += [("tire " + t, dict(Texture="tire tracks", Tire_tread=t)), ("tire big " + t, dict(Texture="tire tracks", Tire_tread=t, Pattern_size=10, **XL))]
    for t in ["voronoi", "topographic"]:
        out += [("%s %d" % (t, n), dict(Texture=t, Pattern_seed=n, **(PRESS if n % 2 else L))) for n in (2, 7, 42, 99)]
    for f in ["lid top", "front", "back", "left end", "right end"]:
        for st in ["embossed", "engraved", "inlay"]:
            out.append(("text %s %s" % (f, st), dict(Lid_text="Field Kit 7", Text_face=f, Text_style=st, Texture="none" if st == "inlay" else "honeycomb")))
    for i, (f, p) in enumerate([("Sans", "front left"), ("Serif Bold", "front right"), ("Mono Bold", "back left"), ("Sans Bold", "back right")]):
        out.append(("font " + f, dict(Lid_text=["AVATAR To", "Wave & 50%", "g(j)Q @#", "fi \u00e9\u00fc\u00df"][i], Text_font=f, Text_position=p, Text_size=8 + 3 * i, Text_rotation=[0, 90, -35, 180][i])))
    out += [("text shrinks", dict(Lid_text="A very long label to shrink", Text_size=30, Text_style="engraved"))]
    N = dict(Texture="none")
    out += [("small", {**S, **N}), ("large", {**L, **N}), ("xl", {**XL, **N}), ("press plain", {**PRESS, **N}),
            ("no latch", dict(Include_latch=False, **N)), ("latches 2", dict(Latch_count=2, Printed_pins=True, **N, **L)),
            ("hinges 3", dict(Hinge_count=3, Hinge_screw_length=20, Printed_pins=True, **N, **L)), ("pins", dict(Printed_pins=True, **N)),
            ("pins loose", dict(Printed_pins=True, Pin_clearance=0.5, Hinge_screw_length=20, Latch_screw_length=20, **N)),
            ("sharp", dict(Knuckle_rounding=0, Latch_rounding=0, Edge_chamfer=0, **N)), ("very round", dict(Knuckle_rounding=1.5, Latch_rounding=1.2, Corner_radius=20, **N)),
            ("square", dict(Corner_radius=1, **N)), ("thick", dict(Wall=4, Floor_thickness=3, Lid_top_thickness=3, Edge_chamfer=2, Lip_height=5, Lip_thickness=2.2, **N)),
            ("fine", dict(Resolution=96, **N)), ("coarse", dict(Resolution=24, **N)), ("firm latch", dict(Latch_drop=14, Latch_preload=0.5, Latch_snap=0.35, **N)),
            ("firm bead", dict(Snap_bead=0.5, Lip_height=4, **PRESS, **N)), ("knuckles", dict(Knuckle_radius=5.5, Joint_gap=0.6, Swing_gap=0.8, Inner_height=60, Lid_height=24, **N))]
    I = dict(Include_insert=True, **N)
    out += [("insert", I), ("insert mix", dict(Pockets=MIX, **I)), ("insert low", dict(Pockets=MIX, Insert_height=12, Insert_finger_notches=False, **I)),
            ("insert plain", dict(Pockets=[], **I)), ("insert press", dict(Pockets=MIX, **I, **PRESS)),
            ("dividers", dict(Dividers_x=3, Dividers_y=2, **N)), ("dividers low", dict(Dividers_x=5, Divider_height=15, Divider_thickness=1, **N))]
    T = dict(Include_tray=True, **N)
    out += [("tray", T), ("tray singles", dict(Tray_merges=[], **T)), ("tray L", dict(Tray_merges=[[0, 0, 1, 3, 1, 0, 2, 1]], **T)),
            ("tray T", dict(Tray_columns=5, Tray_rows=4, Tray_merges=[[0, 3, 3, 1, 1, 1, 1, 2], [3, 0, 2, 2]], **T)),
            ("tray ring", dict(Tray_columns=5, Tray_rows=5, Tray_merges=[[0, 0, 5, 1, 0, 4, 5, 1, 0, 1, 1, 3, 4, 1, 1, 3]], **T, **L)),
            ("tray trimmed", dict(Tray_columns=2, Tray_rows=2, Tray_merges=[[1, 0, 3, 5], [4, 4, 1, 1]], **T)),
            ("tray round", dict(Corner_radius=18, Tray_columns=6, Tray_rows=4, Tray_wall=2, Tray_floor=2, **T))]
    # Designs that cannot work: the message must be the same.
    out += [("bad " + str(i), c) for i, c in enumerate([
        dict(Inner_height=20), dict(Inner_height=32, Latch_drop=20), dict(Lid_height=14, Knuckle_radius=6), dict(Inner_width=40, Hinge_count=2),
        dict(Latch_screw_length=16), dict(Include_tray=True, Tray_columns=10, Tray_rows=10, Inner_width=50), dict(Include_tray=True, Inner_height=24, Lid_style="press-fit"),
        dict(Pattern_depth=1.5), dict(Pattern_depth=1.2, Wall=3), dict(Text_depth=1.6, Lid_text="A"), dict(Text_depth=1.4, Lid_text="A", Text_face="front", Texture="none"),
        dict(Lid_text="There is far too much text on this", Text_face="left end", Texture="none", Inner_depth=45), dict(Lid_style="press-fit", Lip_height=2, Snap_bead=0.6),
        dict(Pattern_size=3, Pattern_depth=1.1, Wall=3, Lid_top_thickness=3), dict(Texture="diamond", Pattern_size=3, Pattern_depth=1.1, Wall=3, Lid_top_thickness=3)])]
    return out


def lit(v):
    return json.dumps(v)


def scad(values, part):
    args = [x for k, v in values.items() for x in ("-D", "%s=%s" % (k, lit(v)))] + ["-D", 'Part="%s"' % part]
    with open(SCAD, "rb") as fh:
        key = hashlib.sha1(fh.read() + "|".join(args).encode()).hexdigest()[:20]
    stl, log = os.path.join(CACHE, key + ".stl"), os.path.join(CACHE, key + ".log")
    if not os.path.exists(log):
        r = subprocess.run([OPENSCAD, "-o", stl, "--export-format", "binstl"] + args + [SCAD], capture_output=True, text=True, encoding="utf-8", errors="replace")
        with open(log, "w", encoding="utf-8") as fh:
            fh.write(r.stdout + r.stderr)
    with open(log, encoding="utf-8") as fh:
        text = fh.read()
    err = re.search(r'failed: "(.*)" in file', text)
    info = {k.strip().lower(): v.strip() for k, _, v in (m.partition("  ") for m in re.findall(r'ECHO: "(.*)"', text))}
    return stl, err and err.group(1), info


def closed(path):
    """Edges used once each way, and no triangle without area."""
    b = open(path, "rb").read()
    n, = struct.unpack_from("<I", b, 80)
    edges, flat = Counter(), 0
    for i in range(n):
        o = 84 + 50 * i + 12
        t = [b[o + 12 * k:o + 12 * k + 12] for k in range(3)]
        flat += len(set(t)) < 3
        for k in range(3):
            edges[(t[k], t[(k + 1) % 3])] += 1
    return sum(1 for (p, q), c in edges.items() if edges[(q, p)] != c), flat


def box(path):
    b = open(path, "rb").read()
    n, = struct.unpack_from("<I", b, 80)
    pts = [struct.unpack_from("<3f", b, 84 + 50 * i + 12 + 12 * k) for i in range(n) for k in range(3)]
    return [min(p[a] for p in pts) for a in range(3)] + [max(p[a] for p in pts) for a in range(3)]


def main():
    todo = cases()
    if len(sys.argv) > 1:
        if "/" in sys.argv[1]:
            k, n = map(int, sys.argv[1].split("/"))
            todo = todo[k::n]
        else:
            todo = [c for c in todo if sys.argv[1] in c[0]]
    tmp = tempfile.mkdtemp(prefix="cs-")
    first = []
    for name, v in todo:
        first.append({"values": v, "parts": {}})
    path = os.path.join(tmp, "jobs.json")
    json.dump(first, open(path, "w"))
    has = [json.loads(l) for l in subprocess.run([RENDER, path], capture_output=True, text=True, encoding="utf-8").stdout.splitlines()]
    with ThreadPoolExecutor(3) as pool:
        refs = list(pool.map(lambda j: scad(*j), [(v, p) for (n, v), h in zip(todo, has) for p in (h["has"] if not h["error"] else ["base"])]))
    refs = iter(refs)
    jobs, bad, checked = [], 0, 0
    for i, ((name, v), h) in enumerate(zip(todo, has)):
        got = {p: next(refs) for p in (h["has"] if not h["error"] else ["base"])}
        err, info = got["base"][1], got["base"][2]
        if (h["error"] or None) != err:
            bad += 1
            print("MESSAGE %-22s openscad: %s | rust: %s" % (name, err, h["error"]))
        if not err:
            for k, x in h["info"].items():
                if x != info.get(k, ""):
                    bad += 1
                    print("INFO    %-22s %s: openscad %r rust %r" % (name, k, info.get(k), x))
        checked += bool(err)
        jobs.append({"values": v, "parts": {} if err or h["error"] else {p: os.path.join(tmp, "%d_%s.stl" % (i, p)) for p in got},
                     "against": {p: g[0] for p, g in got.items()}})
    json.dump(jobs, open(path, "w"))
    res = subprocess.run([RENDER, path], capture_output=True, text=True, encoding="utf-8")
    slow, parts, worst = 0, 0, 0
    for (name, _), job, line in zip(todo, jobs, res.stdout.splitlines()):
        r = json.loads(line)
        slow = max(slow, sum(p["ms"] for p in r["parts"].values()))
        for p, m in r["parts"].items():
            parts += 1
            why = []
            if m["status"]: why.append(m["status"])
            if not m["tris"]:
                print("EMPTY   ", name, p); bad += 1; continue
            if isinstance(m["differ"], str): why.append(m["differ"])
            else:
                rel = m["differ"] / m["other"]
                worst = max(worst, rel)
                if rel > 1e-3: why.append("shape differs by %.3f%% (%.2f mm3)" % (100 * rel, m["differ"]))
                if abs(m["volume"] / m["other"] - 1) > 1e-3: why.append("volume %.2f, openscad %.2f" % (m["volume"], m["other"]))
            off = max(abs(a - b) for a, b in zip(box(job["parts"][p]), box(job["against"][p])))
            if off > 0.02: why.append("size off by %.3f mm" % off)
            open_edges, flat = closed(job["parts"][p])
            if open_edges or flat: why.append("%d open edges, %d flat triangles" % (open_edges, flat))
            if why:
                bad += 1
                print("PART    %-22s %-9s %s" % (name, p, "; ".join(why)))
    if len(res.stdout.splitlines()) != len(todo):
        bad += 1
        print("the renderer stopped early:", res.stderr[-400:])
    print("%d setups, %d parts, %d messages; %d problems; worst shape difference %.4f%%; slowest setup %d ms" % (len(todo), parts, checked, bad, 100 * worst, slow))
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
