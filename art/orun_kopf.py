"""Oruns Kopf: Totenmaske aus Jade und Gold, Drachenschädel, Geweih, Krone aus Orgelpfeifen, das verdorrte
Gesicht darunter.
python art/orun_kopf.py maske|schaedel|geweih|krone|kopf [Raster] [zorn]"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import numpy as np

from held_form import blatt, netz, zeig
from orte import ROOT
from orun import kopf
from orun.kopf import KASTEN_KOPF
from sdf import F, V

if __name__ == "__main__":
    import time

    D = os.path.join(ROOT, "cache", "bilder")
    w = sys.argv[1]
    h = float(sys.argv[2]) if len(sys.argv) > 2 else 0.001
    zo = "zorn" in sys.argv
    Ps = []
    o = 0
    FK = {
        "maske": [
            (0.32, 0.46, 0.36),
            (0.75, 0.52, 0.20),
            (0, 0, 0),
            (0.32, 0.46, 0.36),
            (0.03, 0.03, 0.03),
            (0.3, 0.5, 0.4),
            (0, 0, 0),
            (0.85, 0.60, 0.22),
        ],
        "schaedel": [(0.62, 0.56, 0.44), (0.70, 0.62, 0.45), (0.40, 0.27, 0.13), (0.5, 0.4, 0.3), (0.10, 0.08, 0.06)],
        "geweih": [(0.50, 0.42, 0.30), (0.75, 0.52, 0.20), (0.40, 0.27, 0.13), (0.2, 0.2, 0.2)],
        "krone": [
            (0.4, 0.3, 0.2),
            (0.75, 0.52, 0.20),
            (0.36, 0.26, 0.14),
            (0.62, 0.60, 0.52),
            (0.03, 0.03, 0.02),
            (0.30, 0.50, 0.38),
        ],
        "gesicht": [(0.40, 0.37, 0.31), (0.6, 0.55, 0.42), (0, 0, 0), (0, 0, 0), (0.05, 0.04, 0.03)],
    }
    for n in ["maske", "schaedel", "geweih", "krone", "gesicht"] if w == "kopf" else [w]:
        t = time.time()
        S = getattr(kopf, n)(zorn=zo) if n in ("maske", "geweih", "krone", "gesicht") else getattr(kopf, n)()
        P, N, T = netz(S, *KASTEN_KOPF[n], h * (2 if n == "geweih" else 1))
        C = np.array(FK[n], F)[S.marke(P)]
        Ps.append((P, N, T + o, C))
        o += len(P)
        print(n, len(T), "%.1f s" % (time.time() - t), flush=True)
    P, N, T, C = [np.concatenate(x) for x in zip(*Ps)]
    m = (P.max(0) + P.min(0)) / 2 if w != "kopf" else V(0, 1.72, -0.05)
    d = np.ptp(P, 0).max() * 2.5 if w != "kopf" else 1.0
    n = []
    for i, x in enumerate(((0, 0.02, -1), (0.62, 0.10, -0.78), (-1, 0.05, -0.12), (-0.5, -0.35, -0.8))):
        n.append(D + "/k_%d.png" % i)
        zeig(P, N, T, n[-1], m + V(*x) * d, m, 24, 700, 800, C, 14)
    blatt(n, D + "/k_%s.png" % w)
