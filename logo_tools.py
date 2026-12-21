"""Lid logos for Case Studio: store an uploaded image, turn a PNG/JPG into an
SVG outline OpenSCAD can import, and measure the artwork's real proportions.

Tracing follows pixel edges exactly (no curve fitting), so the outline can
never cross itself. Diagonal-only pixel contacts are filled in first: where
two shapes would touch at a single corner the extruded solid would have an
edge shared by four faces, which slicers reject.
"""
import hashlib
import io
import os
import re

import numpy as np
from PIL import Image, ImageFilter, ImageOps

MAX_UPLOAD = 10 * 1024 * 1024
TRACE_SIZE = 400          # longest side, in pixels, that a raster is traced at
ID_RE = re.compile(r"^[0-9a-f]{16}\.(svg|png)$")


class LogoError(Exception):
    pass


def store(data, folder):
    """Save an upload. SVG is kept as is; any raster becomes a PNG.
    Returns (id, kind)."""
    if len(data) > MAX_UPLOAD:
        raise LogoError("Images up to 10 MB only.")
    head = data[:2048].lstrip().lower()
    os.makedirs(folder, exist_ok=True)
    digest = hashlib.sha256(data).hexdigest()[:16]
    if head.startswith(b"<?xml") or head.startswith(b"<svg") or b"<svg" in head:
        name = digest + ".svg"
        with open(os.path.join(folder, name), "wb") as fh:
            fh.write(data)
        return name, "svg"
    try:
        img = Image.open(io.BytesIO(data))
        img.load()
    except Exception:
        raise LogoError("That file is not an image I can read. Use SVG, PNG or JPG.")
    name = digest + ".png"
    img.save(os.path.join(folder, name), "PNG")
    return name, "raster"


def path_for(folder, logo_id):
    if not isinstance(logo_id, str) or not ID_RE.match(logo_id):
        raise LogoError("Unknown logo.")
    path = os.path.join(folder, logo_id)
    if not os.path.exists(path):
        raise LogoError("That logo is no longer stored; upload it again.")
    return path


def mask(path, threshold=0.5, invert=False):
    """Boolean array, True where the logo is. A PNG with real transparency
    uses its alpha; anything else uses darkness against the threshold."""
    img = Image.open(path)
    img = ImageOps.exif_transpose(img)
    scale = TRACE_SIZE / max(img.size)
    size = (max(1, round(img.width * scale)), max(1, round(img.height * scale)))
    if img.mode in ("RGBA", "LA", "PA") or "transparency" in img.info:
        alpha = img.convert("RGBA").getchannel("A")
        if np.mean(np.asarray(alpha) < 128) > 0.02:
            a = alpha.resize(size, Image.LANCZOS).filter(ImageFilter.MedianFilter(3))
            m = np.asarray(a) >= 128
            return ~m if invert else m
        img = img.convert("RGBA")
        bg = Image.new("RGBA", img.size, "white")
        img = Image.alpha_composite(bg, img)
    g = img.convert("L").resize(size, Image.LANCZOS).filter(ImageFilter.MedianFilter(3))
    m = np.asarray(g) < threshold * 255
    return ~m if invert else m


def no_diagonal_contacts(m):
    """Fill one pixel of every 2x2 checkerboard so no two regions (or a
    region and a hole) meet at a single corner."""
    m = m.copy()
    while True:
        a, b, c, d = m[:-1, :-1], m[:-1, 1:], m[1:, :-1], m[1:, 1:]
        diag1 = a & d & ~b & ~c          # X. / .X
        diag2 = b & c & ~a & ~d          # .X / X.
        if not (diag1.any() or diag2.any()):
            return m
        r, c_ = np.nonzero(diag1)
        m[r, c_ + 1] = True
        r, c_ = np.nonzero(diag2)
        m[r, c_] = True


def trace(m):
    """Closed outlines along pixel edges, each a list of (x, y) corners, with
    straight runs merged. Outlines go clockwise round solid and anticlockwise
    round holes (y down), so either SVG fill rule gives the same shape."""
    m = np.pad(no_diagonal_contacts(m), 1)
    h, w = m.shape
    nxt = {}
    rows, cols = np.nonzero(m)
    for r, c in zip(rows.tolist(), cols.tolist()):
        if not m[r - 1, c]:
            nxt[(c, r)] = (c + 1, r)
        if not m[r, c + 1]:
            nxt[(c + 1, r)] = (c + 1, r + 1)
        if not m[r + 1, c]:
            nxt[(c + 1, r + 1)] = (c, r + 1)
        if not m[r, c - 1]:
            nxt[(c, r + 1)] = (c, r)
    loops = []
    while nxt:
        start, p = next(iter(nxt.items()))
        del nxt[start]
        loop = [start]
        while p != start:
            loop.append(p)
            p = nxt.pop(p)
        # merge straight runs
        out = []
        n = len(loop)
        for i in range(n):
            a, b, c = loop[i - 1], loop[i], loop[(i + 1) % n]
            if (b[0] - a[0]) * (c[1] - b[1]) != (b[1] - a[1]) * (c[0] - b[0]):
                out.append(b)
        if len(out) >= 4:
            loops.append(out)
    return loops


def raster_svg(path, threshold, invert):
    """Trace a stored raster. Returns (svg text, height / width)."""
    m = mask(path, threshold, invert)
    if not m.any():
        raise LogoError("Nothing to trace: move the threshold, or turn Invert on or off.")
    if m.all():
        raise LogoError("The whole image traced as solid: move the threshold, or toggle Invert.")
    rows, cols = np.nonzero(m)
    aspect = (rows.max() - rows.min() + 1) / (cols.max() - cols.min() + 1)
    d = " ".join("M" + " L".join("%d %d" % p for p in loop) + " Z" for loop in trace(m))
    h, w = m.shape
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %d %d" width="%d" height="%d">'
           '<path fill-rule="evenodd" d="%s"/></svg>' % (w + 2, h + 2, w + 2, h + 2, d))
    return svg, float(aspect)
