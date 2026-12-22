"""Case Studio - a local web page for designing hinged_case.scad.

    python case_studio.py                  start it and open the page
    python case_studio.py --no-browser     start it without opening a browser
    python case_studio.py --port 9000      use another port

The page builds its controls from the .scad file's own Customizer settings and
renders each change with the OpenSCAD installed on this computer (the Nightly
build if there is one), so the preview and the STLs are exactly what OpenSCAD
makes. The server listens on 127.0.0.1 only; nothing leaves this computer.
"""

import argparse
import base64
import io
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import webbrowser

import logo_tools
import zipfile
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

# Built as an .exe (PyInstaller), the page and model are unpacked to _MEIPASS.
FROZEN = getattr(sys, "frozen", False)
HERE = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
# A windowed .exe has no console: print() would fail on a missing stdout.
if sys.stdout is None:
    sys.stdout = sys.stderr = open(os.devnull, "w")
SCAD = os.path.join(HERE, "hinged_case.scad")
PAGE = os.path.join(HERE, "case_studio.html")

# Parameters the page drives itself (viewer and download buttons).
CONTROLLED = {"Part", "Open_angle", "Latch_angle", "Logo_file", "Logo_aspect"}
# Uploaded logos and their traced outlines.
LOGO_DIR = os.path.join(os.environ.get("LOCALAPPDATA") or tempfile.gettempdir(), "CaseStudio", "logos")
_logo_cache = {}
_logo_lock = threading.Lock()
PARTS = ("base", "lid", "latch", "insert", "tray", "text", "baseinlay", "pins")
MAX_BODY = 256 * 1024
NO_WINDOW = getattr(subprocess, "CREATE_NO_WINDOW", 0)

POOL = ThreadPoolExecutor(max_workers=4)
OPENSCAD = None
VERSION = "?"


class BadRequest(Exception):
    pass


class RenderError(Exception):
    pass


# ------------------------------------------------------------------ OpenSCAD --
def find_openscad():
    # The standalone build carries its own copy in openscad\ beside the exe.
    app_dir = os.path.dirname(sys.executable) if FROZEN else HERE
    candidates = [
        os.environ.get("OPENSCAD"),
        os.path.join(app_dir, "openscad", "openscad.com"),
        r"C:\Program Files\OpenSCAD (Nightly)\openscad.com",
        r"C:\Program Files\OpenSCAD\openscad.com",
        shutil.which("openscad-nightly"),
        shutil.which("openscad"),
    ]
    for path in candidates:
        if path and os.path.exists(path):
            return path
    fail("OpenSCAD was not found. Install it from https://openscad.org/downloads.html\n"
         "(the Development Snapshot is much faster), or set the OPENSCAD environment\n"
         "variable to the full path of openscad.com.")


def message_box(msg, error=False):
    """A Windows message box: the windowed .exe has no console to print to."""
    if os.name == "nt":
        import ctypes
        ctypes.windll.user32.MessageBoxW(None, msg, "Case Studio", 0x10 if error else 0x40)
    else:
        print(msg)


def fail(msg):
    print(msg, file=sys.stderr)
    if FROZEN:
        message_box(msg, error=True)
    sys.exit(1)


def qt_window(url):
    """Open the page in a window with its own bundled Chromium (Qt WebEngine),
    independent of any browser on the PC, and block until it is closed.
    Returns False if Qt WebEngine is not available."""
    try:
        from PySide6.QtCore import QUrl, QStandardPaths
        from PySide6.QtGui import QIcon
        from PySide6.QtWebEngineCore import QWebEnginePage, QWebEngineProfile
        from PySide6.QtWebEngineWidgets import QWebEngineView
        from PySide6.QtWidgets import QApplication, QFileDialog
    except ImportError:
        return False

    app = QApplication.instance() or QApplication(sys.argv)
    app.setApplicationName("Case Studio")
    # A named profile keeps the page's saved settings between runs.
    data = os.path.join(os.environ.get("LOCALAPPDATA") or tempfile.gettempdir(),
                        "CaseStudio", "qt")
    profile = QWebEngineProfile("CaseStudio", app)
    profile.setPersistentStoragePath(os.path.join(data, "storage"))
    profile.setCachePath(os.path.join(data, "cache"))

    def on_download(item):
        auto = os.environ.get("CASE_STUDIO_SELFTEST_DL")   # build check: no dialog
        if auto:
            item.setDownloadDirectory(auto)
            item.accept()
            return
        start = os.path.join(QStandardPaths.writableLocation(
            QStandardPaths.StandardLocation.DownloadLocation), item.downloadFileName())
        ext = os.path.splitext(start)[1]
        path, _ = QFileDialog.getSaveFileName(view, "Save", start,
                                              "%s file (*%s)" % (ext[1:].upper(), ext) if ext else "")
        if not path:
            item.cancel()
            return
        item.setDownloadDirectory(os.path.dirname(path))
        item.setDownloadFileName(os.path.basename(path))
        item.accept()
    profile.downloadRequested.connect(on_download)

    view = QWebEngineView()
    page = QWebEnginePage(profile, view)
    view.setPage(page)
    page.titleChanged.connect(view.setWindowTitle)
    view.setWindowTitle("Case Studio")
    view.resize(1440, 920)
    view.load(QUrl(url))
    view.show()
    shot = os.environ.get("CASE_STUDIO_SELFTEST")   # build check: screenshot, then quit
    if shot:
        from PySide6.QtCore import QTimer
        def snap():
            view.grab().save(shot)
            if os.environ.get("CASE_STUDIO_SELFTEST_DL"):
                page.runJavaScript("document.querySelector('[data-part=lid]').click()")
            page.runJavaScript("JSON.stringify({status: (document.querySelector('#status')||{}).textContent,"
                               " webgl2: !!document.createElement('canvas').getContext('webgl2')})",
                               0, lambda r: (open(shot + ".txt", "w").write(str(r)),
                                             QTimer.singleShot(12000 if os.environ.get("CASE_STUDIO_SELFTEST_DL") else 0, app.quit)))
        QTimer.singleShot(int(os.environ.get("CASE_STUDIO_SELFTEST_MS", "15000")), snap)
    app.exec()
    view.setPage(None)   # release the page before its profile goes
    del page
    return True


def find_edge():
    for base in (os.environ.get("ProgramFiles(x86)"), os.environ.get("ProgramFiles"),
                 os.environ.get("LOCALAPPDATA")):
        if base:
            path = os.path.join(base, "Microsoft", "Edge", "Application", "msedge.exe")
            if os.path.exists(path):
                return path
    return None


def open_app_window(url):
    """Open the page as a standalone app window (Edge --app: no tabs, no
    address bar) and block until the user closes it. Its own profile folder
    makes it a separate Edge process, so waiting on it really waits for the
    window. Returns False if Edge is not installed."""
    edge = find_edge()
    if not edge:
        return False
    profile = os.path.join(os.environ.get("LOCALAPPDATA") or tempfile.gettempdir(),
                           "CaseStudio", "window")
    os.makedirs(profile, exist_ok=True)
    subprocess.run([edge, "--app=" + url, "--user-data-dir=" + profile,
                    "--window-size=1440,920", "--no-first-run",
                    "--no-default-browser-check", "--disable-features=Translate"])
    return True


def run_openscad(args, timeout=300):
    proc = subprocess.run([OPENSCAD] + args, capture_output=True, text=True,
                          encoding="utf-8", errors="replace", timeout=timeout,
                          creationflags=NO_WINDOW, cwd=HERE)
    return proc.stdout + proc.stderr


# ---------------------------------------------------------------- parameters --
_meta_lock = threading.Lock()
_meta = {"mtime": None, "data": None}
LISTS_RE = re.compile(r"^(Pockets|Tray_merges)\s*=\s*(\[.*\]);", re.M)


def load_meta():
    """The .scad file's Customizer parameters, re-read whenever the file changes."""
    mtime = os.path.getmtime(SCAD)
    with _meta_lock:
        if _meta["mtime"] == mtime:
            return _meta["data"]
    with tempfile.TemporaryDirectory() as tmp:
        out = os.path.join(tmp, "params.json")
        log = run_openscad(["-o", out, "--export-format", "param", SCAD])
        if not os.path.exists(out):
            raise RenderError("OpenSCAD could not read the file's parameters.\n" + log)
        with open(out, encoding="utf-8") as fh:
            exported = json.load(fh)
    with open(SCAD, encoding="utf-8") as fh:
        lists = {k: json.loads(v) for k, v in LISTS_RE.findall(fh.read())}
    data = {
        "title": exported.get("title", "hinged_case"),
        "parameters": [p for p in exported["parameters"]
                       if p["name"] not in CONTROLLED and p["name"] not in lists],
        # The Customizer cannot describe a list of lists, so these two are read
        # from the file directly.
        "pockets": lists.get("Pockets", []),
        "tray_merges": lists.get("Tray_merges", []),
        "openscad": VERSION,
    }
    with _meta_lock:
        _meta.update(mtime=mtime, data=data)
    return data


def fmt_num(x):
    if isinstance(x, bool) or not isinstance(x, (int, float)):
        raise BadRequest("Expected a number, got %r" % (x,))
    if not math.isfinite(x) or abs(x) > 1e5:
        raise BadRequest("Number out of range: %r" % (x,))
    return str(int(x)) if float(x).is_integer() else repr(float(x))


def fmt_pockets(rows):
    if not isinstance(rows, list) or len(rows) > 200:
        raise BadRequest("Pockets must be a list")
    out = []
    for row in rows:
        if not (isinstance(row, list) and len(row) == 7 and row[0] in ("rect", "circle")):
            raise BadRequest("Each pocket is [shape, x, y, width, depth, cut_depth, corner_r]")
        out.append('["%s", %s]' % (row[0], ", ".join(fmt_num(v) for v in row[1:])))
    return "[" + ", ".join(out) + "]"


def fmt_merges(rows):
    """Joined tray cells: [column, row, columns wide, rows deep], whole numbers,
    with four more for each extra block of an L, T or other shape."""
    if not isinstance(rows, list) or len(rows) > 100:
        raise BadRequest("Tray_merges must be a list")
    for row in rows:
        if not (isinstance(row, list) and 4 <= len(row) <= 400 and len(row) % 4 == 0
                and all(type(v) is int for v in row)
                and all((0 <= v < 100) if i % 4 < 2 else (1 <= v <= 100) for i, v in enumerate(row))):
            raise BadRequest("Each joined pocket is [column, row, columns wide, rows deep], "
                             "with four more numbers for each extra block")
    return json.dumps(rows)


def fmt_text(name, v):
    """Free text (the lid lettering) as an OpenSCAD string literal."""
    if not isinstance(v, str) or len(v) > 40:
        raise BadRequest("%s must be text of at most 40 characters" % name)
    if any(ord(ch) < 32 or ord(ch) == 127 for ch in v):
        raise BadRequest("%s cannot contain control characters" % name)
    return '"%s"' % v.replace("\\", "\\\\").replace('"', '\\"')


def resolve_logo(spec):
    """{"id", "threshold", "invert"} from the page -> (svg path, height/width).
    Rasters are traced once per threshold/invert and cached on disk."""
    if not isinstance(spec, dict):
        raise BadRequest("Logo must be an object")
    try:
        src = logo_tools.path_for(LOGO_DIR, spec.get("id"))
    except logo_tools.LogoError as exc:
        raise BadRequest(str(exc))
    thr = spec.get("threshold", 0.5)
    if isinstance(thr, bool) or not isinstance(thr, (int, float)) or not 0.02 <= thr <= 0.98:
        raise BadRequest("Logo threshold must be between 0.02 and 0.98")
    inv = bool(spec.get("invert", False))
    raster = src.endswith(".png")
    key = (src, round(thr, 3), inv) if raster else (src,)
    with _logo_lock:
        if key in _logo_cache:
            return _logo_cache[key]
    if raster:
        try:
            svg, _ = logo_tools.raster_svg(src, thr, inv)
        except logo_tools.LogoError as exc:
            raise RenderError(str(exc))
        path = src[:-4] + "_t%03d%s.svg" % (round(thr * 1000), "i" if inv else "")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(svg)
    else:
        path = src
    result = (path, measure_svg(path))
    with _logo_lock:
        _logo_cache[key] = result
    return result


def measure_svg(path):
    """Height / width of what OpenSCAD actually imports from an SVG (its
    drawn outline, not the page size the file declares)."""
    with tempfile.TemporaryDirectory() as tmp:
        scad, out = os.path.join(tmp, "m.scad"), os.path.join(tmp, "m.svg")
        with open(scad, "w", encoding="utf-8") as fh:
            fh.write('import("%s", center = true);\n' % path.replace("\\", "/").replace('"', '\\"'))
        log = run_openscad(["-o", out, scad], timeout=120)
        if not os.path.exists(out):
            raise RenderError("OpenSCAD could not read that SVG.\n" + log[-400:])
        with open(out, encoding="utf-8") as fh:
            text = fh.read()
    pts = [(float(x), float(y)) for x, y in re.findall(r"(-?[\d.]+(?:e-?\d+)?),(-?[\d.]+(?:e-?\d+)?)", text)]
    if not pts:
        raise RenderError("That SVG has no filled shapes OpenSCAD can use (strokes and text are ignored).")
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    w, h = max(xs) - min(xs), max(ys) - min(ys)
    if w <= 0 or h <= 0:
        raise RenderError("That SVG's shapes have no area.")
    return min(20.0, max(0.05, h / w))


def checked_values(values, meta):
    """Validate the page's values against the parameter list. Returns a list of
    (name, OpenSCAD literal) pairs."""
    if not isinstance(values, dict):
        raise BadRequest("values must be an object")
    by_name = {p["name"]: p for p in meta["parameters"]}
    out = []
    for name, v in values.items():
        if name == "Pockets":
            out.append((name, fmt_pockets(v)))
            continue
        if name == "Tray_merges":
            out.append((name, fmt_merges(v)))
            continue
        if name == "Logo":
            if v:
                path, aspect = resolve_logo(v)
                out += [("Logo_file", '"%s"' % path.replace("\\", "/")),
                        ("Logo_aspect", fmt_num(round(aspect, 5)))]
            continue
        p = by_name.get(name)
        if p is None:
            raise BadRequest("Unknown setting: %s" % name)
        kind = p["type"]
        options = [o["value"] for o in p.get("options", [])]
        if kind == "boolean":
            if not isinstance(v, bool):
                raise BadRequest("%s must be true or false" % name)
            out.append((name, "true" if v else "false"))
        elif kind == "number":
            literal = fmt_num(v)
            if options and float(v) not in options:
                raise BadRequest("%s must be one of %s" % (name, options))
            out.append((name, literal))
        elif kind == "string" and not options:
            out.append((name, fmt_text(name, v)))
        elif kind == "string":
            if v not in options:
                raise BadRequest("%s must be one of %s" % (name, options))
            out.append((name, '"%s"' % v))
        else:
            raise BadRequest("Cannot set %s" % name)
    return out


def defines(pairs):
    args = []
    for name, literal in pairs:
        args += ["-D", "%s=%s" % (name, literal)]
    return args


# ------------------------------------------------------------------- render --
ECHO_RE = re.compile(r'ECHO: "(.*)"')
ASSERT_RE = re.compile(r'failed: "(.*)" in file')
AXES_RE = re.compile(r"hinge y=(\S+) z=(\S+); latch y=(\S+) z=(\S+)")


def parse_log(log):
    info = {}
    for text in ECHO_RE.findall(log):
        key, _, rest = text.partition("  ")
        info[key.strip().lower()] = rest.strip()
    errors, warnings = [], []
    for line in log.splitlines():
        if line.startswith("ERROR:"):
            if "Assertion" in line:
                m = ASSERT_RE.search(line)
                errors.append(m.group(1) if m else line[6:].strip())
            elif "top level object is empty" not in line:
                errors.append(line[6:].strip())
        elif line.startswith("WARNING:"):
            warnings.append(line[8:].strip())
    return info, errors, warnings


def render_parts(pairs, jobs):
    """Render several parts in parallel. jobs: {key: [extra -D args]}.
    Returns ({key: stl bytes or None}, info, warnings); raises RenderError."""
    base_args = defines(pairs)
    with tempfile.TemporaryDirectory() as tmp:
        def one(item):
            key, extra = item
            out = os.path.join(tmp, key + ".stl")
            log = run_openscad(["-o", out, "--export-format", "binstl"] + extra + base_args + [SCAD])
            data = None
            if os.path.exists(out):
                with open(out, "rb") as fh:
                    data = fh.read()
            return key, data, log

        results = list(POOL.map(one, jobs.items()))
    info, errors, warnings = parse_log(results[0][2])
    for _, _, log in results[1:]:
        errors += [e for e in parse_log(log)[1] if e not in errors]
    if errors:
        raise RenderError(errors[0])
    return {key: data for key, data, _ in results}, info, warnings


def parse_axes(info):
    m = AXES_RE.search(info.get("axes", ""))
    if not m:
        return None
    hy, hz, ly, lz = (float(v) for v in m.groups())
    return {"hinge": [hy, hz], "latch": [ly, lz]}


def latch_count(info):
    return int(info.get("latches") or 0)


def wants_tray(pairs):
    return dict(pairs).get("Include_tray") == "true"


def wants_insert(pairs):
    return dict(pairs).get("Include_insert") == "true" and not wants_tray(pairs)


def wants_latch(pairs):
    d = dict(pairs)
    return d.get("Include_latch", "true") == "true" and d.get("Lid_style") != '"press-fit"'


def wants_text(pairs):
    """Is there an inlay part (lettering and/or logo)?"""
    d = dict(pairs)
    text_inlay = d.get("Lid_text", '""') != '""' and d.get("Text_style") == '"inlay"'
    return ((text_inlay and d.get("Text_face", '"lid top"') == '"lid top"')
            or ("Logo_file" in d and d.get("Logo_style") == '"inlay"'))


def wants_base_inlay(pairs):
    """Inlay lettering on a side of the base."""
    d = dict(pairs)
    return (d.get("Lid_text", '""') != '""' and d.get("Text_style") == '"inlay"'
            and d.get("Text_face", '"lid top"') != '"lid top"')


def wants_pins(pairs):
    d = dict(pairs)
    return d.get("Printed_pins") == "true" and d.get("Lid_style") != '"press-fit"'


def parts_for(pairs):
    return [p for p in PARTS
            if (p != "insert" or wants_insert(pairs)) and (p != "latch" or wants_latch(pairs))
            and (p != "tray" or wants_tray(pairs))
            and (p != "text" or wants_text(pairs))
            and (p != "baseinlay" or wants_base_inlay(pairs))
            and (p != "pins" or wants_pins(pairs))]


def size_tag(info):
    m = re.match(r"([\d.]+) x ([\d.]+) x ([\d.]+)", info.get("inner", ""))
    return "x".join(m.groups()) if m else "custom"


def render_preview(pairs):
    parts = parts_for(pairs)
    if wants_pins(pairs) and wants_latch(pairs):
        parts.append("latchpins")    # preview only: these swing with the lid
    jobs = {p: ["-D", 'Part="assembly"', "-D", 'Show="%s"' % p] for p in parts}
    meshes, info, warnings = render_parts(pairs, jobs)
    return {
        "ok": True,
        "parts": {k: base64.b64encode(v).decode("ascii") for k, v in meshes.items() if v},
        "info": info,
        "axes": parse_axes(info),
        "latches": latch_count(info) if wants_latch(pairs) else 0,
        "warnings": warnings,
    }


def baked_scad(pairs, note):
    """hinged_case.scad with these values written in as its defaults.

    A Customizer parameter-set file would be smaller, but OpenSCAD ignores any
    entry that is not a Customizer parameter, and Pockets (a list of mixed
    text and numbers) is not one - the pockets would silently revert."""
    with open(SCAD, encoding="utf-8") as fh:
        text = fh.read()
    head, sep, tail = text.partition("/* [Hidden] */")
    if not sep:
        raise RenderError("hinged_case.scad has no [Hidden] section.")
    for name, literal in pairs:
        pat = re.compile(r"^(%s\s*=\s*)([^;\n]+)(;)" % re.escape(name), re.M)
        head, n = pat.subn(lambda m: m.group(1) + literal + m.group(3), head, count=1)
        if n != 1:
            raise RenderError("Could not save %s into the .scad copy." % name)
    return "// " + note + "\n" + head + sep + tail


def render_export(pairs, part):
    if part in PARTS + ("plate",):
        meshes, info, _ = render_parts(pairs, {part: ["-D", 'Part="%s"' % part]})
        if not meshes[part]:
            raise RenderError("OpenSCAD produced no %s for these settings." % part)
        name = "hinged_case_%s_%s.stl" % (size_tag(info), part)
        return meshes[part], "model/stl", name
    if part != "all":
        raise BadRequest("Unknown part: %s" % part)

    parts = parts_for(pairs)
    meshes, info, _ = render_parts(pairs, {p: ["-D", 'Part="%s"' % p] for p in parts})
    tag = size_tag(info)
    n_latch = latch_count(info)
    orient = {"base": "upright", "lid": "upside down, top on the bed",
              "latch": "on its side", "insert": "upright", "tray": "upright",
              "text": "upside down, lined up with lid.stl (lettering and logo inlays)",
              "baseinlay": "upright, lined up with base.stl (side lettering)",
              "pins": "lying on their flat, no supports (every pin needed, print once)"}
    lines = ["Hinged case, %s mm inside (%s outside)." % (
                 info.get("inner", "").split(" mm")[0], info.get("outer", "").split(";")[0]),
             "", "Print orientation is already set in each file:"]
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as z:
        for p in parts:
            if not meshes.get(p):
                continue
            fname = "%s_x%d.stl" % (p, n_latch) if p == "latch" else p + ".stl"
            z.writestr(fname, meshes[p])
            count = " (print %d)" % n_latch if p == "latch" else ""
            lines.append("  %-14s %s%s" % (fname, orient[p], count))
        if "text" in parts or "baseinlay" in parts:
            pairs_txt = ("lid.stl + text.stl" if "text" in parts else "") + \
                        (" and " if "text" in parts and "baseinlay" in parts else "") + \
                        ("base.stl + baseinlay.stl" if "baseinlay" in parts else "")
            lines += ["", "Multi-colour inlay: import %s together and" % pairs_txt,
                      "answer Yes when the slicer asks to load them as one object with",
                      "several parts (Bambu Studio / OrcaSlicer / PrusaSlicer all ask).",
                      "Give the text part its own filament. The inlay prints first, on",
                      "the bed, in its own layers."]
        if "pins" in parts:
            lines += ["", "Printed pins: push each one in from the side with the hexagonal pocket",
                      "until the split tip clicks out in the round hole at the far side. To take",
                      "one out, pinch the tip and push it back. Print them solid (100% infill),",
                      "with a brim if they lift."]
        logo = dict(pairs).get("Logo_file")
        bake = pairs
        if logo:
            # Ship the outline with the .scad and point the copy at it.
            with open(logo.strip('"'), "rb") as fh:
                z.writestr("logo.svg", fh.read())
            bake = [(n, '"logo.svg"' if n == "Logo_file" else v) for n, v in pairs]
        scad_name = "hinged_case_%s.scad" % tag
        lines += ["", "Hardware: " + info.get("hardware", "?"), "",
                  "%s is this design as an OpenSCAD file, every setting" % scad_name,
                  "(pockets included) saved as its starting values. Open it in",
                  "OpenSCAD to keep editing there."]
        z.writestr(scad_name, baked_scad(bake, "Saved from Case Studio: %s mm inside." % tag.replace("x", " x ")))
        z.writestr("README.txt", "\r\n".join(lines) + "\r\n")
    return buf.getvalue(), "application/zip", "hinged_case_%s.zip" % tag


# ------------------------------------------------------------------- server --
class Handler(BaseHTTPRequestHandler):
    server_version = "CaseStudio/1"

    def log_message(self, fmt, *args):
        pass

    def _allowed(self):
        # Only answer pages served from this server: blocks other websites and
        # DNS-rebinding tricks from driving it.
        port = self.server.server_address[1]
        hosts = {"127.0.0.1:%d" % port, "localhost:%d" % port}
        if self.headers.get("Host", "") not in hosts:
            return False
        origin = self.headers.get("Origin")
        return origin is None or origin in {"http://" + h for h in hosts}

    def _send(self, code, body, ctype, extra=None):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        for k, v in (extra or {}).items():
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(body)

    def _json(self, code, obj):
        self._send(code, json.dumps(obj).encode("utf-8"), "application/json")

    def do_GET(self):
        if not self._allowed():
            return self._send(403, b"Forbidden", "text/plain")
        path = self.path.split("?")[0]
        if path in ("/", "/index.html"):
            with open(PAGE, "rb") as fh:
                return self._send(200, fh.read(), "text/html; charset=utf-8")
        if path == "/api/params":
            try:
                return self._json(200, load_meta())
            except RenderError as exc:
                return self._json(500, {"error": str(exc)})
        if path == "/favicon.ico":
            return self._send(204, b"", "image/x-icon")
        self._send(404, b"Not found", "text/plain")

    def do_POST(self):
        if not self._allowed():
            return self._send(403, b"Forbidden", "text/plain")
        length = int(self.headers.get("Content-Length") or 0)
        if self.path.split("?")[0] == "/api/logo":
            if length > logo_tools.MAX_UPLOAD:
                return self._json(413, {"error": "Images up to 10 MB only."})
            try:
                logo_id, kind = logo_tools.store(self.rfile.read(length), LOGO_DIR)
                spec = {"id": logo_id, "threshold": 0.5, "invert": False}
                _, aspect = resolve_logo(spec)
            except (logo_tools.LogoError, BadRequest, RenderError) as exc:
                return self._json(400, {"error": str(exc)})
            return self._json(200, {"id": logo_id, "kind": kind, "aspect": aspect})
        if length > MAX_BODY:
            return self._json(413, {"error": "Request too large"})
        try:
            req = json.loads(self.rfile.read(length) or b"{}")
            pairs = checked_values(req.get("values", {}), load_meta())
        except (ValueError, BadRequest) as exc:
            return self._json(400, {"error": str(exc)})
        except RenderError as exc:
            return self._json(200, {"ok": False, "error": str(exc)})

        t0 = time.time()
        path = self.path.split("?")[0]
        try:
            if path == "/api/render":
                result = render_preview(pairs)
                result["ms"] = int((time.time() - t0) * 1000)
                print("  preview %-14s %5d ms" % (size_tag(result["info"]), result["ms"]))
                return self._json(200, result)
            if path == "/api/export":
                body, ctype, name = render_export(pairs, req.get("part", ""))
                print("  export  %-30s %5d ms" % (name, (time.time() - t0) * 1000))
                return self._send(200, body, ctype,
                                  {"Content-Disposition": 'attachment; filename="%s"' % name})
        except BadRequest as exc:
            return self._json(400, {"error": str(exc)})
        except RenderError as exc:
            return self._json(200 if path == "/api/render" else 422,
                              {"ok": False, "error": str(exc)})
        except subprocess.TimeoutExpired:
            return self._json(504, {"ok": False, "error": "OpenSCAD took too long."})
        self._send(404, b"Not found", "text/plain")


class Server(ThreadingHTTPServer):
    daemon_threads = True
    # On Windows SO_REUSEADDR lets a second server share a port that is in use.
    allow_reuse_address = sys.platform != "win32"


def main():
    global OPENSCAD, VERSION
    ap = argparse.ArgumentParser(description="Local web page for hinged_case.scad")
    ap.add_argument("--port", type=int, default=8766)
    ap.add_argument("--no-browser", action="store_true")
    ap.add_argument("--window", action="store_true",
                    help="open as a standalone app window and stop when it closes "
                         "(the default for the .exe)")
    args = ap.parse_args()

    OPENSCAD = find_openscad()
    lines = run_openscad(["--version"], timeout=60).strip().splitlines()
    VERSION = lines[-1].replace("OpenSCAD version", "OpenSCAD").strip() if lines else "OpenSCAD"
    load_meta()

    server = None
    for port in range(args.port, args.port + 20):
        try:
            server = Server(("127.0.0.1", port), Handler)
            break
        except OSError:
            continue
    if server is None:
        fail("No free port between %d and %d." % (args.port, args.port + 19))

    url = "http://127.0.0.1:%d/" % server.server_address[1]
    print("Case Studio: %s" % url)
    print("Rendering with %s (%s)" % (VERSION, OPENSCAD))
    if (args.window or FROZEN) and not args.no_browser:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        if not qt_window(url) and not open_app_window(url):
            webbrowser.open(url)
            message_box("Case Studio is running at %s in your browser.\n\n"
                        "Click OK to stop it." % url)
        server.shutdown()
        server.server_close()
        return
    print("Press Ctrl+C to stop.")
    if not args.no_browser:
        threading.Timer(0.6, webbrowser.open, [url]).start()
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
