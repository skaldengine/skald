"""Oruns Rüstung: Brustplatte mit Quellringen, die Dachtraufen der linken Schulter, rechts der Wurzelstock,
dazu Gürtel, Spangen, Glocken, Wirbelkette.
Einzelansicht: python art/orun_ruestung.py brust|traufen|wurzeln|schnalle|spange|wirbel|glocke [Raster]"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import numpy as np

from held_form import blatt, netz, zeig
from orte import ROOT
from orun import ruestung
from orun.ruestung import FM, KASTEN_R
from sdf import F, V

if __name__ == "__main__":
    import time

    D = os.path.join(ROOT, "cache", "bilder")
    w = sys.argv[1]
    h = float(sys.argv[2]) if len(sys.argv) > 2 else 0.001
    t = time.time()
    S = getattr(ruestung, w)()
    P, N, T = netz(S, *KASTEN_R[w], h)
    print(w, len(T), "%.1f s" % (time.time() - t))
    C = np.array([FM[i] for i in range(10)], F)[S.marke(P)]
    m = (P.max(0) + P.min(0)) / 2
    d = np.ptp(P, 0).max() * 2.4
    n = []
    for i, x in enumerate(((0, 0.05, -1), (0.75, 0.35, -0.65), (1, 0.1, 0.1), (0.3, 0.25, 1))):
        n.append(D + "/k_%d.png" % i)
        zeig(P, N, T, n[-1], m + V(*x) * d, m, 27, 700, 700, C, 14)
    blatt(n, D + "/k_%s.png" % w)
