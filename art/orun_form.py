"""Orun, Wächter der Quelle: Skelett, Grundmaße und der graue Entwurf (Umriss zuerst).
Vorne = −z, rechts = +x, Maße einer 1,80-m-Figur, im Spiel 2,45-fach. Links ist heil und feierlich, rechts
überwuchert.
python art/orun_form.py entwurf [h]   → cache/bilder/entwurf.png"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import numpy as np

from held_form import netz
from orte import ROOT
from orun.form import drei, entwurf, rundum
from sdf import F

if __name__ == "__main__":
    import time

    D = os.path.join(ROOT, "cache", "bilder")
    t = time.time()
    h = float(sys.argv[2]) if len(sys.argv) > 2 else 0.005
    S = entwurf()
    P, N, T = netz(S, (-0.62, 0, -0.42), (0.62, 2.5, 0.82), h, 0.0002)
    print(len(T), time.time() - t)
    FB = np.array(
        [
            (0.10, 0.12, 0.11),
            (0.35, 0.50, 0.40),
            (0.18, 0.17, 0.15),
            (0.40, 0.40, 0.38),
            (0.62, 0.60, 0.55),
            (0.62, 0.56, 0.44),
            (0.36, 0.26, 0.13),
            (0.22, 0.18, 0.13),
        ],
        F,
    )
    C = FB[S.marke(P)]
    rundum(P, N, T, C, D + "/e_rund")
    drei(P, N, T, np.full_like(C, 0.015), D + "/e_fern")
    print(time.time() - t)
