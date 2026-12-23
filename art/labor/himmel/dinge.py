"""Vorhandene Modelle und Texturen für das Wetterlabor übernehmen, mit eigenen Namen für Netz, Material und Textursatz.
-> games/labor/{models,textures}/himmel_*   python art/labor/himmel/dinge.py"""

import json
import os
import shutil
import struct

import numpy as np
from PIL import Image
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
KLAMM, ALLE, ZIEL = ROOT + "/games/klamm/", ROOT + "/cache/art/", ROOT + "/games/labor/"

MODELLE = {
    "kiefer0": ("kiefer0", ALLE),
    "kiefer1": ("kiefer3", ALLE),
    "haus": ("haus1", ALLE),
    "zaun": ("zaun0", ALLE),
    "boot": ("boot", ALLE),
    "baum": ("tree_small_02", KLAMM),
    "busch": ("shrub_04_0", KLAMM),
    "findling": ("boulder_01", KLAMM),
    **{f"wiese{k}": (f"wiese{k}", KLAMM) for k in range(3)},
    **{f"kraut{k}": (f"kraut{k}", KLAMM) for k in range(2)},
    **{f"stein{k}": (f"rock_moss_set_01_rock0{k + 1}", KLAMM) for k in range(6)},
}
SAETZE = {
    "wiese": "forrest_ground_01",
    "weg": "brown_mud_leaves_01",
    "fels": "mossy_rock",
    "kies": "ganges_river_pebbles",
}


def buesche(kopf, rest, wo):
    """Laub in Stücke bis 48 Dreiecke teilen.
    Lose kleine Halme behält der Kocher in der Ferne, große Zweige löscht er"""
    laub = [k for k, m in enumerate(kopf["materials"]) if os.path.exists(wo + f"textures/{m}_alpha.png")]
    if not laub or kopf["skinned"]:
        return rest
    n, d = kopf["verts"], kopf["tris"]
    ab, felder = 0, []
    for typ, w, z in [("<f4", 3, n), ("<f4", 3, n), ("<f4", 2, n), ("u1", 4, n), ("<u4", 3, d), ("<u4", 1, d)]:
        a = np.frombuffer(rest, typ, w * z, ab).reshape(z, w).copy()
        felder.append(a)
        ab += a.nbytes
    if kopf.get("tangents"):
        felder.append(np.frombuffer(rest, "<f4", 4 * n, ab).reshape(n, 4).copy())
    pos, tri, mat = felder[0], felder[4], felder[5][:, 0]
    # Zusammenhang über gleiche Orte, nicht über gleiche Ecken
    _, ort = np.unique(pos, axis=0, return_inverse=True)
    ort = ort.reshape(-1)
    m = np.isin(mat, laub)
    q = ort[tri[m]]
    i, j = np.concatenate([q[:, 0], q[:, 1]]), np.concatenate([q[:, 1], q[:, 2]])
    teil = connected_components(coo_matrix((np.ones(len(i)), (i, j)), (n, n)), False)[1][q[:, 0]]
    mitte = pos[tri[m]].mean(1)
    # Innerhalb eines Teils entlang seiner längsten Achse ordnen und abzählen
    stueck = np.zeros(len(q), np.int64)
    reihe = np.argsort(teil, kind="stable")
    grenzen = np.flatnonzero(np.diff(teil[reihe])) + 1
    nr = 0
    for g in np.split(reihe, grenzen):
        achse = np.ptp(mitte[g], 0).argmax()
        g = g[np.argsort(mitte[g, achse], kind="stable")]
        stueck[g] = nr + np.arange(len(g)) // 48
        nr = stueck[g].max() + 1
    # Jedes Stück bekommt eigene Ecken, einen Hauch versetzt, damit sie nicht wieder verschmelzen
    ecke = np.stack([tri[m].ravel(), np.repeat(stueck, 3)], 1)
    neu, inv = np.unique(ecke, axis=0, return_inverse=True)
    rnd = np.random.default_rng(1).uniform(-2e-5, 2e-5, (nr, 3)).astype("<f4")
    for k in (0, 1, 2, 3, 6):
        if k < len(felder):
            dazu = felder[k][neu[:, 0]]
            felder[k] = np.concatenate([felder[k], dazu + rnd[neu[:, 1]] if k == 0 else dazu])
    tri[m] = inv.reshape(-1, 3) + n
    kopf["verts"] = n + len(neu)
    print("  Laub:", teil.max() + 1, "Teile,", nr, "Stücke")
    return b"".join(a.tobytes() for a in felder)


def modell(neu, alt, wo):
    with open(wo + f"models/{alt}.skraw", "rb") as f:
        assert f.read(4) == b"SKRW"
        kopf = json.loads(f.read(struct.unpack("<I", f.read(4))[0]))
        rest = f.read()
    rest = buesche(kopf, rest, wo)
    kopf["materials"] = ["himmel_" + m for m in kopf["materials"]]
    b = json.dumps(kopf).encode()
    b += b" " * (-len(b) % 4)
    p = ZIEL + f"models/himmel_{neu}.skraw"
    with open(p + ".tmp", "wb") as f:
        f.write(b"SKRW" + struct.pack("<I", len(b)) + b + rest)
    os.replace(p + ".tmp", p)
    print(neu, kopf["tris"], kopf["materials"], flush=True)
    return kopf["materials"]


def satz(neu, alt, wo):
    for t in ("base", "norm", "orm", "height", "alpha", "mask"):
        a = wo + f"textures/{alt}_{t}.png"
        if os.path.exists(a):
            z = ZIEL + f"textures/himmel_{neu}_{t}.png"
            if t == "norm" and neu in SAETZE:
                # Manche Scans liegen im Mittel schief: Eine Wiese wäre in der Abendsonne dunkel
                b = np.asarray(Image.open(a)).astype(np.float32)
                b[..., :2] -= b[..., :2].mean((0, 1)) - 127.5
                Image.fromarray(b.clip(0, 255).astype(np.uint8)).save(z)
            else:
                shutil.copyfile(a, z)


if __name__ == "__main__":
    os.makedirs(ZIEL + "models", exist_ok=True)
    stoffe = sorted({m for n, (a, w) in MODELLE.items() for m in modell(n, a, w)})
    for m in stoffe:
        alt = m[len("himmel_") :]
        if os.path.exists(KLAMM + f"textures/{alt}_base.png"):
            satz(alt, alt, KLAMM)
            print("Satz", m)
    for n, a in SAETZE.items():
        satz(n, a, KLAMM)
