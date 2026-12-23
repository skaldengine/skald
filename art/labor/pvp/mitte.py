"""Rückt geholte Modelle, deren Ursprung irgendwo liegt, auf die Mitte ihres Fußes. Mehrfach laufen lassen schadet nicht
python art/labor/pvp/mitte.py"""

import json
import os
import struct

import numpy as np

import mensch  # noqa: F401  (setzt den Suchpfad auf art/)
from orte import ROOT


def mitte(name):
    f = os.path.join(ROOT, "games", "labor", "models", "pvp_%s.skraw" % name)
    b = bytearray(open(f, "rb").read())
    n = struct.unpack("<I", b[4:8])[0]
    h = json.loads(b[8 : 8 + n])
    a, k = 8 + n, h["verts"] * 12
    P = np.frombuffer(bytes(b[a : a + k]), "<f4").reshape(-1, 3).copy()
    lo, hi = P.min(0), P.max(0)
    P -= [(lo[0] + hi[0]) / 2, lo[1], (lo[2] + hi[2]) / 2]
    b[a : a + k] = P.astype("<f4").tobytes()
    open(f + ".neu", "wb").write(b)
    os.replace(f + ".neu", f)
    print(name, [k for k in h if k not in ("mats", "parts")])


for n in "compressor crate hand_truck power_box welding_cart barrier barrier_02 trash_can flood_lights".split():
    mitte(n)
