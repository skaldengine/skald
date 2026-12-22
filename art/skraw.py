"""Schreibt .skraw (Rohnetz der Engine). Nur numpy, läuft in Blender und außerhalb.
Engine-Koordinaten: Y zeigt nach oben, rechtshändig, Meter. blender(x,y,z) -> engine(x,z,-y)"""

import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import json, os, struct, numpy as np


def to_engine(v):
    v = np.asarray(v, np.float32)
    return np.stack([v[..., 0], v[..., 2], -v[..., 1]], -1)


class Part:
    """pos (N,3), nrm (N,3), tris (T,3); optional uv (N,2), col (N,4) 0..1 = AO, Schnee, Variation, Maske/Wind;
    joints/weights (N,4)"""

    def __init__(s, mat, pos, nrm, tris, uv=None, col=None, joints=None, weights=None):
        n = len(pos)
        s.mat = mat
        s.pos = np.asarray(pos, np.float32)
        s.nrm = np.asarray(nrm, np.float32)
        s.tris = np.asarray(tris, np.uint32)
        s.uv = np.zeros((n, 2), np.float32) if uv is None else np.asarray(uv, np.float32)
        s.col = np.tile(np.array([1, 0, 0.5, 0], np.float32), (n, 1)) if col is None else np.asarray(col, np.float32)
        s.joints = np.zeros((n, 4), np.uint8) if joints is None else np.asarray(joints, np.uint8)
        s.weights = (
            np.tile(np.array([1, 0, 0, 0], np.float32), (n, 1)) if weights is None else np.asarray(weights, np.float32)
        )


def write(path, parts, bones=None):
    """bones: Liste von dict(name, parent, pos, rot) relativ zum Elternknochen, rot = Quaternion xyzw"""
    parts = [p for p in parts if len(p.tris)]
    if not bones:
        import maserung

        for p in parts:
            if p.mat in maserung.HOLZ and not p.uv.any():
                p.uv = maserung.achsen(p.pos, p.nrm, p.mat)
        if parts and not maserung.DRAUSSEN & {p.mat for p in parts}:
            c = maserung.dach(np.concatenate([p.pos for p in parts]), np.concatenate([p.col for p in parts]))
            k = 0
            for p in parts:
                p.col = c[k : k + len(p.pos)]
                k += len(p.pos)
    mats = list(dict.fromkeys(p.mat for p in parts))
    off = np.cumsum([0] + [len(p.pos) for p in parts])
    cat = lambda k: np.concatenate([getattr(p, k) for p in parts])
    tris = np.concatenate([p.tris + o for p, o in zip(parts, off)]).astype("<u4")
    tm = np.concatenate([np.full(len(p.tris), mats.index(p.mat), "<u4") for p in parts])
    nrm = cat("nrm")
    nrm = nrm / np.linalg.norm(nrm, axis=1)[:, None].clip(1e-9)
    head = dict(verts=int(off[-1]), tris=len(tris), materials=mats, bones=bones or [], skinned=bool(bones))
    b = json.dumps(head).encode()
    b += b" " * (-len(b) % 4)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path + ".tmp", "wb") as f:
        f.write(b"SKRW" + struct.pack("<I", len(b)) + b)
        f.write(cat("pos").astype("<f4").tobytes())
        f.write(nrm.astype("<f4").tobytes())
        f.write(cat("uv").astype("<f4").tobytes())
        f.write((cat("col").clip(0, 1) * 255 + 0.5).astype(np.uint8).tobytes())
        if bones:
            w = cat("weights")
            w = w / w.sum(1, keepdims=True).clip(1e-6)
            q = np.floor(w * 255 + 0.5).astype(np.int32)
            q[np.arange(len(q)), w.argmax(1)] += 255 - q.sum(1)
            f.write(cat("joints").tobytes())
            f.write(q.clip(0, 255).astype(np.uint8).tobytes())
        f.write(tris.tobytes())
        f.write(tm.tobytes())
    os.replace(path + ".tmp", path)
    print(
        "%-16s %8d Ecken %8d Dreiecke  %s" % (os.path.basename(path), off[-1], len(tris), ", ".join(mats)), flush=True
    )
