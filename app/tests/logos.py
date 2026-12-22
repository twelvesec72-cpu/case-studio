"""Checks logos and the zip download against OpenSCAD:

    python tests/logos.py logos      drawings and pictures, cut into the lid
    python tests/logos.py zip        the saved .scad makes the same parts as the saved STLs
"""
import hashlib, json, os, subprocess, sys, tempfile, zipfile
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw
import compare as c
sys.path.insert(0, os.path.join(c.HERE, "..", ".."))
import case_studio, logo_tools
case_studio.OPENSCAD = c.OPENSCAD

W = "<svg xmlns='http://www.w3.org/2000/svg' "
SVG = {
    "holes": W + "viewBox='0 0 40 30'><path fill-rule='evenodd' d='M0 0H40V30H0ZM10 8V22H30V8Z'/><circle cx='20' cy='15' r='4'/></svg>",
    "nonzero": W + "viewBox='0 0 100 100'><path d='M10 10H90V90H10ZM30 30V70H70V30Z'/></svg>",
    "moved": W + "viewBox='0 0 100 60'><g transform='translate(50 30) rotate(20) scale(1.5 .8)'><rect x='-20' y='-15' width='40' height='30' rx='5'/></g><ellipse cx='88' cy='12' rx='9' ry='6'/></svg>",
    "curves": W + "viewBox='0 0 64 64'><path d='M32 4C50 4 60 18 60 32S46 60 32 60 4 48 4 32 14 4 32 4Z'/><polygon points='2,2 12,2 2,12'/></svg>",
    "strokes": W + "viewBox='0 0 80 40'><path d='M10 30L40 10L70 30' fill='none' stroke='black' stroke-width='6'/></svg>",
}


def pictures(tmp):
    out = []
    a = Image.new("RGBA", (300, 200), (0, 0, 0, 0)); d = ImageDraw.Draw(a)
    d.ellipse((20, 20, 180, 180), fill=(200, 30, 30, 255)); d.ellipse((70, 70, 130, 130), fill=(0, 0, 0, 0)); d.rectangle((200, 60, 285, 140), fill=(255, 255, 255, 255))
    a.save(os.path.join(tmp, "clear.png")); out.append(("clear.png", .5, False))
    b = Image.new("RGB", (640, 400), "white"); d = ImageDraw.Draw(b)
    d.polygon([(40, 360), (320, 30), (600, 360)], fill=(20, 20, 20)); d.ellipse((260, 180, 380, 300), fill="white"); d.rectangle((20, 20, 140, 90), fill=(140, 140, 140))
    b.save(os.path.join(tmp, "dark.png")); b.save(os.path.join(tmp, "photo.jpg"), quality=88)
    out += [("dark.png", .5, False), ("dark.png", .7, False), ("dark.png", .5, True), ("photo.jpg", .5, False)]
    g = Image.linear_gradient("L").resize((90, 50)); ImageDraw.Draw(g).rectangle((0, 0, 89, 4), fill=255); g.save(os.path.join(tmp, "grey.png")); out.append(("grey.png", .3, False))
    return out


def logos():
    tmp = tempfile.mkdtemp(prefix="cs-logo-")
    jobs = []   # name, file given to the app, its svg for OpenSCAD, threshold, invert
    for n, s in SVG.items():
        f = os.path.join(tmp, n + ".svg"); open(f, "w").write(s); jobs.append((n, f, s, .5, False))
    for f, t, inv in pictures(tmp):
        f = os.path.join(tmp, f); jobs.append((os.path.basename(f) + " %s%s" % (t, " inverted" * inv), f, logo_tools.raster_svg(f, t, inv)[0], t, inv))
    look = [dict(Logo_style="embossed"), dict(Logo_style="inlay", Logo_position="back right", Logo_width=45, Logo_rotation=30), dict(Logo_style="engraved", Logo_width=200, Texture="none")]
    todo = []
    for i, (n, f, s, t, inv) in enumerate(jobs):
        svg = os.path.join(c.CACHE, hashlib.sha1(s.encode()).hexdigest()[:16] + ".svg"); open(svg, "w").write(s)
        for v in (look if i in (0, 5) else [look[i % 3]]):
            todo.append((n, f, svg, t, inv, v))
    with ThreadPoolExecutor(3) as pool:
        aspect = dict(zip({x[2] for x in todo}, pool.map(case_studio.measure_svg, {x[2] for x in todo})))
        need = [(x, p) for x in todo for p in (["lid", "text"] if x[5]["Logo_style"] == "inlay" else ["lid"])]
        refs = list(pool.map(lambda q: c.scad(dict(q[0][5], Logo_file=q[0][2].replace("\\", "/"), Logo_aspect=round(aspect[q[0][2]], 5)), q[1]), need))
    rj = [{"values": x[5], "logo": {"file": x[1], "threshold": x[3], "invert": x[4]}, "parts": {p: os.path.join(tmp, "%d.stl" % i)}, "against": {p: r[0]}} for i, ((x, p), r) in enumerate(zip(need, refs))]
    report(tmp, [x[0] + " " + x[5]["Logo_style"] for x, _ in need], rj, [aspect[x[2]] for x, _ in need])


def report(tmp, names, rj, aspects):
    path = os.path.join(tmp, "jobs.json"); json.dump(rj, open(path, "w"))
    res = subprocess.run([c.RENDER, path], capture_output=True, text=True, encoding="utf-8")
    bad = abs(len(res.stdout.splitlines()) - len(rj)); worst = 0
    for n, j, line, asp in zip(names, rj, res.stdout.splitlines(), aspects):
        r = json.loads(line)
        if r["error"]:
            print("ERROR ", n, r["error"]); bad += 1; continue
        for p, m in r["parts"].items():
            rel = m["differ"] / m["other"] if not isinstance(m["differ"], str) else 1
            off = max(abs(a - b) for a, b in zip(c.box(j["parts"][p]), c.box(j["against"][p])))
            flaw = c.closed(j["parts"][p]); worst = max(worst, rel)
            wrong = rel > 1e-3 or off > .02 or any(flaw) or (asp and abs(r["aspect"] / asp - 1) > 2e-3)
            bad += wrong
            if wrong: print("PART   %-30s %-5s differs %s, size off %.3f, flaws %s, aspect %.4f / %.4f" % (n, p, m["differ"] if rel == 1 else "%.3f%%" % (100 * rel), off, flaw, r["aspect"] or 0, asp or 0))
    print("%d parts, %d problems, worst difference %.4f%%" % (len(rj), bad, 100 * worst), res.stderr[-300:])
    sys.exit(bool(bad))


def zips():
    tmp = tempfile.mkdtemp(prefix="cs-zip-")
    svg = os.path.join(tmp, "holes.svg"); open(svg, "w").write(SVG["holes"])
    sets = [dict(Lid_text='Say "hi" \\ é', Text_face="front", Text_style="inlay", Logo_style="inlay", Printed_pins=True, Inner_width=134.5),
            dict(Include_insert=True, Texture="voronoi", Pattern_seed=5, Pockets=[["circle", -30, 0, 20, 0, 12, 0], ["rect", 10.25, -5, 40, 22.5, 18, 3]]),
            dict(Include_tray=True, Texture="none", Tray_merges=[[0, 0, 1, 3, 1, 0, 2, 1]], Latch_count=2, Inner_width=170)]
    jobs = [{"values": s, "parts": {}, "zip": os.path.join(tmp, "%d.zip" % i)} for i, s in enumerate(sets)]
    jobs[0]["logo"] = {"file": svg}
    path = os.path.join(tmp, "z.json"); json.dump(jobs, open(path, "w")); subprocess.run([c.RENDER, path], check=True, stdout=subprocess.DEVNULL)
    need = []
    for i in range(len(sets)):
        d = os.path.join(tmp, str(i))
        with zipfile.ZipFile(os.path.join(tmp, "%d.zip" % i)) as z:
            assert z.testzip() is None; z.extractall(d)
        scad = [f for f in os.listdir(d) if f.endswith(".scad")][0]
        for f in os.listdir(d):
            if f.endswith(".stl"): need.append((d, scad, f))
        print(open(os.path.join(d, "README.txt"), encoding="utf-8").read() if i == 0 else sorted(os.listdir(d)))

    def one(q):
        d, scad, f = q; part = f[:-4].split("_x")[0]; ref = os.path.join(d, "ref_" + f)
        r = subprocess.run([c.OPENSCAD, "-o", ref, "--export-format", "binstl", "-D", 'Part="%s"' % part, os.path.join(d, scad)], capture_output=True, text=True, encoding="utf-8", errors="replace")
        ours, theirs = os.path.join(d, f), ref
        if not os.path.exists(ref): return part + ": " + r.stderr[-200:]
        import struct
        def vol(p):
            b = open(p, "rb").read(); n, = struct.unpack_from("<I", b, 80); t = 0
            for k in range(n):
                x = struct.unpack_from("<9f", b, 84 + 50 * k + 12)
                t += x[0] * (x[4] * x[8] - x[5] * x[7]) + x[1] * (x[5] * x[6] - x[3] * x[8]) + x[2] * (x[3] * x[7] - x[4] * x[6])
            return t / 6
        a, b = vol(ours), vol(theirs); off = max(abs(x - y) for x, y in zip(c.box(ours), c.box(theirs)))
        return "%s: volume %.2f / %.2f, size off %.3f" % (part, a, b, off) if abs(a / b - 1) > 1e-3 or off > .02 else None
    with ThreadPoolExecutor(3) as pool: bad = [b for b in pool.map(one, need) if b]
    print(len(need), "saved parts against the saved .scad:", len(bad), "problems", bad)
    sys.exit(bool(bad))


{"logos": logos, "zip": zips}[sys.argv[1]]()
