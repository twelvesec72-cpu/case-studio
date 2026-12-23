"""Builds the three files to upload to MakerWorld, each complete in itself.

    python makerworld/build.py

The canister and the bin are written in src/. The case is ../hinged_case.scad with
what MakerWorld does differently changed, so edit that file, not case.scad.
"""
import os, re
from fontTools.ttLib import TTFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
read = lambda *p: open(os.path.join(*p), encoding="utf-8").read()
KEYS = "".join(chr(c) for c in list(range(32, 127)) + list(range(161, 256)) if c != 173)


def tables():
    out = ['KEYS = "' + KEYS.replace("\\", "\\\\").replace('"', '\\"') + '";']
    for name, file in (("BOLD", "LiberationSans-Bold"), ("REGULAR", "LiberationSans-Regular")):
        f = TTFont(os.path.join(ROOT, "app", "assets", "fonts", file + ".ttf"))
        cmap, glyf, hmtx, em = f.getBestCmap(), f["glyf"], f["hmtx"], f["head"].unitsPerEm
        row = []
        for ch in KEYS:
            g = glyf[cmap[ord(ch)]]
            row.append("[%d,%d,%d]" % tuple(round(1000 * v / em) for v in (hmtx[cmap[ord(ch)]][0], getattr(g, "yMin", 0) or 0, getattr(g, "yMax", 0) or 0)))
        out.append(f"{name} = [{','.join(row)}];")
    return "\n".join(out)


def treads(case):
    t = re.search(r"^treads = \[.*?^tread = ", case, re.S | re.M).group(0).rsplit("tread = ", 1)[0]
    # Leave out the third number, the thinnest lug, which is not needed here.
    return re.sub(r'(\["[a-z ]+", [\d.]+, [\d.]+), [\d.]+, \[', r"\1, [", t).rstrip()


def sub(s, pairs):
    for a, b in pairs:
        assert s.count(a) == 1, (s.count(a), a)
        s = s.replace(a, b)
    return s


def makerworld_case(case, letters):
    """hinged_case.scad, starting on what prints, without text measuring, and with
    MakerWorld's own ways to pick colours and upload a logo."""
    fonts = letters[letters.index("KEYS ="):letters.index("// Text about the origin")]
    fonts = fonts.replace('Font == "Sans"', 'Text_font == "Sans"')
    case = sub(case, [
        ('Logo_file = "";', '// Switch on, then upload an SVG in place of default.svg\nUse_logo = false;\nLogo_file = "default.svg";'),
        ("has_logo = Logo_file != \"\";", "has_logo = Use_logo;"),
        ('Text_font = "Sans Bold"; // [Sans Bold, Sans, Serif Bold, Mono Bold]', 'Text_font = "Sans Bold"; // [Sans Bold, Sans]'),
        ("text_tm = has_text ? textmetrics(Lid_text, size = Text_size, font = text_font) : undef;", "text_w0 = text_wide(Lid_text, Text_size);      // unrotated, at Text_size"),
        ("text_w0 = has_text ? text_tm.size[0] : 0;      // unrotated, at Text_size\n", ""),
        ("text_h0 = has_text ? text_tm.size[1] : 0;", "text_h0 = text_high(Lid_text, Text_size);"),
        ("""    translate([-text_tm.position[0] - text_w0 / 2, -text_tm.position[1] - text_h0 / 2])
        text(Lid_text, size = Text_size, font = text_font);""", """    translate([0, -text_low(Lid_text, Text_size) - text_h0 / 2])
        text(Lid_text, size = Text_size, font = text_font, halign = "center");"""),
        ("// Lid text. textmetrics() gives the exact box round the letters, so the\n// text can be centred on its spot and the lid-top pattern kept clear of it.\n",
         "// Lid text. Its box is worked out from the letters' widths, so the text can be\n// centred on its spot and the lid-top pattern kept clear of it.\n"),
        ("// Letters centred on the origin (textmetrics' box, not the baseline), shrunk", "// Letters centred on the origin, by their own box, shrunk"),
        ("// The letters, centred on their spot (textmetrics' box, not the baseline).\n", ""),
        ('text_font = Text_font == "Sans" ? "Liberation Sans"\n          : Text_font == "Serif Bold" ? "Liberation Serif:style=Bold"\n          : Text_font == "Mono Bold" ? "Liberation Mono:style=Bold"\n          : "Liberation Sans:style=Bold";\n', fonts),
        ('// An SVG file to put on the lid top, e.g. "logo.svg" beside this file. Leave\n// empty for none. (Case Studio also takes PNG and JPG and traces them for you.)\n', ""),
        ("// Height / width of the SVG's artwork. Case Studio measures this for you.\n", "// The artwork's height divided by its width\n"),
        ("Pockets = [[", "Pockets_text = 0; // [0:0]\nPockets = [["),
        ('// with Part = assembly'.replace("with", "With"), '// With Part = assembly'),
    ])
    case = case.replace("Pockets_text = 0; // [0:0]\n", "")
    # Print first: the plate is what opens.
    old = re.search(r'^/\* \[Output\] \*/\nPart = "assembly";[^\n]*\n', case, re.M).group(0)
    case = sub(case, [(old, "")])
    head = case.index("/* [Size] */")
    case = """// Hinged storage case with a snap latch, or a press-fit lid. Units: mm.
// Part of Case Studio. MIT licence.
//
// Sizes are INSIDE dimensions: what has to fit. Nothing needs supports.
// The hinge and latch turn on M3 socket head screws with hex nuts, or on
// printed pins; press-fit needs neither.

/* [Make] */
// What to make. The assembly is only for looking at
Part = "case"; // [case:Case with lid and latch, base:Base, lid:Lid, latch:Latch, insert:Insert, tray:Tray, pins:Printed pins, text:Lid inlay only, assembly:Assembly preview]

""" + case[head:]
    case = sub(case, [("/* [Hardware] */", """/* [Colors] */
Base_color = "#3B3F44"; // color
Lid_color = "#5F7F5A"; // color
Latch_color = "#C9A227"; // color
Inside_color = "#D08A3C"; // color
Inlay_color = "#ECE6D6"; // color

/* [Hardware] */"""), ("/* [Hidden] */", "/* [Preview] */\n" + "/* [Hidden] */")])
    preview = re.search(r"^// Lid angle in the assembly preview only\n.*?^Resolution = [^\n]*\n", case, re.S | re.M).group(0)
    case = sub(case, [(preview, ""), ("/* [Preview] */\n", "/* [Preview] */\n" + preview)])
    for a, b in (("3b3f44", "Base"), ("5f7f5a", "Lid"), ("c9a227", "Latch"), ("d08a3c", "Inside"), ("b5502f", "Latch"), ("ece6d6", "Inlay")):
        case = case.replace(f'color("#{a}")', f"color({b}_color)")
    a = case.index('if (Part == "assembly") assembly();')
    return case[:a] + """// Everything that goes with the base or the lid, laid out to fit a small bed.
module lid_set() { color(Lid_color) print_lid(); if (any_inlay) color(Inlay_color) print_text(); }
module base_set() { color(Base_color) print_base(); if (side_inlay) color(Inlay_color) base_inlay_part(); }
room = 6;
beside = 2 * Wo + 50 <= 240;                     // is there room for the insert or tray too?
if (!beside && (Include_tray || Include_insert)) echo("The insert or tray does not fit beside the case: choose it under Make and print it on its own.");
base_y0 = nl > 0 ? yl - kr : -Do / 2;            // how far base and lid reach
base_y1 = nh > 0 ? yh + kr : Do / 2;
module everything() {
    translate([0, room / 2 - base_y0, 0]) base_set();
    // Turned over, the lid's front faces the other way.
    translate([0, -room / 2 + base_y0, 0]) lid_set();
    // Latches and pins down the right-hand side.
    for (i = [0 : 1 : nl - 1]) translate([Wo / 2 + 20, 20 + i * 35, 0]) color(Latch_color) print_latch();
    if (pins) translate([Wo / 2 + 20, -30, 0]) color(Latch_color) rotate(90) print_pins();
    if (use_insert && beside) translate([-Wo - 10, 0, 0]) color(Inside_color) print_insert();
    if (Include_tray && beside) translate([-Wo - 10, 0, 0]) color(Inside_color) print_tray();
}
if (Part == "assembly") assembly();
else if (Part == "base") base_set();
else if (Part == "lid") lid_set();
else if (Part == "latch" && nl > 0) color(Latch_color) print_latch();
else if (Part == "insert" && Include_insert && !Include_tray) color(Inside_color) print_insert();
else if (Part == "tray" && Include_tray) color(Inside_color) print_tray();
else if (Part == "pins" && pins) color(Latch_color) print_pins();
else if (Part == "text" && (any_inlay || side_inlay)) color(Inlay_color) { if (any_inlay) print_text(); else base_inlay_part(); }
else everything();
"""


def main():
    case = read(ROOT, "hinged_case.scad")
    letters = read(HERE, "src", "letters.scad").replace("//@TABLES@", tables())
    textures = read(HERE, "src", "textures.scad").replace("//@TREADS@", treads(case))
    done = {}
    for name in ("canister", "bin"):
        p = os.path.join(HERE, "src", name + ".scad")
        if os.path.exists(p):
            done[name] = sub(read(p), [("//@LETTERS@", letters), ("//@TEXTURES@", textures)])
    done["case"] = makerworld_case(case, letters)
    for name, s in done.items():
        open(os.path.join(HERE, name + ".scad"), "w", encoding="utf-8", newline="\n").write(s)
        print(name + ".scad", len(s))


main()
