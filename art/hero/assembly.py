import os
import pickle
import time

import numpy as np

import skraw
from hero_form import Beam, occlusion
from hero_armour import R
from places import ROOT
from sdf import F, V
from .bone import DIR
from .directory import PARTS

TARGET = os.path.join(ROOT, "cache", "art", "models", "hero.skraw")


def occlude(L):
    P = np.concatenate([p.pos for p in L])
    o = np.cumsum([0] + [len(p.pos) for p in L])
    T = np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(L, o)])
    S = Beam(P, T)
    for p in L:
        h = p.mat in HAIR
        a = occlusion(S, p.pos, p.nrm, 8 if h else 26, 0.035 if h else 0.05, 0.0006)
        b = 1.0 if h else occlusion(S, p.pos, p.nrm, 10, 0.16, 0.001, 7)
        k = a ** (0.6 if h else 1.15) * (1 if h else 0.45 + 0.55 * b)
        p.col[:, 0] = np.clip(k, 0.30 if p.mat in NEEDLES else 0.10, 1)
        print("  %-12s %8d triangles" % (p.mat, len(p.tris)), flush=True)


HAIR = {"h_fur", "h_fur2", "h_horsehair", "h_woolthread", "h_rockfaden", "h_goldthread", "h_tassel"}
NEEDLES = {
    "h_cloak": 0.018,
    "h_trim": 0.012,
    "h_brocade": 0.010,
    "h_rock": 0.018,
    "h_linen": 0.022,
    "h_quilt": 0.020,
    "h_fabric": 0.017,
}


def needles(L):
    out = []
    for p in L:
        if p.mat not in NEEDLES or len(p.tris) < 3000:
            continue
        d = NEEDLES[p.mat]
        z = np.floor(p.pos / d).astype(np.int64)
        m = np.abs(p.pos - (z + 0.5) * d).sum(1)
        o = np.lexsort((m, z[:, 2], z[:, 1], z[:, 0]))
        k = np.r_[True, np.any(np.diff(z[o], axis=0) != 0, axis=1)]
        i = o[k]
        from scipy.spatial import cKDTree

        Q = p.pos[i]
        b = cKDTree(Q)
        way = np.zeros(len(Q), bool)
        for a, c in sorted(b.query_pairs(d * 0.55)):
            way[c] |= not way[a]
        i = i[~way]
        q, N = p.pos[i], p.nrm[i]
        x = np.cross(N, V(0.31, 0.9, 0.3))
        x /= np.linalg.norm(x, axis=1)[:, None].clip(1e-6)
        P = np.stack([q, q - N * 0.0004 + x * 0.0002, q - N * 0.0004 - x * 0.0002], 1).reshape(-1, 3).astype(F)
        C = np.repeat(p.col[i], 3, 0)
        C[:, 0] = 0.1
        out.append(
            skraw.Part(
                "h_dark",
                P,
                np.repeat(N, 3, 0),
                np.arange(len(P), dtype=np.uint32).reshape(-1, 3),
                np.zeros((len(P), 2), F),
                C,
                np.repeat(p.joints[i], 3, 0),
                np.repeat(p.weights[i], 3, 0),
            )
        )
    print("needles", sum(len(p.tris) for p in out))
    return out


def build(new=()):
    import inspect, hashlib

    L = []
    os.makedirs(os.path.join(DIR, "parts"), exist_ok=True)
    for n, f in PARTS.items():
        if n in os.environ.get("WITHOUT", "").split():
            continue
        t = time.time()
        c_ = os.path.join(DIR, "parts", n + ".pkl")
        k = hashlib.md5(inspect.getsource(f).encode()).hexdigest()
        r = None
        if os.path.exists(c_) and n not in new and "every" not in new:
            a, r = pickle.load(open(c_, "rb"))
            r = r if a == k else None
        if r is None:
            r = f()
            pickle.dump((k, r), open(c_, "wb"), 5)
            print("%-12s %8d triangles %5.1f s" % (n, sum(len(p.tris) for p in r), time.time() - t), flush=True)
        L += r
    occlude(L)
    L += needles(L)
    d = {}
    for p in L:
        d.setdefault(p.mat, []).append(p)
    skraw.write(TARGET, [p for m in sorted(d) for p in d[m]], R.bones())
    print("triangles", sum(len(p.tris) for p in L), "bones", len(R.b))
