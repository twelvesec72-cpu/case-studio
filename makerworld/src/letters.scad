// ------------------------------------------------------------- lettering ---
// Letter widths, bottoms and tops in thousandths of an em, for Liberation Sans.
// Measuring text is still an experimental OpenSCAD feature, so it is done here.
//@TABLES@
text_font = Font == "Sans" ? "Liberation Sans" : "Liberation Sans:style=Bold";
function glyph(c) = let(i = search(c, KEYS)) len(i) > 0 ? (Font == "Sans" ? REGULAR : BOLD)[i[0]] : [700, 0, 730];
function sum(v, i = 0) = i >= len(v) ? 0 : v[i] + sum(v, i + 1);
// Left edge of every letter, and of the end, for text of size s.
function steps(t, s) = let(k = s / 720, w = [for (c = t) glyph(c)[0] * k]) [for (i = 0, x = 0; i <= len(t); x = x + (i < len(t) ? w[i] : 0), i = i + 1) x];
function text_wide(t, s) = len(t) == 0 ? 0 : steps(t, s)[len(t)];
function text_low(t, s) = len(t) == 0 ? 0 : min([for (c = t) glyph(c)[1]]) * s / 720;
function text_high(t, s) = len(t) == 0 ? 0 : max([for (c = t) glyph(c)[2]]) * s / 720 - text_low(t, s);
// Text about the origin, by its own box.
module words(t, s) translate([0, -text_low(t, s) - text_high(t, s) / 2]) text(t, size = s, font = text_font, halign = "center", $fn = 24);
