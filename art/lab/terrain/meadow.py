import json
import os
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "light"))
from form import TARGET, Part, emit

LONG = ["geometry_grass_medium_01_mid_" + k for k in "abc"]
WIDE = ["geometry_grass_medium_02_" + k for k in "abc"]


def lies(name):
    with open(os.path.join(TARGET, name + ".skraw"), "rb") as f:
        b = f.read()
    n = struct.unpack("<I", b[4:8])[0]
    head, o = json.loads(b[8 : 8 + n]), 8 + n
    corners, fields = head["verts"], []
    for number, art in ((3, "<f4"), (3, "<f4"), (2, "<f4"), (4, "u1")):
        fields.append(np.frombuffer(b, art, corners * number, o).reshape(-1, number))
        o += fields[-1].nbytes
    tris = np.frombuffer(b, "<u4", head["tris"] * 3, o).reshape(-1, 3)
    pos, nrm, uv, col = fields
    return Part(head["materials"][0], pos, nrm, tris, uv, col / 255.0)


def piece(name, sowing, sorts, number, radius, big):
    z = np.random.default_rng(sowing)
    places, parts = [], []
    while len(places) < number:
        w, r = z.uniform(0, 2 * np.pi, 8), radius * np.sqrt(z.uniform(0, 1, 8))
        p = np.stack([r * np.cos(w), r * np.sin(w)], 1)
        fern = [min([np.hypot(*(q - o)) for o in places], default=1) for q in p]
        places.append(p[int(np.argmax(fern))])
    for x, y in places:
        t = lies(sorts[z.integers(len(sorts))])
        w, s, lean = z.uniform(0, 2 * np.pi), z.uniform(*big), z.normal(0, 0.12, 2)
        s *= 1 - 0.3 * (np.hypot(x, y) / radius) ** 2
        c, k = np.cos(w), np.sin(w)
        turn = np.array([[c, 0, k], [0, 1, 0], [-k, 0, c]])
        pos = t.pos @ turn.T * [s, s * z.uniform(0.85, 1.2), s]
        pos[:, 0] += x + lean[0] * pos[:, 1]
        pos[:, 2] += y + lean[1] * pos[:, 1]
        col = t.col.copy()
        col[:, 2] = np.clip(col[:, 2] + z.normal(0, 0.12), 0, 1)
        parts.append(Part(t.mat, pos, t.nrm @ turn.T, t.tris, t.uv, col))
    emit(name, parts)


if __name__ == "__main__":
    piece("terrain_grass_a", 1, LONG + WIDE, 15, 0.7, (1.9, 3.1))
    piece("terrain_grass_b", 2, LONG, 13, 0.65, (2.1, 3.4))
    piece("terrain_grass_c", 3, WIDE + LONG[1:], 16, 0.72, (1.7, 2.8))
    piece("terrain_turf", 4, LONG[1:] + WIDE, 12, 0.6, (1.2, 2.0))
