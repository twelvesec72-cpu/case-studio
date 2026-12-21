# Case Studio

Design a custom 3D-printable container, see it in 3D, and export the STLs.

![Case, closed](docs/preview_closed.png)

- **Lid:** hinged (with or without a latch) or press-fit.
- **Hardware:** M3 screws and nuts, or printed snap-in pins cut to length.
- **Textures:** grooves, honeycomb, diamond, dots, ribs, triangles, basket weave,
  chevron, tread plate, tire tracks (six treads), voronoi and topographic.
- **Text and logos:** on the lid or, for text, the sides. Raised, engraved, or a
  separate inlay for a second colour.
- **Inside:** dividers, or an insert with pockets.

![Textures](docs/textures.png)
![Tire treads: mud terrain, rock crawler, tractor, all terrain, sawtooth, rally](docs/tire-treads.png)

## Run it

Needs Python 3 and a recent [OpenSCAD nightly](https://openscad.org/downloads.html#snapshots)
(2026.12.19 was used here). PNG and JPG logos also need `pip install pillow numpy`.

    python case_studio.py

On Windows, double-click `case_studio.cmd`. To use OpenSCAD on its own, open
`hinged_case.scad` and use its Customizer.

## Build the standalone Windows app

    pip install pyinstaller PySide6-Essentials PySide6-Addons PySide6-WebEngine pillow numpy
    python build_standalone.py

This writes `dist\CaseStudio\CaseStudio.exe` and `dist\CaseStudio.zip`, with
OpenSCAD included, so neither Python nor a browser is needed to run it. If Case
Studio is open during a build, close it and run `python build_standalone.py --swap`.

## Files

| File | What it does |
| --- | --- |
| `hinged_case.scad` | The model. Every setting lives here; the page reads them from it. |
| `case_studio.py` | Local server, app window, and exports. |
| `case_studio.html` | The page: settings and 3D view. |
| `logo_tools.py` | Turns a PNG or JPG logo into outlines. |
| `build_standalone.py` | Builds and self-tests the Windows app. |

The printed pins and the newer textures have been checked as models, but not yet
in a real print.
