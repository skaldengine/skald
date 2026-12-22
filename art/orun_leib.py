"""Oruns Körper: sehnige Unterarme und Hände mit langen Nägeln, Füße, für die zweite Stufe der offene
Brustkorb und der Klauenarm. Rechts gebaut; die linke Hand ist eine eigene, offene Hand und wird gespiegelt.
python art/orun_leib.py hand_r|hand_l|fuss|klaue|rumpf_z [Raster]"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import numpy as np

from held_form import blatt, netz, zeig
from orte import ROOT
from orun import leib
from orun.form import R
from orun.leib import KASTEN_L
from sdf import F, V

if __name__ == "__main__":
    import time

    D = os.path.join(ROOT, "cache", "bilder")
    w = sys.argv[1]
    h = float(sys.argv[2]) if len(sys.argv) > 2 else 0.001
    t = time.time()
    S = getattr(leib, w)()
    P, N, T = netz(S, *KASTEN_L[w], h)
    print(len(T), time.time() - t)
    C = np.array(
        [(0.40, 0.39, 0.35), (0.42, 0.34, 0.22), (0.25, 0.5, 0.35), (0.1, 0.1, 0.1), (0.5, 0.8, 0.6), (0.3, 0.3, 0.3)],
        F,
    )[S.marke(P)]
    m = R.W + R.d * 0.05 if w[:4] == "hand" else (P.max(0) + P.min(0)) / 2 if w != "klaue" else R.W + R.d * 0.02
    m = V(R.F[0], 0.06, -0.04) if w == "fuss" and len(sys.argv) < 4 else m
    d = 0.62 if w != "rumpf_z" else 1.7
    if w == "klaue":
        d = 1.2
    n = []
    for i, x in enumerate(((0.75, 0.25, -0.75), (1, 0.35, 0.35), (-0.55, 0.1, -0.85), (0.1, -0.2, -1))):
        n.append(D + "/k_%d.png" % i)
        zeig(P, N, T, n[-1], m + V(*x) * d, m, 26, 700, 800, C, 14)
    blatt(n, D + "/k_%s.png" % w)
