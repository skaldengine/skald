"""Gegossene und getriebene Teile der Rüstung: Brustpanzer mit Drachenrelief, Tierkopf (Schulter, Knie, Gürtel), Arm-
und Beinschienen, Handschuh, Stiefel.
python art/held_ruestung.py <Teil aus KASTEN> [Raster]   zeichnet ein Teil nach cache/bilder/a.png"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys
import time

import numpy as np

import held_ruestung
from held_form import FARBE, blatt, duenner, netz, zeig
from held_ruestung import KASTEN
from orte import ROOT
from sdf import V

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in KASTEN:
        raise SystemExit("Name one part, for example: python art/held_ruestung.py brust. Parts: " + ", ".join(KASTEN))
    D = os.path.join(ROOT, "cache", "bilder")
    w = sys.argv[1]
    h = float(sys.argv[2]) if len(sys.argv) > 2 else 0.001
    t = time.time()
    S = getattr(held_ruestung, w)()
    k = KASTEN[w]
    P, N, T = netz(S, *k, h)
    print(len(T), time.time() - t)
    C = FARBE[S.marke(P)]
    P, N, T = duenner(S, P, N, T, len(T) // 4)
    C = FARBE[S.marke(P)]
    print(len(T), time.time() - t)
    m = (P.max(0) + P.min(0)) / 2
    d = np.ptp(P, 0).max() * 2.6
    zeig(P, N, T, D + "/a1.png", m + V(0, 0.05, -1) * d, m, 26, farbe=C)
    zeig(P, N, T, D + "/a2.png", m + V(-0.7, 0.15, -0.72) * d, m, 26, farbe=C)
    zeig(
        P, N, T, D + "/a3.png", m + (V(0.3, 0.1, 1) if w == "brust" else V(0.25, -0.4, -0.75) * 0.9) * d, m, 26, farbe=C
    )
    blatt([D + "/a%d.png" % i for i in (1, 2, 3)], D + "/a.png")
