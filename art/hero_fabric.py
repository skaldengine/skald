import hero_form

import os
import sys
import time

import numpy as np

import hero_fabric
from hero_form import leaf, normals, show
from hero_fabric import DIR
from places import ROOT
from sdf import F, V

if __name__ == "__main__":
    os.makedirs(DIR, exist_ok=True)
    D = os.path.join(ROOT, "cache", "pictures")
    for w in sys.argv[1:] or ["cloak", "neckerchief", "sleeve", "hose", "rock", "loincloth"]:
        t = time.time()
        getattr(hero_fabric, w)()
        d = np.load(os.path.join(DIR, "fabric_%s.npz" % w))
        q = d["P"]
        n, m = q.shape[:2]
        i = np.arange(n if d["shut"] else n - 1)[:, None]
        j = np.arange(m - 1)[None]
        a = (i * m + j).ravel()
        b = (((i + 1) % n) * m + j).ravel()
        T = np.r_[np.stack([a, b, b + 1], 1), np.stack([a, b + 1, a + 1], 1)]
        P = q.reshape(-1, 3)
        N = normals(P, T)
        c = (P.max(0) + P.min(0)) / 2
        e = np.ptp(P, 0).max() * 2.2
        print(w, "%.0f s" % (time.time() - t), P.min(0), P.max(0), flush=True)
        for k, x in enumerate(((0, 0.1, 1) if w == "cloak" else (0, 0.1, -1), (0.7, 0.2, 0.7), (-0.8, 0.1, 0.3))):
            show(P, N, T, D + "/t%d.png" % k, c + V(*x) * e, c, 28, colour=np.full(P.shape, (0.35, 0.06, 0.05), F))
        leaf([D + "/t%d.png" % k for k in range(3)], D + "/fabric_%s.png" % w)
