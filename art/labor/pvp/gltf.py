"""Liest die einfachen glTF-Modelle von Poly Haven: ein Teil je Stoff, Welt-Achsen, nichts wird ausgeführt"""

import json
import os

import numpy as np

ART = {5120: "i1", 5121: "u1", 5122: "<i2", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
ZAHL = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def lies(pfad):
    """Liste (Name, Stoff, pos, nrm, uv, tris)"""
    d = json.load(open(pfad, encoding="utf8"))
    ordner = os.path.dirname(os.path.abspath(pfad))
    puffer = []
    for b in d["buffers"]:
        f = os.path.abspath(os.path.join(ordner, b["uri"]))
        if not f.startswith(ordner):
            raise ValueError("Puffer außerhalb des Ordners: " + b["uri"])
        puffer.append(open(f, "rb").read())

    def feld(i):
        a = d["accessors"][i]
        v = d["bufferViews"][a["bufferView"]]
        t, k = np.dtype(ART[a["componentType"]]), ZAHL[a["type"]]
        o = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        schritt = v.get("byteStride", t.itemsize * k)
        r = np.ndarray((a["count"], k), t, puffer[v["buffer"]], o, (schritt, t.itemsize))
        return r.astype(np.float64) if t.kind == "f" else r.astype(np.int64)

    out = []

    def lauf(i, M):
        n = d["nodes"][i]
        L = np.eye(4)
        if "matrix" in n:
            L = np.array(n["matrix"], float).reshape(4, 4).T
        else:
            x, y, z, w = n.get("rotation", [0, 0, 0, 1])
            R = np.array(
                [
                    [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                    [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                    [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
                ]
            )
            L[:3, :3] = R * np.array(n.get("scale", [1, 1, 1]), float)
            L[:3, 3] = n.get("translation", [0, 0, 0])
        M = M @ L
        if "mesh" in n:
            for p in d["meshes"][n["mesh"]]["primitives"]:
                a = p["attributes"]
                P = feld(a["POSITION"]) @ M[:3, :3].T + M[:3, 3]
                N = feld(a["NORMAL"]) @ np.linalg.inv(M[:3, :3])
                N /= np.linalg.norm(N, axis=1, keepdims=True).clip(1e-12)
                uv = feld(a["TEXCOORD_0"]) if "TEXCOORD_0" in a else np.zeros((len(P), 2))
                s = d["materials"][p["material"]]["name"] if "material" in p else ""
                out.append((n.get("name", ""), s, P, N, uv, feld(p["indices"]).reshape(-1, 3)))
        for k in n.get("children", []):
            lauf(k, M)

    for i in d["scenes"][d.get("scene", 0)]["nodes"]:
        lauf(i, np.eye(4))
    return out
