"""Wiesenstücke: viele Horste in einem Modell, sonst reicht die Zahl der Dinge nicht für dichtes Gras.
LAUT=1 python art/labor/vierbeiner/wiese.py      nach landschaft.py -> games/labor/models/vierbeiner_wiese*.skraw"""

import json
import os
import struct

import grund as G
import numpy as np

ORT = os.path.join(G.ZIEL, "models")
F = np.float32


def lesen(name):
    b = open(os.path.join(ORT, f"vierbeiner_{name}.skraw"), "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    k = json.loads(b[8 : 8 + n])
    at, v, t = 8 + n, k["verts"], k["tris"]

    def feld(typ, *form):
        nonlocal at
        a = np.frombuffer(b, typ, int(np.prod(form)), at).reshape(form)
        at += a.nbytes
        return a

    r = dict(
        pos=feld(F, v, 3), nrm=feld(F, v, 3), uv=feld(F, v, 2), col=feld(np.uint8, v, 4), idx=feld(np.uint32, t, 3)
    )
    r |= dict(mat=feld(np.uint32, t), tan=feld(F, v, 4), namen=k["materials"])
    return r


def stueck(name, sorten, zahl, radius, seed):
    """`sorten`: [(Modell, Gewicht, Größe von, bis)]"""
    rng = np.random.default_rng(seed)
    quellen = [lesen(s[0]) for s in sorten]
    namen = sorted({n for q in quellen for n in q["namen"]})
    w = np.array([s[1] for s in sorten], float)
    out, basis = {k: [] for k in ("pos", "nrm", "uv", "col", "idx", "mat", "tan")}, 0
    for i in range(zahl):
        s = rng.choice(len(sorten), p=w / w.sum())
        q, (_, _, von, bis) = quellen[s], sorten[s]
        # Sonnenblume: gleichmäßig, aber nicht im Raster
        r, a = radius * np.sqrt((i + 0.5) / zahl) * rng.uniform(0.85, 1.12), i * 2.39996 + rng.uniform(-0.5, 0.5)
        d, g = rng.uniform(0, 2 * np.pi), rng.uniform(von, bis) * (1.1 - 0.35 * r / radius)
        R = np.array([[np.cos(d), 0, np.sin(d)], [0, 1, 0], [-np.sin(d), 0, np.cos(d)]], F)
        out["pos"].append((q["pos"] @ R.T * g + [r * np.cos(a), -0.012, r * np.sin(a)]).astype(F))
        out["nrm"].append((q["nrm"] @ R.T).astype(F))
        out["tan"].append(np.concatenate([q["tan"][:, :3] @ R.T, q["tan"][:, 3:]], 1).astype(F))
        out["uv"].append(q["uv"])
        c = q["col"].astype(F)
        c[:, :3] *= rng.uniform(0.80, 1.0)
        out["col"].append(c.clip(0, 255).astype(np.uint8))
        out["idx"].append((q["idx"] + basis).astype(np.uint32))
        out["mat"].append(np.array([namen.index(n) for n in q["namen"]], np.uint32)[q["mat"]])
        basis += len(q["pos"])
    o = {k: np.concatenate(v) for k, v in out.items()}
    # Dreiecke nach Material ordnen
    f = np.argsort(o["mat"], kind="stable")
    o["idx"], o["mat"] = o["idx"][f], o["mat"][f]
    k = json.dumps(
        dict(verts=basis, tris=len(o["idx"]), materials=namen, skinned=False, tangents=True, bones=[])
    ).encode()
    k += b" " * (-len(k) % 4)
    with open(os.path.join(ORT, f"vierbeiner_{name}.skraw"), "wb") as d:
        d.write(b"SKRW" + struct.pack("<I", len(k)) + k)
        for x in ("pos", "nrm", "uv", "col", "idx", "mat", "tan"):
            d.write(o[x].tobytes())
    print(name, basis, "Ecken", len(o["idx"]), "Dreiecke")


if __name__ == "__main__":
    kurz = [("gras2", 3, 0.7, 1.2), ("gras4", 2, 0.7, 1.2), ("gras1", 1, 0.7, 1.0)]
    hoch = [("gras0", 2, 0.9, 1.4), ("gras1", 2, 0.9, 1.5), ("gras3", 2, 1.0, 1.6), ("gras2", 2, 1.0, 1.5)]
    bunt = [("gras0", 2, 0.8, 1.3), ("gras2", 3, 0.8, 1.4), ("kraut", 1.5, 0.5, 0.9), ("farn", 0.6, 0.4, 0.7)]
    stueck("wiese0", kurz, 11, 0.70, 1)
    stueck("wiese1", hoch, 9, 0.75, 2)
    stueck("wiese2", bunt, 10, 0.75, 3)
    stueck("wiese3", kurz + hoch, 12, 0.85, 4)
