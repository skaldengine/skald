"""Knochen, Haut und Auge"""

import numpy as np

from .muster import Tile, lerp, rng01, st
from .speichern import save


def bone():
    T = Tile(2048, 24)
    u, v = T.warp(5, 0.03)
    n = T.fbm((40, 8), 6, 0.6, 1, None, u, v)
    g1, g2, _ = T.worley(9, seed=2, u=u, v=v)
    cr = st(0.02, 0, g2 - g1)
    p = st(0.25, 0.5, T.fbm(60, 4, 0.6, 4))
    h = np.clip(0.65 + 0.12 * n - 0.5 * cr - 0.25 * p, 0, 1)
    col = lerp((0.34, 0.27, 0.18), (0.66, 0.58, 0.45), rng01(n))
    col = lerp(col, (0.09, 0.06, 0.035), np.clip(cr + 0.6 * p + 0.4 * st(0.1, 0.5, T.fbm(4, 6, 0.6, 7)), 0, 1))
    save("bone", T, col, h, 0.58, size=0.25, depth=0.003)


def skin():
    """Haut: Poren, feine Fältchen, unregelmäßige Durchblutung"""
    T = Tile(2048, 25)
    u, v = T.warp(12, 0.01)
    p1, p2, _ = T.worley(170, seed=1, u=u, v=v)
    pore = st(0.34, 0.05, p1)
    g1, g2, _ = T.worley(95, seed=2, u=u, v=v)
    line = st(0.10, 0, g2 - g1)
    n = T.fbm(5, 6, 0.6, 3)
    red = st(-0.1, 0.5, T.fbm(4, 5, 0.6, 4))
    h = np.clip(0.62 + 0.08 * n - 0.30 * pore - 0.16 * line, 0, 1)
    col = lerp((0.40, 0.235, 0.165), (0.56, 0.365, 0.265), rng01(n))
    col = lerp(col, (0.47, 0.185, 0.135), red * 0.45)
    col = lerp(col, (0.22, 0.11, 0.075), pore * 0.45 + line * 0.12)
    fr, _, fc = T.worley(46, seed=6)
    col = lerp(col, (0.24, 0.125, 0.075), st(0.24, 0.08, fr) * (fc > 0.86) * 0.6)
    save("skin", T, col, h, np.clip(0.50 + 0.10 * pore - 0.06 * rng01(n), 0, 1), size=0.12, depth=0.0004, ao=0.4)


def eye():
    T = Tile(1024, 26)
    r = T.fbm(9, 6, 0.62, 1, "ridge")
    col = lerp((0.62, 0.58, 0.54), (0.58, 0.20, 0.15), st(0.62, 0.95, r) * 0.35)
    save("eye", T, col, 0.5 + 0 * r, 0.10, size=0.05, depth=0.0001, ao=0.0)
