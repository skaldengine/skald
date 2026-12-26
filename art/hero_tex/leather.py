import numpy as np

from textures import Tile, lerp, rng01, save, st


def h_leather():
    T = Tile(2048, 104)
    u, v = T.warp(9, 0.03)
    u2, v2 = T.warp(23, 0.010, 7)
    scar = T.fbm(105, 5, 0.62, 1, "billow", u2, v2)
    g1, g2, gc = T.worley(150, 118, seed=2, u=u2, v=v2)
    cell = st(0.0, 0.34, g2 - g1)
    kink = st(0.62, 0.97, T.fbm((7, 10), 6, 0.60, 3, "ridge", u, v))
    fine = st(0.55, 0.95, T.fbm((26, 32), 4, 0.6, 4, "ridge", u2, v2))
    big = T.fbm(4, 6, 0.6, 5)
    sc = T.scratches(260, 0.05, 1.1, 6)
    down = st(0.08, 0.5, T.fbm(6, 7, 0.64, 8))
    h = rng01(0.34 * rng01(scar) + 0.16 * cell * (0.6 + 0.4 * gc) - 0.42 * kink - 0.20 * fine - 0.14 * sc + 0.12 * big)
    c = lerp((0.022, 0.013, 0.009), (0.092, 0.050, 0.030), rng01(h + 0.5 * big))
    c = lerp(c, (0.185, 0.108, 0.064), down * 0.42 * h)
    c = lerp(c, (0.21, 0.135, 0.085), sc * 0.45)
    c = lerp(c, (0.012, 0.008, 0.006), kink * 0.55)
    save(
        "h_leather",
        T,
        c,
        h,
        np.clip(0.60 - 0.16 * (1 - down) * h + 0.14 * down + 0.12 * kink, 0.2, 1),
        size=0.26,
        depth=0.0020,
    )


def h_mud():
    T = Tile(2048, 113)
    u, v = T.warp(8, 0.03)
    f = T.fbm(9, 7, 0.6, 1, "billow", u, v)
    g1, g2, gc = T.worley(15, seed=2, u=u, v=v)
    crack = st(0.07, 0.0, g2 - g1) * st(-0.05, 0.3, T.fbm(4, 4, seed=3))
    k = T.fbm(120, 4, 0.62, 4)
    s1, _, sc = T.worley(60, seed=5)
    grain = st(0.35, 0.1, s1) * (sc > 0.8)
    h = rng01(0.5 * f + 0.16 * k + 0.25 * grain - 0.55 * crack)
    c = lerp((0.070, 0.050, 0.034), (0.255, 0.195, 0.138), rng01(f + 0.6 * k))
    c = lerp(c, (0.032, 0.022, 0.015), crack * 0.8)
    c = lerp(c, (0.30, 0.27, 0.235), grain * 0.4)
    save("h_mud", T, c, h, 0.92, size=0.25, depth=0.004)
