"""Die Höhle der Quelle: Fels, Boden, Arena, Drachengerippe, Bauten, Lichter. Die Szene selbst schreibt hoehle_szene.py.
python art/hoehle.py [huelle] [grund] [hoehen] [platten] [stein] [bau] [gerippe] [zier] [stoffe] [scans]
[szene]      LAUT=1 rechnet auf allen freigegebenen Kernen"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import hoehle
import hoehle_dinge
import hoehle_ring

if __name__ == "__main__":
    A = sys.argv[1:] or [
        "scans",
        "hoehen",
        "huelle",
        "grund",
        "backen",
        "platten",
        "stein",
        "bau",
        "gerippe",
        "koepfe",
        "zier",
        "szene",
        "stoffe",
    ]
    for a in A:
        if a == "szene":
            import hoehle_szene

            hoehle_szene.szene()
        else:
            # Jeder Schritt ist eine Funktion in einem dieser drei Pakete
            woher = next(m for m in (hoehle, hoehle_dinge, hoehle_ring) if hasattr(m, a))
            getattr(woher, a)()
