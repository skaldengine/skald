"""Macht aus dem schlanken weißen Drachen ein schweres, altes Tier: neuer Leib mit Schultern, Rippen, Bauch und Keulen,
eigene Schuppenreihen, Lücken mit Narben, größerer Kopf und größere Beine, dunkler Rücken, Schmutz. Arbeitet auf dem
geholten Rohnetz (art/drache.py legt es ab).
LAUT=1 python art/drache_schwer.py [netz] [texturen]      liest cache/roh/drache_roh.skraw, schreibt
cache/art/models/drache.skraw"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import shutil

import drache_schwer
from drache_schwer import ART, ROH

if __name__ == "__main__":
    for n in ("d_schuppe", "d_bauch"):
        for k in ("base", "norm", "orm", "height"):
            z = os.path.join(ROH, f"{n}_{k}.png")
            if not os.path.exists(z):
                shutil.copy2(os.path.join(ART, "textures", f"{n}_{k}.png"), z)
    for a in sys.argv[1:] or ["texturen", "netz"]:
        getattr(drache_schwer, a)()
