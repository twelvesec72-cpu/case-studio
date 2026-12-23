"""Checks the MakerWorld files against the app: same parts, closed, no warnings.

    python makerworld/check.py          (from containers/, needs OpenSCAD, trimesh and manifold3d)

Bins and canisters are compared with the app, the case with hinged_case.scad.
Textures are drawn in steps here and with slopes in the app, and random ones come
out different, so those are held to volume only; the rest must match in shape.
"""
import json, os, shutil, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
import manifold3d as m3, numpy as np, trimesh

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, "..", "app")
OPENSCAD = os.environ.get("OPENSCAD", r"C:\Program Files\OpenSCAD (Nightly)\openscad.com")
TEX = ["grooves", "honeycomb", "diamond", "dots", "ribs", "triangles", "basket weave", "chevron", "tread plate", "tire tracks", "voronoi", "topographic"]
BIN = dict(Squares_wide="wide", Squares_deep="deep", Height="height", Wall="wall", Style="style", Texture="texture", Pattern_size="pattern_size", Front="front",
           Front_height="front_height", Scoop_front="scoop", Scoop_radius="scoop_size", Dividers="support", Names="names", Plate="plate", Plate_design="plate_design",
           Lettering="letter_style", Plate_height="plate_height", Text_size="letters", Mat_ribs="mat_ribs", Mat_thickness="mat_thick", Feet="feet", Mount="mount", Strip_squares="rail", Font="font")
CAN = dict(Body_style="style", Lid_style="lid_style", Inside_width="inside", Inside_depth="depth", Wall="wall", Straight_inside="straight", Texture="texture", Pattern_size="pattern_size",
           Texture_lid="lid_texture", Text="words", Text_bottom="words2", Text_place="place", Text_size="letters", Finish="mark", Thread_gap="gap", Thread_size="pitch", Thread_turns="turns", Font="font")
SAME = {"stamped steel": "stamped", "riveted plate": "riveted", "part way": "rib", "slides in": "slide", "built in": "built", "match style": "match",
        "french cleat": "cleat", "screw holes": "screws", "round the edge": "edge", "art deco": "deco"}
PART = {"bin": "bin", "nameplates": "nameplates", "wall strip": "cleat", "body": "body", "lid": "lid", "mat": "mat"}

# How far along the wall each pattern repeats, by pattern size.
G, R3 = 1.2, 3 ** 0.5
PERIOD = {"honeycomb": lambda p: (p + G) * R3, "dots": lambda p: (p + G) * R3, "diamond": lambda p: p + G * 2 ** 0.5, "ribs": lambda p: p + G, "triangles": lambda p: 1.5 * p + R3 * G,
          "basket weave": lambda p: 6 * (p / 2 + G), "chevron": lambda p: 2.5 * p, "tread plate": lambda p: 2 ** 0.5 * (0.76 * p + 0.5 + 1.6 + G)}


def cases():
    out = []
    def add(kind, make, tol=0.004, **s): out.append((kind, make, tol, s))
    N = dict(Texture="none", Text="", Text_bottom="")
    for s in ["oil drum", "grease tin", "fuel cap", "piston", "art deco", "plain"]:
        for k in (dict(), dict(Inside_width=90, Inside_depth=100, Thread_size=5, Thread_turns=3, Straight_inside=True), dict(Inside_width=25, Inside_depth=20, Thread_size=3)):
            add("canister", "body", Body_style=s, **N, **k); add("canister", "lid", Lid_style=s, **N, **k)
    for f in ["raised", "engraved"]:
        for t in (dict(Text="Screws"), dict(Text="Nuts & Bolts", Text_bottom="M12", Text_place="round the edge"), dict(Text="A much too long label", Text_size=20), dict(Text="Größe g", Font="Sans")):
            add("canister", "lid", 0.008, Texture="none", Finish=f, **t)
    for t in TEX:
        # Drawn from other random numbers, and cut across the lid's text instead of whole cells left out.
        loose = -0.035 if t in ("voronoi", "topographic") else 0.012 if t != "tire tracks" else -0.02
        add("canister", "body", loose, Body_style="plain", Texture=t); add("canister", "body", loose, Body_style="grease tin", Texture=t, Inside_width=120, Inside_depth=90, Pattern_size=9)
        add("canister", "lid", -0.06, Texture=t, Texture_lid=True, Text="Clips", Inside_width=70)
        add("bin", "bin", -0.03, Style="plain", Texture=t, Names="")
    for s in ["stamped steel", "riveted plate", "fuel can", "hot rod", "service station", "plain"]:
        for k in (dict(), dict(Squares_wide=1, Squares_deep=1), dict(Squares_wide=4, Squares_deep=3, Height=90, Front_height=40, Dividers="full"), dict(Front="closed", Plate="none", Height=40),
                  dict(Mount="french cleat", Dividers="none"), dict(Mount="screw holes", Squares_wide=1, Height=70), dict(Scoop_front=True, Feet=False)):
            add("bin", "bin", 0.006, Style=s, Texture="none", **k)
        add("bin", "bin", 0.006, Style=s, Texture="none", Plate="built in", Names="Fuses", Lettering="engraved")
        add("bin", "bin", 0.006, Style=s, Texture="none", Plate="built in", Names="Fuses")
    for p in ["data plate", "badge", "double line", "stripes", "rivets", "plain"]:
        add("bin", "nameplates", 0.012, Plate_design=p, Names="Washers, Lug Nuts,Hose Clamps and more"); add("bin", "nameplates", 0.02, Plate_design=p, Plate_height=9, Lettering="engraved")
    for n in (1, 3): add("bin", "wall strip", Strip_squares=n)
    C = dict(Texture="none")
    for k in (dict(), dict(Preset=1), dict(Preset=3, Knuckle_rounding=0, Latch_rounding=0), dict(Preset=4, Corner_radius=15), dict(Lid_style="press-fit"), dict(Include_latch=False, Dividers_x=3, Dividers_y=1),
              dict(Lid_text="Drill Bits"), dict(Lid_text="Größe & more", Text_style="engraved", Text_font="Sans", Text_rotation=30), dict(Lid_text="FRONT", Text_face="front", Text_style="inlay", Text_size=30), dict(Texture="diamond"), dict(Texture="tire tracks")):
        for part in ("base", "lid"): add("case", part, 0.004, **{**C, **k})
    add("case", "latch"); add("case", "latch", Latch_drop=16, Latch_screw_length=30); add("case", "insert", Include_insert=True); add("case", "tray", Include_tray=True); add("case", "pins", Printed_pins=True)
    # No twin to compare with: only closed, standing on the bed, and small enough for one.
    fit = (240, 235)
    for k in (dict(), dict(Lid_style="press-fit", Include_insert=True), dict(Printed_pins=True), dict(Lid_text="FIELD KIT", Text_style="inlay"), dict(Preset=1, Include_tray=True), dict(Use_logo=True, Texture="none")): add("case", "case", fit, **k)
    for m in ("body and lid", "letters only", "thread test"): add("canister", m, fit); add("canister", m, fit, Lid_style="fuel cap", Text="A", Inside_width=70)
    add("canister", "lid", fit, Use_logo=True, Text=""); add("canister", "body and lid", fit, Texture="voronoi", Texture_lid=True, Text_place="round the edge", Text_bottom="M4")
    for m in ("bin and nameplates", "nameplates", "letters only", "mat and feet", "wall strip", "stacking test"): add("bin", m, fit); add("bin", m, fit, Names="Bolts, Nuts", Mount="french cleat", Lettering="inlay", Plate="built in" if m != "nameplates" else "slides in")
    add("bin", "mat and feet", fit, Scoop_front=True); add("bin", "bin", fit, Height=25, Front_height=100, Plate_height=30); add("bin", "bin", fit, Mount="screw holes", Front="closed")
    return out


def load(path):
    m = trimesh.load(path)
    # Closed: every edge is used as often one way as the other. Triangles that shrink to
    # nothing in an STL's rounding are left out; slicers drop them too.
    t = np.asarray(m.faces, np.int64)
    t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 2] != t[:, 0])]
    e = np.concatenate([t[:, [0, 1]], t[:, [1, 2]], t[:, [2, 0]]])
    n = len(m.vertices)
    ways = [np.sort(e[:, 0] * n + e[:, 1]), np.sort(e[:, 1] * n + e[:, 0])]
    s = m3.Manifold(m3.Mesh(np.asarray(m.vertices, np.float32), t.astype(np.uint32)))
    return s, np.array_equal(*ways) and s.status() == m3.Error.NoError


def main():
    import sys
    only = sys.argv[1] if len(sys.argv) > 1 else ""      # e.g. "canister body"
    d = tempfile.mkdtemp(prefix="mw-check-")
    todo = [c for c in cases() if f"{c[0]} {c[1]}".startswith(only)]
    lines = []
    for i, (kind, make, tol, s) in enumerate(todo):
        if kind == "case" or isinstance(tol, tuple): continue
        names = BIN if kind == "bin" else CAN
        t = {names[k]: SAME.get(v, v) if isinstance(v, str) else v for k, v in s.items()}
        lines.append(json.dumps(dict(kind=kind, part=PART[make], out=f"{d}/{i}a.stl", settings=t)))
    subprocess.run(["cargo", "run", "-q", "--profile", "fast", "--example", "parts"], cwd=APP, input="\n".join(lines), text=True, encoding="utf-8", check=True)
    for k in ("case", "bin", "canister"): shutil.copy(os.path.join(HERE, k + ".scad"), d)
    with open(f"{d}/default.svg", "w") as f: f.write('<svg xmlns="http://www.w3.org/2000/svg" width="40mm" height="40mm" viewBox="0 0 40 40"><path d="M20 2 L38 38 L2 38 Z"/></svg>')

    def scad(file, out, s):
        defs = [x for k, v in s.items() for x in ("-D", f"{k}={json.dumps(v, ensure_ascii=False)}")]
        r = subprocess.run([OPENSCAD, "--backend=manifold", "--export-format=binstl", "-o", out, *defs, file], capture_output=True, text=True, encoding="utf-8", errors="replace")
        return [l for l in r.stderr.splitlines() if "WARNING" in l or "ERROR" in l] or ([r.stderr[-200:]] if r.returncode else [])

    def one(i):
        kind, make, tol, s = todo[i]
        what = f"{kind} {make} {s}"
        said = scad(f"{d}/{kind}.scad", f"{d}/{i}b.stl", dict(s, **{"Part" if kind == "case" else "Make": make}))
        if kind == "case" and not isinstance(tol, tuple): said += scad(os.path.join(HERE, "..", "hinged_case.scad"), f"{d}/{i}a.stl", dict(s, Part=make))
        if said: return f"{what}: {said[:2]}", 0
        b, ok = load(f"{d}/{i}b.stl")
        if not ok: return f"{what}: not closed", 0
        pb = b.bounding_box()
        if isinstance(tol, tuple):
            x, y = pb[3] - pb[0], pb[4] - pb[1]
            bad = not (x <= tol[0] and y <= tol[1] or y <= tol[0] and x <= tol[1]) or (abs(pb[2]) > 0.01 and make != "letters only")
            return (f"{what}: {x:.0f} x {y:.0f} mm, stands at {pb[2]:.2f}" if bad else None), 0
        a, _ = load(f"{d}/{i}a.stl")
        va, vb = a.volume(), b.volume()
        # Lay both by the same corner.
        pa = a.bounding_box()
        size = max(abs((pa[k + 3] - pa[k]) - (pb[k + 3] - pb[k])) for k in range(3))
        b = b.translate([pa[k] - pb[k] for k in range(3)])
        if kind == "canister" and make == "body" and s["Texture"] in PERIOD and tol > 0:
            # Where round the jar a pattern starts is free: compare below the thread, turned by quarter repeats.
            ps, r = s.get("Pattern_size", 5), (pa[3] - pa[0]) / 2
            wall = r - (1.2 if s["Body_style"] == "grease tin" else 0)
            n = max(3, round(2 * np.pi * wall / PERIOD[s["Texture"]](ps)))
            a, b = (m.translate([-(pa[0] + pa[3]) / 2, -(pa[1] + pa[4]) / 2, 0]).trim_by_plane([0, 0, -1], -0.6 * (pa[5] - pa[2])) for m in (a, b))
            va, vb = a.volume(), b.volume()
            b = min((b.rotate([0, 0, 90 * k / n]) for k in range(4)), key=lambda m: (a - m).volume())
        diff = abs(va - vb) / va if tol < 0 else ((a - b).volume() + (b - a).volume()) / va
        return (f"{what}: differs by {100 * diff:.2f}%, size by {size:.3f} mm" if diff > abs(tol) or size > 0.06 else None), diff if tol > 0 else 0

    with ThreadPoolExecutor(8) as pool: got = list(pool.map(one, range(len(todo))))
    for e, _ in got:
        if e: print(e)
    print(f"{len(todo)} parts, {sum(e is not None for e, _ in got)} problems; worst shape difference {100 * max(g for _, g in got):.2f}%")


main()
