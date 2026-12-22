"""Grasbüschel zu Flecken zusammengefasst"""

import struct

import numpy as np

from skraw import Part, write
from .verlauf import SPIEL


def lade(name):
    """Liest ein Modell aus games/klamm/models"""
    import json

    f = open(SPIEL + f"models/{name}.skraw", "rb")
    f.read(4)
    (k,) = struct.unpack("<I", f.read(4))
    h = json.loads(f.read(k))
    v, t = h["verts"], h["tris"]
    g = lambda d, n, c: np.frombuffer(f.read(n * c * np.dtype(d).itemsize), d).reshape(n, c)
    P, N, U, C, T = g("<f4", v, 3), g("<f4", v, 3), g("<f4", v, 2), g("u1", v, 4) / 255.0, g("<u4", t, 3)
    M = np.frombuffer(f.read(t * 4), "<u4")
    return P, N, U, C, T, M, h["materials"]


def wiese():
    """Büschel zu Flecken von gut einem Meter zusammenfassen: dichter Bewuchs mit wenigen Dingen in der Szene"""
    r = np.random.default_rng(3)
    G1 = ["mid_a", "mid_b", "mid_c", "small_a", "small_b", "tall_a", "tall_b", "tall_c", "large_a", "tiny_a"]
    alle = {}

    def fleck(name, n, wahl, radius, gr):
        teile = []
        for k in range(n):
            m = wahl[r.integers(len(wahl))]
            alle.setdefault(m, lade(m))
            P, N, U, C, T, M, mats = alle[m]
            a = r.uniform(0, 2 * np.pi)
            q = radius * np.sqrt(r.random())
            w = r.uniform(0, 2 * np.pi)
            s = r.uniform(*gr) * (1.12 - 0.35 * q / radius)
            c, d = np.cos(a), np.sin(a)
            R = np.array([[c, 0, d], [0, 1, 0], [-d, 0, c]])
            X = P @ R.T * s + [q * np.cos(w), -0.012, q * np.sin(w)]
            Cc = C.copy()
            Cc[:, 2] = r.random()
            Cc[:, 0] *= 0.55 + 0.45 * np.clip(X[:, 1] / 0.12, 0, 1)
            for j, mat in enumerate(mats):
                teile.append(Part(mat, X, N @ R.T, T[M == j], U, Cc))
        # je Material zusammenlegen
        raus = []
        for mat in dict.fromkeys(p.mat for p in teile):
            V = [p for p in teile if p.mat == mat]
            o = np.cumsum([0] + [len(p.pos) for p in V])
            raus.append(
                Part(
                    mat,
                    np.vstack([p.pos for p in V]),
                    np.vstack([p.nrm for p in V]),
                    np.vstack([p.tris + a for p, a in zip(V, o)]),
                    np.vstack([p.uv for p in V]),
                    np.vstack([p.col for p in V]),
                )
            )
        write(SPIEL + f"models/{name}.skraw", raus)

    g1 = [f"grass_medium_01_{a}" for a in G1]
    g2 = [f"grass_medium_02_{a}" for a in "abcde"]
    kr = [
        "weed_plant_02_a",
        "weed_plant_02_b",
        "weed_plant_02_c",
        "celandine_01_a",
        "celandine_01_b",
        "celandine_01_e",
        "dandelion_01_d",
        "shrub_sorrel_01_a",
        "shrub_sorrel_01_d",
        "shrub_sorrel_01_e",
    ]
    for i in range(3):
        fleck(f"wiese{i}", 34, g1 + g1 + g2 + kr[:3], 0.62, (1.1, 1.9))
    for i in range(2):
        fleck(
            f"hoch{i}",
            30,
            g2 + [f"grass_medium_01_{a}" for a in ("tall_a", "tall_b", "tall_c", "mid_a")],
            0.55,
            (1.6, 2.7),
        )
    for i in range(2):
        fleck(f"kraut{i}", 30, kr + g1[3:5] + ["grass_medium_01_tiny_a", "grass_medium_01_tiny_b"], 0.55, (1.1, 2.0))
