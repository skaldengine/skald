"""Modelle des Abrisshofs. python art/labor/physik/bau.py [name …]   schreibt games/labor/models/physik_*.skraw"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from geraet import *
from haus import haus, steg
from kram import *
from mauern import *
from tuecher import *
from skraw import write
from weich import *

ZIEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "games", "labor", "models")


ALLE = {
    "wand": wand,
    "turm": turm,
    "boden": boden,
    "geruest": geruest,
    "fass": fass,
    "kiste": kiste,
    "krug0": lambda: krug(0, 1),
    "krug1": lambda: krug(1, 2),
    "krug2": lambda: krug(2, 3),
    "glied": glied,
    "brett0": lambda: brett(0),
    "brett1": lambda: brett(1),
    "tau": tau,
    "katapult": katapult,
    "arm": arm,
    "kugel": kugel,
    "glocke": glocke,
    "galgen": galgen,
    "tisch": tisch,
    "karren": karren,
    "rad": lambda: rad(0, 0, 0),
    "lampe": lampe,
    "mast": lambda: mast(4.6),
    "bannermast": bannermast,
    "stange": lambda: [stab((0, -0.25, 0), (0, 1.1, 0), 0.034, 41)],
    "stange_hoch": lambda: [stab((0, -0.25, 0), (0, 2.3, 0), 0.04, 42)],
    "pfeiler": pfeiler,
    "mast_kurz": lambda: mast(2.3, False),
    "banner": banner,
    "fahne": fahne,
    "tischtuch": tischtuch,
    "zelt": zelt,
    "pflaster": pflaster,
    "schild": schild,
    "sack": strohsack,
    "leder": lederball,
    "haus": haus,
    "steg": steg,
}

if __name__ == "__main__":
    namen = sys.argv[1:] or list(ALLE)
    if namen[0].startswith("ab="):  # alles ab diesem Namen
        namen = list(ALLE)[list(ALLE).index(namen[0][3:]) :]
    for name in namen:
        write(os.path.join(ZIEL, f"physik_{name}.skraw"), ALLE[name]())
