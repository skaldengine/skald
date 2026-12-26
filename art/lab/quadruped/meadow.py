import json
import os
import struct

import base as G
import numpy as np

PLACE = os.path.join(G.TARGET, "models")
F = np.float32


def read(name):
    b = open(os.path.join(PLACE, f"quadruped_{name}.skraw"), "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    k = json.loads(b[8 : 8 + n])
    at, v, t = 8 + n, k["verts"], k["tris"]

    def field(sort, *form):
        nonlocal at
        a = np.frombuffer(b, sort, int(np.prod(form)), at).reshape(form)
        at += a.nbytes
        return a

    r = dict(
        pos=field(F, v, 3), nrm=field(F, v, 3), uv=field(F, v, 2), col=field(np.uint8, v, 4), idx=field(np.uint32, t, 3)
    )
    r |= dict(mat=field(np.uint32, t), tan=field(F, v, 4), names=k["materials"])
    return r


def piece(name, kinds, number, radius, seed):
    rng = np.random.default_rng(seed)
    sources = [read(s[0]) for s in kinds]
    names = sorted({n for q in sources for n in q["names"]})
    w = np.array([s[1] for s in kinds], float)
    out, basis = {k: [] for k in ("pos", "nrm", "uv", "col", "idx", "mat", "tan")}, 0
    for i in range(number):
        s = rng.choice(len(kinds), p=w / w.sum())
        q, (_, _, since, till) = sources[s], kinds[s]
        r, a = radius * np.sqrt((i + 0.5) / number) * rng.uniform(0.85, 1.12), i * 2.39996 + rng.uniform(-0.5, 0.5)
        d, g = rng.uniform(0, 2 * np.pi), rng.uniform(since, till) * (1.1 - 0.35 * r / radius)
        R = np.array([[np.cos(d), 0, np.sin(d)], [0, 1, 0], [-np.sin(d), 0, np.cos(d)]], F)
        out["pos"].append((q["pos"] @ R.T * g + [r * np.cos(a), -0.012, r * np.sin(a)]).astype(F))
        out["nrm"].append((q["nrm"] @ R.T).astype(F))
        out["tan"].append(np.concatenate([q["tan"][:, :3] @ R.T, q["tan"][:, 3:]], 1).astype(F))
        out["uv"].append(q["uv"])
        c = q["col"].astype(F)
        c[:, :3] *= rng.uniform(0.80, 1.0)
        out["col"].append(c.clip(0, 255).astype(np.uint8))
        out["idx"].append((q["idx"] + basis).astype(np.uint32))
        out["mat"].append(np.array([names.index(n) for n in q["names"]], np.uint32)[q["mat"]])
        basis += len(q["pos"])
    o = {k: np.concatenate(v) for k, v in out.items()}
    f = np.argsort(o["mat"], kind="stable")
    o["idx"], o["mat"] = o["idx"][f], o["mat"][f]
    k = json.dumps(
        dict(verts=basis, tris=len(o["idx"]), materials=names, skinned=False, tangents=True, bones=[])
    ).encode()
    k += b" " * (-len(k) % 4)
    with open(os.path.join(PLACE, f"quadruped_{name}.skraw"), "wb") as d:
        d.write(b"SKRW" + struct.pack("<I", len(k)) + k)
        for x in ("pos", "nrm", "uv", "col", "idx", "mat", "tan"):
            d.write(o[x].tobytes())
    print(name, basis, "vertices", len(o["idx"]), "triangles")


if __name__ == "__main__":
    short = [("grass2", 3, 0.7, 1.2), ("grass4", 2, 0.7, 1.2), ("grass1", 1, 0.7, 1.0)]
    high = [("grass0", 2, 0.9, 1.4), ("grass1", 2, 0.9, 1.5), ("grass3", 2, 1.0, 1.6), ("grass2", 2, 1.0, 1.5)]
    colourful = [("grass0", 2, 0.8, 1.3), ("grass2", 3, 0.8, 1.4), ("herb", 1.5, 0.5, 0.9), ("fern", 0.6, 0.4, 0.7)]
    piece("meadow0", short, 11, 0.70, 1)
    piece("meadow1", high, 9, 0.75, 2)
    piece("meadow2", colourful, 10, 0.75, 3)
    piece("meadow3", short + high, 12, 0.85, 4)
