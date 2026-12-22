"""Jade und alter Knochen"""

import numpy as np

from textures import Tile, lerp, rng01, save, st


def o_jade():
    """Trübe Jade: wolkige Tiefe, dunkle Einschlüsse, Haarrisse mit Schmutz, matt gegriffen"""
    T = Tile(2048, 201)
    u, v = T.warp(3, 0.10)
    wol = rng01(T.fbm(3, 7, 0.60, 1, None, u, v))
    ader = st(0.62, 0.96, T.fbm(4, 6, 0.55, 2, "ridge", u, v))
    fl = st(0.18, 0.5, T.fbm(18, 5, 0.6, 3))
    g1, g2, gc = T.worley(6, seed=4, u=u, v=v)
    riss = st(0.022, 0.0, g2 - g1) * st(0.0, 0.35, T.fbm(5, 4, 0.5, 5))
    rost = st(0.20, 0.55, T.fbm(4, 7, 0.64, 6))
    sc = T.scratches(900, 0.05, 0.8, 7)
    korn = T.fbm(180, 3, 0.6, 8)
    narb = (
        st(0.34, 0.12, T.worley(48, seed=9)[0]) * (T.worley(48, seed=9)[2] > 0.72) * st(-0.1, 0.3, T.fbm(7, 4, seed=10))
    )
    c = lerp((0.075, 0.170, 0.118), (0.285, 0.425, 0.325), wol)
    c = lerp(c, (0.43, 0.52, 0.43), ader * 0.55)
    c = lerp(c, (0.030, 0.068, 0.048), fl * 0.55)
    c = lerp(c, (0.20, 0.145, 0.068), rost * 0.42 * (0.5 + 0.5 * korn))
    c = lerp(c, (0.035, 0.028, 0.018), riss * 0.85 + narb * 0.6)
    c = lerp(c, (0.42, 0.50, 0.43), sc * 0.18)
    save(
        "o_jade",
        T,
        c,
        np.clip(0.6 + 0.10 * wol + 0.04 * korn - 0.45 * riss - 0.05 * sc - 0.30 * narb, 0, 1),
        np.clip(0.27 + 0.20 * rost + 0.35 * riss + 0.12 * (1 - wol) + 0.10 * sc + 0.3 * narb + 0.05 * korn, 0.1, 1),
        0.0,
        size=0.12,
        depth=0.0009,
        ao=0.6,
    )


def o_knochen():
    """Alter Knochen: gelbbraun, Haarrisse längs, poröse Stellen, Algen in den Ritzen, abgegriffene Kuppen"""
    T = Tile(2048, 204)
    u, v = T.warp(5, 0.04)
    f = T.fbm(4, 7, 0.6, 1, None, u, v)
    laengs = T.fbm((70, 8), 5, 0.62, 2, "ridge", u, v)
    rs = st(0.72, 0.98, T.fbm((22, 3), 6, 0.58, 3, "ridge", u, v)) * st(-0.15, 0.25, T.fbm(5, 4, seed=4))
    p1, _, pc = T.worley(120, 90, seed=5, u=u, v=v)
    por = st(0.42, 0.10, p1) * (pc > 0.35) * st(0.02, 0.32, T.fbm(6, 6, 0.6, 6))
    alg = st(0.10, 0.46, T.fbm(5, 7, 0.66, 7))
    k = T.fbm(150, 3, 0.6, 8)
    fl = st(0.2, 0.5, T.fbm(11, 6, 0.62, 9))
    h = np.clip(0.62 + 0.10 * f + 0.06 * laengs - 0.42 * rs - 0.36 * por + 0.04 * k, 0, 1)
    c = lerp((0.22, 0.160, 0.095), (0.50, 0.420, 0.295), rng01(f + 0.4 * laengs))
    c = lerp(c, (0.135, 0.088, 0.046), fl * 0.50)
    c = lerp(c, (0.078, 0.082, 0.036), alg * 0.55 * (1 - 0.4 * h))
    c = lerp(c, (0.040, 0.028, 0.017), np.clip(rs * 0.9 + por * 0.75, 0, 1))
    save(
        "o_knochen",
        T,
        c,
        h,
        np.clip(0.50 + 0.22 * alg + 0.2 * rs - 0.10 * rng01(f) + 0.05 * k, 0.2, 1),
        0.0,
        size=0.22,
        depth=0.0020,
        ao=0.9,
    )
