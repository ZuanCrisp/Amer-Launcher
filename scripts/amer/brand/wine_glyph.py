"""The one-colour wine glass: header logo, startup splash, preset cards and the F9 overlay.

  python wine_glyph.py          print the SVG path (viewBox 588 545 360 363, VODKA's logo box)
  python wine_glyph.py --table  print WINE_GLYPH for overlay_title.py

One closed path of exactly 18 edges, because it replaces VODKA's 18-edge "V" in vodka.exe byte for
byte. An edge is (0, x, y, 0, 0) for a line or (1, control x, control y, x, y) for a curve. The path is
in launcher/index.html, src/shell.ts and src/pages/settings/graphics-top.ts of every patch, and the
table in ../overlay_title.py: change them together. The coloured app icon is icon.svg.
"""
import math
import sys

UPRIGHT = [
    (0, 650, 616, 0, 0), (1, 640, 782, 748, 802), (0, 748, 842, 0, 0), (1, 742, 852, 694, 868), (0, 842, 868, 0, 0),
    (1, 794, 852, 788, 842), (0, 788, 802, 0, 0), (1, 896, 782, 886, 616), (0, 866, 616, 0, 0), (0, 864, 672, 0, 0),
    (1, 822, 690, 800, 634), (0, 792, 560, 0, 0), (1, 832, 612, 796, 616), (1, 760, 612, 792, 560), (0, 800, 634, 0, 0),
    (1, 776, 700, 734, 690), (1, 694, 682, 671, 702), (0, 670, 616, 0, 0),
]


def tilt(x, y, a=math.radians(-8), cx=768, cy=728):
    return (round(cx + (x - cx) * math.cos(a) - (y - cy) * math.sin(a)),
            round(cy + (x - cx) * math.sin(a) + (y - cy) * math.cos(a)))


GLYPH = [(k, *tilt(a, b), *((0, 0) if k == 0 else tilt(c, d))) for k, a, b, c, d in UPRIGHT]
assert len(GLYPH) == 18

if __name__ == "__main__":
    if "--table" in sys.argv:
        for i in range(0, 18, 4):
            print("    " + ", ".join(str(e) for e in GLYPH[i:i + 4]) + ",")
    else:
        print("".join(f"M{a} {b}" if i == 0 else f"L{a} {b}" if k == 0 else f"Q{a} {b} {c} {d}"
                      for i, (k, a, b, c, d) in enumerate(GLYPH)) + "Z")
