"""Heidetal für die Tiere: Hügel, ein Rundweg, dazu geliehene Felsen und Gräser aus der Klamm (Poly Haven, CC0).
LAUT=1 python art/labor/vierbeiner/landschaft.py
-> games/labor/{vierbeiner.hgt,models/vierbeiner_*.skraw,textures/vierbeiner_*}"""

import json
import os
import shutil
import struct

import grund as G
import numpy as np
from grund import F, Part, noise, write

KLAMM = os.path.join(G.ROOT, "games", "klamm")
N, MIN, WEITE = 481, -120.0, 0.5
# Rundweg des Pferds, dieselben Punkte stehen in scripts/vierbeiner.luau
WEG = [
    (0, 30),
    (22, 33),
    (43, 20),
    (50, -4),
    (38, -28),
    (12, -38),
    (-14, -34),
    (-38, -24),
    (-47, 2),
    (-36, 24),
    (-18, 27),
]
MODELLE = {
    "boulder_01": "fels",
    "rock_moss_set_01_rock01": "stein0",
    "rock_moss_set_01_rock02": "stein1",
    "rock_moss_set_01_rock05": "stein2",
    "rock_moss_set_02_rock07": "stein3",
    "rock_moss_set_02_rock09": "stein4",
    "grass_medium_01_large_a": "gras0",
    "grass_medium_01_large_b": "gras1",
    "grass_medium_01_mid_a": "gras2",
    "grass_medium_02_b": "gras3",
    "grass_medium_02_d": "gras4",
    "fern_02_b": "farn",
    "weed_plant_02_a": "kraut",
    "shrub_04_0": "busch",
    "dead_tree_trunk_02": "stamm",
}
STOFFE = ["forrest_ground_01", "brown_mud_leaves_01", "rock_pitted_mossy", "mossy_rock"]


def weg():
    from scipy.interpolate import CubicSpline

    p = np.array(WEG + WEG[:1], float)
    s = CubicSpline(np.arange(len(p)), p, bc_type="periodic")
    return s(np.linspace(0, len(p) - 1, 900))


def fern(x, z):
    from scipy.spatial import cKDTree

    return cKDTree(weg()).query(np.stack([x, z], -1))[0].astype(F)


def hoehe(x, z, d):
    q = np.stack([x, 0 * x, z], 1).astype(F)
    r = np.hypot(x, z)
    r1 = lambda f, o, s: noise(q * f, 1, o, 0.5, s)
    y = 4.2 * r1(1 / 34, 3, 1) + 1.5 * r1(1 / 13, 3, 2) + 0.42 * r1(1 / 5, 3, 3)
    # Der Weg liegt etwas tiefer und ist glatter
    nah = np.exp(-((d / 5.0) ** 2))
    y = y * (1 - 0.35 * nah) - 0.5 * nah + 0.07 * r1(1 / 1.4, 3, 4) * (1 - 0.6 * nah)
    rand = np.clip((r - 58) / 60, 0, 1)
    return (y + 26 * rand**1.7 * (0.8 + 0.5 * r1(1 / 40, 2, 6)) + 2.4 * rand * r1(1 / 9, 3, 7)).astype(F)


def tal():
    a = MIN + WEITE * np.arange(N, dtype=F)
    X, Z = np.meshgrid(a, a, indexing="ij")
    d = fern(X.ravel(), Z.ravel())
    y = hoehe(X.ravel(), Z.ravel(), d).reshape(N, N)
    open(os.path.join(G.ZIEL, "vierbeiner.hgt"), "wb").write(
        struct.pack("<4sIff", b"SKHF", N, MIN, WEITE) + y.astype("<f4").tobytes()
    )
    gx, gz = np.gradient(y, WEITE)
    n = np.stack([-gx, np.ones_like(y), -gz], -1).reshape(-1, 3)
    p = np.stack([X, y, Z], -1).reshape(-1, 3)
    i = np.arange((N - 1) * N).reshape(N - 1, N)[:, :-1].ravel()
    t = np.concatenate([np.stack([i, i + 1, i + N], 1), np.stack([i + 1, i + N + 1, i + N], 1)])
    fl = noise(p, 0.35, 3, 0.6, 9)
    c = np.zeros((len(p), 4), F)
    c[:, 0] = 1
    c[:, 1] = np.clip(
        np.exp(-((d / 1.5) ** 2)) * (1.05 + 0.6 * fl) + 0.5 * np.clip(noise(p, 0.12, 3, 0.6, 11) - 0.35, 0, 1), 0, 1
    )
    c[:, 2] = 0.5 + 0.5 * noise(p, 0.05, 3, 0.6, 12)
    write(os.path.join(G.ZIEL, "models", "vierbeiner_tal.skraw"), [Part("vierbeiner_boden", p, n, t, None, c)])


def leihen():
    """Modelle mit neuem Namen, ihre Materialien und Texturen bekommen denselben Vorsatz"""
    sets = set(STOFFE)
    for alt, neu in MODELLE.items():
        b = open(os.path.join(KLAMM, "models", alt + ".skraw"), "rb").read()
        assert b[:4] == b"SKRW"
        n = struct.unpack("<I", b[4:8])[0]
        kopf = json.loads(b[8 : 8 + n])
        sets |= set(kopf["materials"])
        kopf["materials"] = ["vierbeiner_" + m for m in kopf["materials"]]
        k = json.dumps(kopf).encode()
        k += b" " * (-len(k) % 4)
        open(os.path.join(G.ZIEL, "models", f"vierbeiner_{neu}.skraw"), "wb").write(
            b[:4] + struct.pack("<I", len(k)) + k + b[8 + n :]
        )
        print(neu, kopf["tris"], kopf["materials"])
    for s in sets:
        for e in ("base", "norm", "orm", "height", "alpha", "mask"):
            q = os.path.join(KLAMM, "textures", f"{s}_{e}.png")
            z = os.path.join(G.ZIEL, "textures", f"vierbeiner_{s}_{e}.png")
            if os.path.exists(q) and not os.path.exists(z):
                shutil.copyfile(q, z)


if __name__ == "__main__":
    tal()
    leihen()
