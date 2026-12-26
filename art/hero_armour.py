import hero_form

import os
import sys
import time

import numpy as np

import hero_armour
from hero_form import COLOUR, leaf, thinner, mesh, show
from hero_armour import CASING
from places import ROOT
from sdf import V

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in CASING:
        raise SystemExit("Name one part, for example: python art/hero_armour.py chest. Parts: " + ", ".join(CASING))
    D = os.path.join(ROOT, "cache", "pictures")
    w = sys.argv[1]
    h = float(sys.argv[2]) if len(sys.argv) > 2 else 0.001
    t = time.time()
    S = getattr(hero_armour, w)()
    k = CASING[w]
    P, N, T = mesh(S, *k, h)
    print(len(T), time.time() - t)
    C = COLOUR[S.mark(P)]
    P, N, T = thinner(S, P, N, T, len(T) // 4)
    C = COLOUR[S.mark(P)]
    print(len(T), time.time() - t)
    m = (P.max(0) + P.min(0)) / 2
    d = np.ptp(P, 0).max() * 2.6
    show(P, N, T, D + "/a1.png", m + V(0, 0.05, -1) * d, m, 26, colour=C)
    show(P, N, T, D + "/a2.png", m + V(-0.7, 0.15, -0.72) * d, m, 26, colour=C)
    show(
        P,
        N,
        T,
        D + "/a3.png",
        m + (V(0.3, 0.1, 1) if w == "chest" else V(0.25, -0.4, -0.75) * 0.9) * d,
        m,
        26,
        colour=C,
    )
    leaf([D + "/a%d.png" % i for i in (1, 2, 3)], D + "/a.png")
