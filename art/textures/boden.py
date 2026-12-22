"""Schnee, Erde und Asche"""

import numpy as np

from .muster import F, Tile, lerp, rng01, st
from .speichern import save


def snow_fresh():
    T = Tile(4096, 1)
    big = T.fbm(3, 4, seed=1)
    drift = T.fbm((5, 9), 4, 0.45, 2, "billow")
    clump = T.fbm(24, 5, 0.55, 3, "billow")
    f1, f2, c = T.worley(260, seed=4)
    g1, g2, gc = T.worley(700, seed=5)
    grain = (1 - np.clip(f1 * 1.5, 0, 1)) * (0.4 + 0.6 * c)
    fine = 1 - np.clip(g1 * 1.4, 0, 1)
    pits = st(0.18, 0.5, T.fbm(60, 4, 0.55, 7))
    h = rng01(0.55 * big + 0.28 * drift + 0.20 * clump + 0.055 * grain + 0.02 * fine - 0.06 * pits)
    col = lerp((0.80, 0.86, 0.94), (0.93, 0.95, 0.98), rng01(clump + 0.6 * big))
    col = lerp(col, (0.70, 0.79, 0.90), 0.45 * pits)
    col = lerp(col, (0.97, 0.98, 1.0), 0.4 * grain)
    # Maske: einzelne spiegelnde Eiskristalle für das Glitzern
    save(
        "snow_fresh",
        T,
        col,
        h,
        0.58 + 0.18 * fine - 0.10 * grain,
        size=2.0,
        depth=0.055,
        ao=0.55,
        mask=(gc > 0.93) * fine,
    )


def snow_packed():
    """festgetretener Schnee: überlagerte Mulden, Krümel, vereiste Stellen"""
    T = Tile(2048, 2)
    u, v = T.warp(5, 0.05)
    soft = T.fbm(6, 5, 0.52, 3)
    f1, _, c = T.worley(9, seed=1, u=u, v=v)
    dent = st(0.75, 0.15, f1) * (0.35 + 0.65 * c)
    chunk = T.fbm(16, 6, 0.58, 3, "billow", u, v)
    k1, _, kc = T.worley(46, seed=6, u=u, v=v)
    crumb = st(0.42, 0.12, k1) * (kc > 0.72)
    g1, _, gc = T.worley(300, seed=5)
    grain = 1 - np.clip(g1 * 1.4, 0, 1)
    h = rng01(0.55 * soft - 0.42 * dent + 0.26 * chunk + 0.30 * crumb + 0.05 * grain)
    ice = st(0.05, 0.35, T.fbm(5, 5, 0.6, 12)) * dent
    col = lerp((0.66, 0.75, 0.86), (0.89, 0.93, 0.97), rng01(h + 0.25 * chunk))
    col = lerp(col, (0.50, 0.63, 0.76), ice * 0.5)
    dirt = st(0.10, 0.5, T.fbm(9, 6, 0.65, 20))
    col = lerp(col, (0.45, 0.40, 0.35), dirt * 0.14)
    save(
        "snow_packed",
        T,
        col,
        h,
        0.60 - 0.30 * ice + 0.1 * grain,
        size=1.5,
        depth=0.05,
        ao=0.6,
        mask=(gc > 0.95) * grain,
    )


def soil():
    """Aufgetaute Erde: Klumpen, Kiesel in vielen Größen, nasse Mulden, Nadeln, Halme"""
    T = Tile(4096, 3)
    u, v = T.warp(5, 0.05)
    kl, e, c = T.facetten(20, 20, 1, 0.7, u, v)
    klump = T.fbm(13, 7, 0.62, 2, "billow", u, v)
    fein = T.fbm(90, 5, 0.62, 5, "billow")
    stein = np.zeros((T.n, T.n), F)
    sc = stein.copy()
    for n, w, q in ((17, 0.80, 0.42), (41, 0.70, 0.40), (95, 0.62, 0.38)):
        f1, _, k = T.worley(n, seed=n, u=u, v=v)
        m = np.sqrt(np.clip(1 - ((f1 + 0.06 * T.fbm(n * 3, 3, seed=n + 1)) / q) ** 2, 0, 1)) * (k > w)
        s = m * 17 / n * 1.15
        sc = np.where(s > stein, k * 7 % 1, sc)
        stein = np.maximum(stein, s)
    da = st(0.02, 0.10, stein)
    h = rng01(0.50 * klump + 0.16 * T.blur(kl, 3) + 0.10 * fein + 0.85 * stein + 0.35 * T.fbm(3, 4, seed=8))
    nass = st(0.52, 0.30, h) * (1 - da)
    col = lerp((0.034, 0.022, 0.014), (0.150, 0.102, 0.066), rng01(klump + 0.5 * fein + 0.2 * c))
    col = lerp(col, lerp((0.075, 0.072, 0.070), (0.27, 0.25, 0.225), sc), da * 0.95)
    col = col * (1 - 0.55 * nass[..., None])
    n1 = T.scratches(2600, 0.016, 1.0, 5)
    n2 = T.scratches(700, 0.045, 1.0, 6)
    col = lerp(col, (0.20, 0.105, 0.038), n1)
    col = lerp(col, (0.36, 0.29, 0.15), n2)
    h = np.clip(h + 0.05 * n1 + 0.08 * n2, 0, 1)
    save("soil", T, col, h, 0.88 - 0.50 * nass, size=1.5, depth=0.075)


def ash():
    T = Tile(2048, 4)
    u, v = T.warp(7, 0.05)
    f1, f2, c = T.worley(18, seed=1, u=u, v=v)
    coal = st(0.55, 0.40, f1) * (c > 0.42)
    q1, q2, qc = T.worley(64, seed=6)
    crack = st(0.12, 0, q2 - q1)
    fluff = T.fbm(14, 6, 0.6, 3, "billow")
    h = rng01(
        0.4 * fluff
        + 0.9 * coal * np.sqrt(np.clip(1 - f1 * 1.2, 0, 1))
        - 0.14 * crack * coal
        + 0.05 * T.fbm(200, 3, seed=9)
    )
    col = lerp((0.14, 0.135, 0.13), (0.42, 0.41, 0.395), rng01(fluff))
    col = lerp(col, lerp((0.006, 0.006, 0.007), (0.045, 0.042, 0.040), qc), coal)
    col = lerp(col, (0.33, 0.32, 0.31), coal * st(0.35, 0.6, T.fbm(30, 5, 0.6, 13)) * 0.7)
    glow = coal * crack * st(0.0, 0.35, T.fbm(4, 4, 0.55, 17))
    save("ash", T, col, h, 0.88 - 0.25 * coal, size=1.0, depth=0.05, mask=glow)
