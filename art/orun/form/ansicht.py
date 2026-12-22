"""Bilder aus drei Entfernungen und rundum"""

import numpy as np

from held_form import blatt, zeig
from sdf import V


def drei(
    P, N, T, C, datei, ab=(16.3, 4.1, 1.7), hoehe=(1.15, 1.15, 1.35), fov=(9, 34, 46), richt=(0, 0, -1), B=640, H=900
):
    """Blick aus drei Entfernungen (in Figurmaßen: 40 m, 10 m, 4 m im Spiel)"""
    n = []
    for i, (a, y, f) in enumerate(zip(ab, hoehe, fov)):
        d = V(*richt)
        d = d / np.linalg.norm(d)
        n.append(datei + "_%d.png" % i)
        zeig(P, N, T, n[-1], tuple(V(0, 0.75, 0) + d * a), (0, y, 0), f, B, H, C, 8)
    blatt(n, datei + ".png")


def rundum(
    P,
    N,
    T,
    C,
    datei,
    a=5.2,
    y=1.2,
    fov=26,
    B=560,
    H=940,
    w=(0, 45, 90, 180, -45),
    ao=8,
    mitte=(0, 0),
    licht=(-0.55, 0.75, -0.6),
):
    n = []
    for i, x in enumerate(w):
        d = V(np.sin(np.radians(x)), 0, -np.cos(np.radians(x)))
        n.append(datei + "_%d.png" % i)
        m = V(mitte[0], y, mitte[1])
        zeig(P, N, T, n[-1], tuple(m + d * a + V(0, 0.1 * a * 0.3, 0)), tuple(m), fov, B, H, C, ao, licht)
    blatt(n, datei + ".png")
