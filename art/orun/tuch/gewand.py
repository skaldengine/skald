"""Untergewand und Obergewand mit Schleppe"""

import numpy as np

from .koerper import koerper, netzkasten, raster
from .simulation import sim


def unter():
    """Untergewand aus Leinen: rundum gefältelt, steht auf dem Boden auf"""
    n, m = 300, 140
    u, v = raster(n, m, True)
    th = u * 2 * np.pi
    L = 1.05
    f = np.cos(th * 17 + 1.4 * np.sin(th * 2 + 0.4))
    r = 0.135 + 0.125 * v
    am = 0.010 + 0.026 * v
    y = 1.030 - L * 0.965 * v
    P = np.stack([np.sin(th) * (r + am * f), y, -np.cos(th) * (r + am * f) * 0.88 + 0.012 + 0.03 * v], 1)
    weit = (1.05 + 1.75 * v) / (2 * np.pi)
    S = np.stack([np.sin(th) * weit, -L * v, np.cos(th) * weit], 1)
    return sim(
        "unter",
        P,
        S,
        (v < 1e-6) * 1.0,
        (n, m),
        (koerper(False), *netzkasten(0.4, 1.2), 0.012),
        120,
        9,
        0.22,
        80,
        0.9,
        zu=True,
    )


def ober():
    """Schweres Obergewand: vorn später geschlitzt, hinten mit Schleppe"""
    n, m = 330, 170
    u, v = raster(n, m, True)
    th = u * 2 * np.pi
    h = ((1 - np.cos(th)) / 2) ** 2.2
    L = 1.00 + 0.36 * h
    f = np.cos(th * 14 + 1.1 * np.sin(th * 3 + 1))
    s = v * L
    r = 0.150 + 0.150 * v + 0.02 * h * v
    am = 0.012 + 0.034 * v
    fr = 1.040 - 0.965 * s * 1.0
    y = np.maximum(fr, 0.030 + 0.012 * np.cos(th * 23))
    aus = np.maximum(0.030 - fr, 0) * 0.97
    q = r + am * f
    P = np.stack([np.sin(th) * (q + aus * 0.55), y, -np.cos(th) * (q * 0.92 + aus) + 0.014 + 0.04 * v], 1)
    weit = (1.15 + 2.15 * v) / (2 * np.pi)
    S = np.stack([np.sin(th) * weit, -s, np.cos(th) * weit], 1)
    return sim(
        "ober",
        P,
        S,
        (v < 1e-6) * 1.0,
        (n, m),
        (koerper(False), *netzkasten(0.5, 1.2), 0.012),
        130,
        10,
        0.30,
        90,
        1.6,
        zu=True,
    )
