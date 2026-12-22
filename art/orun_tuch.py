"""Oruns Stoffe aus der Stoffsimulation von Blender: Untergewand, Obergewand mit Schleppe, Umhang, Stola, Ärmel.
python art/orun_tuch.py [name …] baut Schnitt und Körper, ruft Blender ohne Fenster auf und legt
cache/art/orun/tuch_<name>.npz ab."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import os
import sys

import numpy as np

from held_form import blatt, normalen, zeig
from orte import ROOT
from orun import tuch
from orun.tuch import DIR
from sdf import F, V

if __name__ == "__main__":
    import time

    os.makedirs(DIR, exist_ok=True)
    D = os.path.join(ROOT, "cache", "bilder")
    for w in sys.argv[1:] or ["unter", "ober", "umhang", "stola", "aermel"]:
        t = time.time()
        getattr(tuch, w)()
        d = np.load(os.path.join(DIR, "tuch_%s.npz" % w))
        q = d["P"]
        n, m = q.shape[:2]
        i = np.arange(n if d["zu"] else n - 1)[:, None]
        j = np.arange(m - 1)[None]
        a = (i * m + j).ravel()
        b = (((i + 1) % n) * m + j).ravel()
        T = np.r_[np.stack([a, b, b + 1], 1), np.stack([a, b + 1, a + 1], 1)]
        P = q.reshape(-1, 3)
        N = normalen(P, T)
        c = (P.max(0) + P.min(0)) / 2
        e = np.ptp(P, 0).max() * 2.2
        print(w, "%.0f s" % (time.time() - t), P.min(0), P.max(0), flush=True)
        for k, x in enumerate(((0, 0.1, 1) if w == "umhang" else (0, 0.1, -1), (0.7, 0.2, 0.7), (-0.8, 0.1, 0.3))):
            zeig(P, N, T, D + "/t%d.png" % k, c + V(*x) * e, c, 28, farbe=np.full(P.shape, (0.25, 0.27, 0.24), F))
        blatt([D + "/t%d.png" % k for k in range(3)], D + "/tuch_%s.png" % w)
