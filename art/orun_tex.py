"""Oberflächen für Orun: Jade, Gold, Grünspan, Knochen, Haut, Seide, Banner, Zettel; dazu umgesetzte
CC0-Scans (Rinde, Moos, Sinter, Leinen).
python art/orun_tex.py [name …]   Farben linear, Höhen 0..1"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import textures as X
from orte import ROOT
from orun.tex import ALLE

if __name__ == "__main__":
    import time
    from PIL import Image

    for f in ALLE:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]:
            t = time.time()
            f()
            print(f.__name__, "%.1f s" % (time.time() - t), flush=True)
    c = Image.new("RGB", (2000, 1500))
    for i, f in enumerate(ALLE):
        p = os.path.join(X.OUT, f.__name__ + "_base.png")
        if os.path.exists(p):
            c.paste(Image.open(p).convert("RGB").resize((500, 500)), (i % 4 * 500, i // 4 * 500))
    c.save(os.path.join(ROOT, "cache", "bilder", "tex.png"))
