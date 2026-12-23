"""Rasenstücke: viele Büschel von Poly Haven in einem Netz. python art/labor/gelaende/wiese.py

Ein einzelnes Büschel verliert in der Ferne seine Halme. Ab 200 losen Halmen legt das Aufbereiten je zwei zu einem
breiteren zusammen, die Wiese bleibt dicht. Deshalb nur Büschel, deren Teile höchstens 60 Dreiecke haben."""

import json
import os
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "licht"))
from form import ZIEL, Part, schreibe

LANG = ["geometrie_grass_medium_01_mid_" + k for k in "abc"]
BREIT = ["geometrie_grass_medium_02_" + k for k in "abc"]


def lies(name):
    """Ein Netz ohne Knochen mit einem Material"""
    with open(os.path.join(ZIEL, name + ".skraw"), "rb") as f:
        b = f.read()
    n = struct.unpack("<I", b[4:8])[0]
    kopf, o = json.loads(b[8 : 8 + n]), 8 + n
    ecken, felder = kopf["verts"], []
    for zahl, art in ((3, "<f4"), (3, "<f4"), (2, "<f4"), (4, "u1")):
        felder.append(np.frombuffer(b, art, ecken * zahl, o).reshape(-1, zahl))
        o += felder[-1].nbytes
    tris = np.frombuffer(b, "<u4", kopf["tris"] * 3, o).reshape(-1, 3)
    pos, nrm, uv, col = felder
    return Part(kopf["materials"][0], pos, nrm, tris, uv, col / 255.0)


def stueck(name, saat, arten, zahl, radius, gross):
    z = np.random.default_rng(saat)
    orte, teile = [], []
    while len(orte) < zahl:
        # Bester aus acht Würfen: gleichmäßig, ohne Raster
        w, r = z.uniform(0, 2 * np.pi, 8), radius * np.sqrt(z.uniform(0, 1, 8))
        p = np.stack([r * np.cos(w), r * np.sin(w)], 1)
        fern = [min([np.hypot(*(q - o)) for o in orte], default=1) for q in p]
        orte.append(p[int(np.argmax(fern))])
    for x, y in orte:
        t = lies(arten[z.integers(len(arten))])
        w, s, neig = z.uniform(0, 2 * np.pi), z.uniform(*gross), z.normal(0, 0.12, 2)
        # Am Rand niedriger, damit das Stück keinen Umriss hat
        s *= 1 - 0.3 * (np.hypot(x, y) / radius) ** 2
        c, k = np.cos(w), np.sin(w)
        dreh = np.array([[c, 0, k], [0, 1, 0], [-k, 0, c]])
        pos = t.pos @ dreh.T * [s, s * z.uniform(0.85, 1.2), s]
        pos[:, 0] += x + neig[0] * pos[:, 1]
        pos[:, 2] += y + neig[1] * pos[:, 1]
        col = t.col.copy()
        col[:, 2] = np.clip(col[:, 2] + z.normal(0, 0.12), 0, 1)
        teile.append(Part(t.mat, pos, t.nrm @ dreh.T, t.tris, t.uv, col))
    schreibe(name, teile)


if __name__ == "__main__":
    stueck("gelaende_grass_a", 1, LANG + BREIT, 15, 0.7, (1.9, 3.1))
    stueck("gelaende_grass_b", 2, LANG, 13, 0.65, (2.1, 3.4))
    stueck("gelaende_grass_c", 3, BREIT + LANG[1:], 16, 0.72, (1.7, 2.8))
    stueck("gelaende_turf", 4, LANG[1:] + BREIT, 12, 0.6, (1.2, 2.0))
