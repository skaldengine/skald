import hero_form

import os
import sys

import numpy as np

from hero_form import COLOUR, leaf, mesh, show
from hero_mask import helm, mask
from places import ROOT

if __name__ == "__main__":
    import time

    t = time.time()
    h = float(sys.argv[1]) if len(sys.argv) > 1 else 0.0009
    H = helm()
    P2, N2, T2 = mesh(H, (-0.15, 1.58, -0.14), (0.15, 1.90, 0.19), h)
    G2 = H.mark(P2)
    print("Helm", len(T2), time.time() - t)
    S = mask()
    P, N, T = mesh(S, (-0.125, 1.50, -0.165), (0.125, 1.80, 0.01), h)
    print(len(P), len(T), time.time() - t)
    G = S.mark(P)
    C = np.r_[COLOUR[G], COLOUR[np.where(G2 == 1, 0, np.where(G2 == 0, 4, 2))]]
    T = np.r_[T, T2 + len(P)]
    P = np.r_[P, P2]
    N = np.r_[N, N2]
    D = os.path.join(ROOT, "cache", "pictures")
    show(P, N, T, D + "/m_front.png", (0, 1.67, -0.95), (0, 1.69, 0), 22, colour=C)
    show(P, N, T, D + "/m_three.png", (-0.62, 1.74, -0.72), (0, 1.69, -0.0), 22, colour=C)
    print(time.time() - t)
    show(P, N, T, D + "/m_hint.png", (-0.80, 1.80, 0.55), (0, 1.69, 0.02), 22, colour=C)
    leaf([D + "/m_front.png", D + "/m_three.png", D + "/m_hint.png"], D + "/m.png")
