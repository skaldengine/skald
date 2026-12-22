"""Gesichter des Helden: die Affenmaske und die Tierköpfe auf Schulter, Knie und Gürtel. Maße in Zentimetern: x rechts,
y oben, f nach vorn."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import numpy as np

from held_form import FARBE, blatt, netz, zeig
from held_maske import helm, maske
from orte import ROOT

if __name__ == "__main__":
    import time

    t = time.time()
    h = float(sys.argv[1]) if len(sys.argv) > 1 else 0.0009
    H = helm()
    P2, N2, T2 = netz(H, (-0.15, 1.58, -0.14), (0.15, 1.90, 0.19), h)
    G2 = H.marke(P2)
    print("Helm", len(T2), time.time() - t)
    S = maske()
    P, N, T = netz(S, (-0.125, 1.50, -0.165), (0.125, 1.80, 0.01), h)
    print(len(P), len(T), time.time() - t)
    G = S.marke(P)
    C = np.r_[FARBE[G], FARBE[np.where(G2 == 1, 0, np.where(G2 == 0, 4, 2))]]
    T = np.r_[T, T2 + len(P)]
    P = np.r_[P, P2]
    N = np.r_[N, N2]
    D = os.path.join(ROOT, "cache", "bilder")
    zeig(P, N, T, D + "/m_vorn.png", (0, 1.67, -0.95), (0, 1.69, 0), 22, farbe=C)
    zeig(P, N, T, D + "/m_drei.png", (-0.62, 1.74, -0.72), (0, 1.69, -0.0), 22, farbe=C)
    print(time.time() - t)
    zeig(P, N, T, D + "/m_hint.png", (-0.80, 1.80, 0.55), (0, 1.69, 0.02), 22, farbe=C)
    blatt([D + "/m_vorn.png", D + "/m_drei.png", D + "/m_hint.png"], D + "/m.png")
