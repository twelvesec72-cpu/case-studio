# Case Studio

Design a custom storage case, watch it change in 3D as you go, and download
STLs ready to print.

![Case Studio with a tire-track case](docs/app.png)

Set the inside size you need, pick a lid, add a texture, some text or a logo, and
print. The model is a single parametric [OpenSCAD](https://openscad.org) file;
Case Studio is a friendly page on top of it that runs entirely on your own PC.

## What you can make

### Hinged, with a latch or without

The base, lid and latch are laid out so they print without supports. Hold them
together with M3 screws and nuts, or turn on **Printed pins** for snap-in pins cut
to the right length, with a hex head that sits in the nut pocket.

The latch snaps onto a solid bar that is printed as part of the base, so pulling on
the lid can't swing it open. If you want a firmer click, raise **Latch snap** and
reprint just the latch. With a latch, the base needs to be at least 21 mm tall.

![Printed hinge pins seated in their pockets](docs/pins.png)

### Press-fit

No hinge and no hardware: the lid clicks shut over a small bead.

![A press-fit case with the lid lifted](docs/press-fit.png)

### Fitted inside

Add dividers, or a removable insert with round and rectangular pockets for your
own items.

![An open case with a pocket insert](docs/inside.png)

Or turn on the **lift-out divider tray**: one thin-walled tray that drops in and
lifts out. Pick the columns and rows, then drag over squares to join them into
bigger pockets. They can be any shape, such as an L or a T.

![A lift-out tray with joined pockets](docs/tray.png)

### Text and logos

Put text on the lid or a side, and an SVG, PNG or JPG logo on the lid. Each can be
raised, engraved, or an inlay: a separate part for printing in a second colour.
Both can be rotated, and shrink to fit if they are too big.

![Two-colour lid text and logo](docs/text-logo.png)

### Twelve textures

![The twelve textures](docs/textures.png)

**Tire tracks** come in six treads:

![The six tire treads](docs/tire-treads.png)

Voronoi and topographic have a layout number, so each case can be one of a kind.

## Get started

You need:

- [Python 3](https://www.python.org/downloads/)
- An [OpenSCAD development snapshot](https://openscad.org/downloads.html#snapshots).
  It is far faster than the stable release. Built and tested with 2026.12.19.
- `pip install pillow numpy`

Then:

```
git clone https://github.com/twelvesec72-cpu/case-studio.git
cd case-studio
python case_studio.py
```

Your browser opens with the studio. On Windows you can double-click
`case_studio.cmd` instead. If OpenSCAD is somewhere unusual, set the `OPENSCAD`
environment variable to its full path. Only Windows has been tested.

**Prefer OpenSCAD itself?** Open `hinged_case.scad` and use the Customizer. Every
setting is there.

### Build a standalone Windows app

```
pip install pyinstaller PySide6-Essentials PySide6-Addons PySide6-WebEngine pillow numpy
python build_standalone.py
```

This makes `dist\CaseStudio\CaseStudio.exe`, plus a zip to share. OpenSCAD is
bundled, so it runs on a PC with no Python, OpenSCAD or browser. The folder is
about 620 MB. If Case Studio was open during the build, close it and run
`python build_standalone.py --swap`.

## Printing

**All parts (.zip)** holds every STL, already turned the right way up, a README
with the hardware list, and your design as an OpenSCAD file you can reopen.

| Part | Tips |
| --- | --- |
| Base, lid, latch | No supports. The lid prints top-down. |
| Tray | No supports. If it is tight in the base, raise **Gap to the base wall**. |
| Pins | They lie on a flat side. Use 100% infill, and a brim if they lift. PETG should outlast PLA. |
| Inlays | Load the inlay together with its lid or base as one object, and give it its own filament. |
| Tread plate | The lid top may come out a little rough. Turn off **Pattern on lid top** if so. |

> **Print one pin first.** The latch and printed pins have been test-printed on a small
> box, but printers and filaments vary. If a pin is tight or loose, change
> **Pin looseness**. Not every texture has been test-printed.

## How it works

| File | What it does |
| --- | --- |
| `hinged_case.scad` | The whole model. The page reads its settings from here. |
| `case_studio.py` | Local server: runs OpenSCAD, builds the downloads. |
| `case_studio.html` | The page: settings and 3D view. No outside libraries. |
| `logo_tools.py` | Traces PNG and JPG logos into outlines. |
| `build_standalone.py` | Builds and self-tests the Windows app. |

To add a setting, add it to `hinged_case.scad` with a Customizer comment. It shows
up in the page by itself.

## License

[MIT](LICENSE). The standalone app also bundles OpenSCAD (GPL), Qt (LGPL) and
Python, each under its own license; the build adds a `NOTICE.txt` with the details.
