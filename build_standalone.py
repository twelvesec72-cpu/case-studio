"""Build dist/CaseStudio/, a folder that runs on a Windows PC with nothing
installed: its own Python, its own Chromium window (Qt WebEngine) and its own
copy of OpenSCAD. Then trim what the app never loads, self-test, and zip it.

    python build_standalone.py

Needs PyInstaller, PySide6-Essentials/-Addons/-WebEngine and OpenSCAD on the
build machine. Rebuild after changing case_studio.py, .html or .scad.
"""
import glob
import json
import os
import shutil
import subprocess
import sys
import tempfile

import pefile

HERE = os.path.dirname(os.path.abspath(__file__))
FINAL = os.path.join(HERE, "dist")
DIST = os.path.join(FINAL, "_new")     # built here, swapped in once it has passed
APP = os.path.join(DIST, "CaseStudio")
OPENSCAD_DIRS = [r"C:\Program Files\OpenSCAD (Nightly)", r"C:\Program Files\OpenSCAD"]
# Python modules the app imports; everything they need is kept.
USED_PYD = ["QtCore", "QtGui", "QtWidgets", "QtNetwork", "QtWebChannel",
            "QtWebEngineCore", "QtWebEngineWidgets", "QtPrintSupport", "QtOpenGL"]


def step(msg):
    print("\n== " + msg, flush=True)


def build():
    step("PyInstaller")
    work = os.path.join(tempfile.gettempdir(), "casestudio-build")
    shutil.rmtree(APP, ignore_errors=True)
    subprocess.run([sys.executable, "-m", "PyInstaller", "-y", "--onedir", "--windowed",
                    "--name", "CaseStudio", "--distpath", DIST, "--workpath", work,
                    "--specpath", work, "--exclude-module", "tkinter",
                    "--add-data", os.path.join(HERE, "case_studio.html") + ";.",
                    "--add-data", os.path.join(HERE, "hinged_case.scad") + ";.",
                    os.path.join(HERE, "case_studio.py")], check=True)


def copy_openscad():
    step("OpenSCAD")
    src = next((d for d in OPENSCAD_DIRS if os.path.exists(os.path.join(d, "openscad.com"))), None)
    if not src:
        sys.exit("OpenSCAD is not installed on this machine.")
    shutil.copytree(src, os.path.join(APP, "openscad"),
                    ignore=shutil.ignore_patterns("Uninstall.exe", "examples"))
    print("copied", src)


def imports(path):
    try:
        pe = pefile.PE(path, fast_load=True)
        pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"]])
        return [e.dll.decode().lower() for e in getattr(pe, "DIRECTORY_ENTRY_IMPORT", [])]
    finally:
        try:
            pe.close()
        except Exception:
            pass


def trim():
    step("Trim")
    qt = os.path.join(APP, "_internal", "PySide6")
    before = folder_size(APP)
    dlls = {os.path.basename(p).lower(): p for p in glob.glob(os.path.join(qt, "*.dll"))}
    # Start from the modules the app imports, the Chromium helper process and
    # every plugin, then follow DLL imports to find what must stay.
    roots = [os.path.join(qt, m + ".pyd") for m in USED_PYD if os.path.exists(os.path.join(qt, m + ".pyd"))]
    roots += glob.glob(os.path.join(qt, "QtWebEngineProcess.exe"))
    roots += glob.glob(os.path.join(qt, "plugins", "**", "*.dll"), recursive=True)
    keep, todo = set(), list(roots)
    while todo:
        for name in imports(todo.pop()):
            if name in dlls and name not in keep:
                keep.add(name)
                todo.append(dlls[name])
    keep |= {"opengl32sw.dll", "d3dcompiler_47.dll"}   # loaded at run time, not imported
    for name, path in dlls.items():
        if name.startswith("qt6") and name not in keep:
            os.remove(path)
    used = {m.lower() + ".pyd" for m in USED_PYD}
    for path in glob.glob(os.path.join(qt, "*.pyd")):
        if os.path.basename(path).lower() not in used:
            os.remove(path)
    shutil.rmtree(os.path.join(qt, "qml"), ignore_errors=True)
    for path in glob.glob(os.path.join(qt, "resources", "qtwebengine_devtools_resources*.pak")):
        os.remove(path)
    tr = os.path.join(qt, "translations")
    for path in glob.glob(os.path.join(tr, "*.qm")):
        os.remove(path)
    for path in glob.glob(os.path.join(tr, "qtwebengine_locales", "*.pak")):
        if os.path.basename(path) != "en-US.pak":
            os.remove(path)
    print("%.0f MB -> %.0f MB" % (before / 1e6, folder_size(APP) / 1e6))


def folder_size(d):
    return sum(os.path.getsize(os.path.join(r, f)) for r, _, fs in os.walk(d) for f in fs)


def selftest():
    step("Self-test (opens the window for ~20 s)")
    out = os.path.join(tempfile.gettempdir(), "casestudio-selftest.png")
    for f in (out, out + ".txt"):
        if os.path.exists(f):
            os.remove(f)
    env = dict(os.environ, CASE_STUDIO_SELFTEST=out, CASE_STUDIO_SELFTEST_MS="20000")
    env.pop("OPENSCAD", None)
    env["LOCALAPPDATA"] = tempfile.mkdtemp(prefix="casestudio-")   # not the user's settings
    subprocess.run([os.path.join(APP, "CaseStudio.exe"), "--port", "8799"], env=env, timeout=180)
    if not os.path.exists(out + ".txt"):
        sys.exit("Self-test failed: the window did not report back.")
    result = json.loads(open(out + ".txt").read())
    print(result, "screenshot:", out)
    if not (result.get("webgl2") and "Rendered" in (result.get("status") or "")):
        sys.exit("Self-test failed.")


NOTICE = """Case Studio - standalone build

This folder bundles third-party software, each under its own licence:

  openscad\\        OpenSCAD, GNU General Public License v2 or later.
                   Version 2026.12.19, unmodified. Its exact source:
                   https://github.com/openscad/openscad/tree/c942675e
  _internal\\PySide6 Qt for Python and Qt WebEngine (Chromium), GNU LGPL v3.
                   Version 6.12.1, unmodified. Its source:
                   https://download.qt.io/official_releases/qt/6.12/6.12.1/
                   https://download.qt.io/official_releases/QtForPython/
  _internal\\       Python, Python Software Foundation License.
                   Source: https://www.python.org

Licence texts: https://www.gnu.org/licenses/  and  https://docs.python.org/3/license.html
"""


def package():
    with open(os.path.join(APP, "NOTICE.txt"), "w", encoding="utf-8", newline="\r\n") as fh:
        fh.write(NOTICE)
    step("Zip")
    z = shutil.make_archive(os.path.join(DIST, "CaseStudio"), "zip", DIST, "CaseStudio")
    print(z, "%.0f MB" % (os.path.getsize(z) / 1e6))


def swap():
    """Replace the previous build. A copy that is still open is left alone."""
    step("Swap in")
    live, old = os.path.join(FINAL, "CaseStudio"), os.path.join(FINAL, "_old")
    shutil.rmtree(old, ignore_errors=True)
    os.replace(os.path.join(DIST, "CaseStudio.zip"), os.path.join(FINAL, "CaseStudio.zip"))
    try:
        if os.path.exists(live):
            os.rename(live, old)      # fails, changing nothing, while it is open
    except OSError:
        sys.exit("Case Studio is open. The new zip is ready, and the new app is in\n%s\n"
                 "Close Case Studio, then run: python build_standalone.py --swap" % APP)
    os.rename(APP, live)
    shutil.rmtree(old, ignore_errors=True)
    shutil.rmtree(DIST, ignore_errors=True)
    print("ready:", live)


if __name__ == "__main__":
    if "--swap" in sys.argv:
        live_zip = os.path.join(DIST, "CaseStudio.zip")
        if not os.path.exists(APP):
            sys.exit("No finished build is waiting.")
        if not os.path.exists(live_zip):
            shutil.copy2(os.path.join(FINAL, "CaseStudio.zip"), live_zip)
        swap()
        sys.exit()
    build()
    copy_openscad()
    trim()
    selftest()
    package()
    swap()
