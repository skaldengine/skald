"""Höhe des Geländes aus tal.hgt und der Würfel für alles, was die Welt füllt"""

import struct

import numpy as np
from orte import ROOT


def _hgt():
    b = open(ROOT + "/cache/art/tal.hgt", "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    return np.frombuffer(b, "<f4", n * n, 16).reshape(n, n)


HG = _hgt()
hoehe = lambda x, z: float(HG[int(np.clip((x + 200) * 4, 0, 1600)), int(np.clip((z + 200) * 4, 0, 1600))])
RU = np.random.RandomState(77)
u_ = RU.uniform
