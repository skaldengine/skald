"""Ansichten ohne Grafikkarte"""

import os

import numpy as np
from PIL import Image

from held_form import zeig
from orte import ROOT
from sdf import F

FARBEN = {
    "o_klinge": (0.30, 0.31, 0.30),
    "o_ader": (0.2, 1.3, 0.7),
    "o_gold": (0.6, 0.4, 0.15),
    "o_knochen": (0.45, 0.38, 0.27),
    "o_zahn": (0.55, 0.47, 0.32),
    "o_bronze": (0.20, 0.13, 0.07),
    "o_jade": (0.25, 0.45, 0.33),
    "o_holz": (0.05, 0.04, 0.035),
    "o_gruenspan": (0.13, 0.22, 0.17),
    "o_leder": (0.05, 0.035, 0.025),
    "o_schnur": (0.18, 0.14, 0.10),
    "o_quaste": (0.35, 0.33, 0.28),
}


def vorschau(L, P, o):
    """Drei Ansichten ohne Grafikkarte: ganz, Klinge, Kragen"""
    C = np.concatenate([np.broadcast_to(np.array(FARBEN[p.mat], F), p.pos.shape) for p in L])
    N = np.concatenate([p.nrm for p in L])
    T = np.concatenate([p.tris.astype(np.int64) + a for p, a in zip(L, o)])
    D = os.path.join(ROOT, "cache", "bilder")
    M = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], F)
    P, N = P @ M.T, N @ M.T  # Schneide nach oben
    zeig(P, N, T, D + "/g0.png", (0.35, 0.1, 4.0), (0.35, 0, 0), 14, 1800, 460, C)
    zeig(P, N, T, D + "/g1.png", (0.72, 0.15, 0.95), (0.86, 0.01, 0), 37, 1800, 900, C)
    zeig(P, N, T, D + "/g2.png", (0.10, 0.10, 0.8), (0.30, -0.01, 0), 34, 1800, 700, C)
    I = [Image.open(D + "/g%d.png" % i) for i in range(3)]
    O = Image.new("RGB", (1800, sum(i.height for i in I)))
    y = 0
    for i in I:
        O.paste(i, (0, y))
        y += i.height
    O.save(D + "/glefe.png")
