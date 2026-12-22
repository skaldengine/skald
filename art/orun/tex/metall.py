"""Gold und Grünspan"""

import numpy as np

from textures import Tile, lerp, rng01, save, st


def o_gold():
    """Abgegriffene Feuervergoldung: matt, in den Vertiefungen dunkel, an Druckstellen kommt Bronze durch"""
    T = Tile(1024, 202)
    f = T.fbm(12, 7, 0.62, 1)
    k = T.fbm(90, 4, 0.6, 2)
    durch = st(0.08, 0.46, T.fbm(5, 7, 0.66, 3))
    sc = T.scratches(500, 0.06, 1.0, 4)
    d = st(0.16, 0.5, T.fbm(20, 5, 0.62, 5))
    h = np.clip(0.6 + 0.10 * f + 0.10 * k - 0.10 * sc - 0.12 * durch, 0, 1)
    c = lerp((0.40, 0.235, 0.075), (0.72, 0.47, 0.19), rng01(f + 0.4 * k))
    c = lerp(c, (0.120, 0.070, 0.034), durch * 0.75)
    c = lerp(c, (0.045, 0.034, 0.022), d * 0.55)
    save(
        "o_gold",
        T,
        c,
        h,
        np.clip(0.30 + 0.22 * durch + 0.25 * d + 0.10 * k - 0.05 * sc, 0.12, 1),
        np.clip(1 - 0.25 * durch - 0.55 * d, 0, 1),
        size=0.12,
        depth=0.0007,
        ao=0.6,
    )


def o_gruen():
    """Bronze, lange im Wasser: dunkelbraune Haut, stumpfer Grünspan in Schichten, Kalkränder"""
    T = Tile(2048, 203)
    u, v = T.warp(6, 0.05)
    a = T.fbm(5, 8, 0.64, 1, None, u, v)
    b = T.fbm(17, 7, 0.62, 2)
    k = T.fbm(120, 4, 0.62, 3)
    gr = st(-0.10, 0.22, a + 0.30 * b)
    dick = st(0.12, 0.38, a + 0.45 * b + 0.10 * k)
    kalk = st(0.05, 0.0, np.abs(a + 0.25 * b - 0.06)) * st(-0.1, 0.4, T.fbm(9, 5, seed=5))
    pf, _, pc = T.worley(64, seed=6, u=u, v=v)
    pore = st(0.36, 0.1, pf) * (pc > 0.6) * gr
    lauf = st(0.1, 0.55, T.fbm((26, 3), 5, 0.6, 7))
    h = np.clip(0.35 + 0.20 * gr + 0.24 * dick * (1 + 0.5 * k) + 0.07 * b - 0.28 * pore + 0.12 * kalk, 0, 1)
    c = lerp((0.050, 0.034, 0.022), (0.150, 0.092, 0.046), rng01(b + 0.5 * k))
    c = lerp(c, lerp((0.040, 0.092, 0.070), (0.130, 0.245, 0.185), rng01(k + 0.8 * b)), gr * 0.80)
    c = lerp(c, lerp((0.105, 0.205, 0.165), (0.27, 0.40, 0.33), rng01(k)), dick * 0.60)
    c = lerp(c, (0.46, 0.47, 0.40), kalk * 0.42)
    c = lerp(c, (0.020, 0.030, 0.022), pore * 0.8 + lauf * 0.30 * gr)
    save(
        "o_gruen",
        T,
        c,
        h,
        np.clip(0.42 + 0.38 * gr + 0.12 * dick + 0.05 * k, 0.15, 1),
        np.clip(0.95 - 1.0 * gr, 0, 1),
        size=0.24,
        depth=0.0022,
        ao=0.8,
    )
