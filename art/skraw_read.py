import json
import struct

import numpy as np


def lies(f):
    with open(f, "rb") as d:
        b = d.read()
    n = struct.unpack("<I", b[4:8])[0]
    h = json.loads(b[8 : 8 + n])
    v, t, o = h["verts"], h["tris"], 8 + n

    def field(art, k, c):
        nonlocal o
        a = np.frombuffer(b, art, k * c, o).reshape(k, c).copy()
        o += a.nbytes
        return a

    m = dict(h=h, P=field("<f4", v, 3), N=field("<f4", v, 3), uv=field("<f4", v, 2), col=field("u1", v, 4))
    if h["skinned"]:
        m["J"] = field("u1", v, 4)
        m["W"] = field("u1", v, 4)
    m["T"] = field("<u4", t, 3)
    m["M"] = field("<u4", t, 1)[:, 0]
    if h.get("tangents"):
        m["tan"] = field("<f4", v, 4)
    return m
