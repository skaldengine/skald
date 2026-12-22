"""Orun, Wächter der Quelle, in zwei Fassungen: 1 = orun.skraw (mit Maske), 2 = orun_zorn.skraw (zerschlagen,
glühend). Gleiche Knochen.
python art/orun.py [1|2] [Teile neu … | alle]     bild davor = Vorschau ohne Grafikkarte
Von null: python art/orun_tex.py, python art/orun_tuch.py, python art/orun.py 1, python art/orun.py 2,
python art/glefe.py"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys

from orun.vorschau import bild
from orun.zusammenbau import bau, sammeln

if __name__ == "__main__":
    a = sys.argv[1:]
    z = 1 if "2" in a else 0
    a = [x for x in a if x not in ("1", "2")]
    if "bild" in a:
        a.remove("bild")
        sammeln(z, a)
        bild(z, "o%d_rund" % (z + 1), a=6.4, y=1.2, fov=24)
    else:
        bau(z, a)
