"""Liest eine .skraw-Datei zurück in Felder: Kopf, Ecken, Dreiecke und Werkstoff je Dreieck"""

import json
import struct

import numpy as np


def lies(f):
    """h Kopf, P Lage, N Normale, uv, col Farbe, J und W Knochen und Gewichte, T Dreiecke, M Werkstoff, tan Tangente"""
    with open(f, "rb") as d:
        b = d.read()
    n = struct.unpack("<I", b[4:8])[0]
    h = json.loads(b[8 : 8 + n])
    v, t, o = h["verts"], h["tris"], 8 + n

    def feld(art, k, c):
        nonlocal o
        a = np.frombuffer(b, art, k * c, o).reshape(k, c).copy()
        o += a.nbytes
        return a

    m = dict(h=h, P=feld("<f4", v, 3), N=feld("<f4", v, 3), uv=feld("<f4", v, 2), col=feld("u1", v, 4))
    if h["skinned"]:
        m["J"] = feld("u1", v, 4)
        m["W"] = feld("u1", v, 4)
    m["T"] = feld("<u4", t, 3)
    m["M"] = feld("<u4", t, 1)[:, 0]
    if h.get("tangents"):
        m["tan"] = feld("<f4", v, 4)
    return m
