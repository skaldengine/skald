"""Verdorrte Haut und Drachenschuppen"""

import numpy as np

from textures import Tile, lerp, rng01, save, st


def o_haut():
    """Steingraue, verdorrte Haut: feines Runzelnetz, Altersflecken, Schorf, kalkiger Belag"""
    T = Tile(2048, 205)
    u, v = T.warp(8, 0.035)
    r1 = T.fbm((24, 40), 6, 0.60, 1, "ridge", u, v)
    g1, g2, _ = T.worley(58, 84, seed=2, u=u, v=v)
    netz_ = st(0.0, 0.30, g2 - g1)
    g3, g4, _ = T.worley(150, 180, seed=3, u=u, v=v)
    fein = st(0, 0.32, g4 - g3)
    fleck = st(0.10, 0.42, T.fbm(8, 7, 0.66, 4))
    blass = rng01(T.fbm(3, 6, 0.6, 5))
    kalk = st(0.22, 0.50, T.fbm(10, 7, 0.64, 6))
    k = T.fbm(200, 3, 0.6, 7)
    falt = st(0.66, 0.97, r1)
    h = np.clip(0.42 + 0.09 * netz_ + 0.07 * fein - 0.30 * falt + 0.10 * blass + 0.05 * k + 0.10 * kalk, 0, 1)
    c = lerp((0.105, 0.100, 0.082), (0.265, 0.250, 0.208), 0.45 * blass + 0.4 * h + 0.15 * k)
    c = lerp(c, (0.085, 0.052, 0.040), fleck * 0.60)
    c = lerp(c, (0.34, 0.345, 0.30), kalk * 0.30)
    c = lerp(c, (0.036, 0.030, 0.022), falt * 0.70 + 0.07 * (1 - netz_))
    save(
        "o_haut",
        T,
        c,
        h,
        np.clip(0.52 + 0.20 * kalk - 0.08 * netz_ + 0.10 * fleck + 0.05 * k, 0.2, 1),
        0.0,
        size=0.13,
        depth=0.0013,
        ao=0.8,
    )


def o_schuppe():
    """Drachenhaut: fast schwarze Jade, wolkig, Ocker und Kalk in Flecken, matt gescheuert"""
    T = Tile(1024, 221)
    u, v = T.warp(4, 0.06)
    w = T.fbm(4, 7, 0.62, 1, None, u, v)
    f = st(0.05, 0.45, T.fbm(7, 7, 0.66, 2))
    d = st(0.0, 0.4, T.fbm(11, 6, 0.62, 3))
    k = T.fbm(150, 3, 0.6, 4)
    r = st(0.80, 0.98, T.fbm((60, 14), 5, 0.6, 5, "ridge", u, v))
    sc = T.scratches(500, 0.05, 0.8, 6)
    c = lerp((0.014, 0.030, 0.024), (0.050, 0.092, 0.062), rng01(w + 0.3 * k))
    c = lerp(c, (0.105, 0.085, 0.042), f * 0.55)
    c = lerp(c, (0.008, 0.012, 0.010), d * 0.6)
    c = lerp(c, (0.17, 0.17, 0.135), sc * 0.30)
    save(
        "o_schuppe",
        T,
        c,
        np.clip(0.6 + 0.12 * w + 0.06 * k - 0.25 * r - 0.06 * sc, 0, 1),
        np.clip(0.40 + 0.22 * f + 0.18 * d - 0.05 * w + 0.06 * k, 0.2, 1),
        0.0,
        size=0.1,
        depth=0.0009,
        ao=0.7,
    )
