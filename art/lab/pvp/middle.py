import json
import os
import struct

import numpy as np

import human
from places import ROOT


def middle(name):
    f = os.path.join(ROOT, "tests", "lab", "models", "pvp_%s.skraw" % name)
    b = bytearray(open(f, "rb").read())
    n = struct.unpack("<I", b[4:8])[0]
    h = json.loads(b[8 : 8 + n])
    a, k = 8 + n, h["verts"] * 12
    P = np.frombuffer(bytes(b[a : a + k]), "<f4").reshape(-1, 3).copy()
    lo, hi = P.min(0), P.max(0)
    P -= [(lo[0] + hi[0]) / 2, lo[1], (lo[2] + hi[2]) / 2]
    b[a : a + k] = P.astype("<f4").tobytes()
    open(f + ".new", "wb").write(b)
    os.replace(f + ".new", f)
    print(name, [k for k in h if k not in ("mats", "parts")])


for n in "compressor crate hand_truck power_box welding_cart barrier barrier_02 trash_can flood_lights".split():
    middle(n)
