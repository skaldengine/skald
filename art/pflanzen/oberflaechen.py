"""Texturen für Birkenrinde und Laub"""

import numpy as np

from textures import Tile, lerp, rng01, save, st


def t_birke():
    T = Tile(2048, 41)
    u, v = T.warp(4, 0.02)
    n = T.fbm((6, 40), 5, 0.6, 1)
    f = T.fbm((5, 160), 4, 0.6, 2)
    f1, f2, c = T.worley(10, 60, seed=3, u=u, v=v)
    strich = st(0.44, 0.30, f1) * (c > 0.52)
    g1, g2, d = T.worley(4, 9, seed=5, u=u, v=v)
    narbe = st(0.42, 0.18, g1 + 0.16 * T.fbm(20, 4, seed=7)) * (d > 0.62)
    pap = st(0.20, 0.46, T.fbm((4, 26), 5, 0.55, 9))
    h = rng01(0.4 * n + 0.2 * f - 0.5 * strich - 0.9 * narbe + 0.35 * pap)
    col = lerp((0.50, 0.47, 0.42), (0.80, 0.78, 0.73), rng01(n + 0.5 * f))
    col = lerp(col, (0.62, 0.42, 0.29), pap * 0.45)
    col = lerp(col, (0.075, 0.060, 0.050), np.clip(strich * 0.9 + narbe * 0.95, 0, 1))
    gr = st(0.15, 0.55, T.fbm(5, 6, 0.6, 11))
    col = lerp(col, (0.24, 0.27, 0.19), gr * 0.35)
    save("birke", T, col, h, np.clip(0.62 + 0.2 * narbe - 0.1 * pap, 0, 1), size=0.7, depth=0.010)


def t_blatt():
    """Blattwerk ohne feste Farbe: Adern und Flecken, Farbe kommt aus dem Material"""
    T = Tile(1024, 43)
    f1, f2, c = T.worley(26, seed=1)
    ad = st(0.10, 0.0, f2 - f1)
    n = T.fbm(8, 6, 0.6, 2)
    h = rng01(0.5 * n - 0.5 * ad + 0.2 * c)
    col = lerp((0.30, 0.36, 0.16), (0.62, 0.66, 0.34), rng01(n + 0.4 * c))
    col = lerp(col, (0.50, 0.28, 0.12), st(0.18, 0.42, T.fbm(5, 5, 0.6, 4)) * 0.8)
    col = lerp(col, col * 1.4 + 0.02, ad * 0.5)
    save("laubwerk", T, col, h, 0.42 + 0.25 * rng01(n), size=0.3, depth=0.002)


TEX = dict(birke=t_birke, laubwerk=t_blatt)
