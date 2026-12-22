"""Alle Oberflächen von Skald/Winterwacht, komplett aus Mathematik erzeugt (keine Fotos, keine KI-Bilder).
Jeder Satz: Farbe, Höhe, Normale, Verdeckung/Rauheit/Metall, optional Maske. Alles kachelt nahtlos.
Aufruf: python art/textures.py [name ...]   (ohne Namen: alle)
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import time

from textures import ALL

if __name__ == "__main__":
    want = sys.argv[1:]
    for f in ALL:
        if not want or f.__name__ in want:
            t = time.time()
            f()
            print(f.__name__, "%.1fs" % (time.time() - t), flush=True)
