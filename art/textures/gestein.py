"""Fels, Granit, Mauerwerk und Eis"""

import numpy as np

from .muster import Tile, lerp, rng01, st
from .speichern import save


def rock():
    """Gebrochener Fels: schräge Bruchflächen in drei Größen, Schichtung, wenige Risse, Flechten in Mulden"""
    T = Tile(4096, 5)
    u, v = T.warp(3, 0.10, 0, 5)
    a, ea, ca = T.facetten(4, 6, 1, 0.9, u, v)
    u2, v2 = T.warp(9, 0.022, 3, 4)
    b, eb, cb = T.facetten(11, 19, 2, 0.9, u2, v2)
    c, ec, cc = T.facetten(34, 60, 3, 0.9, *T.warp(24, 0.008, 5, 4))
    lay = T.fbm((2, 22), 6, 0.58, 3, "ridge", u, v)
    korn = T.fbm(40, 6, 0.66, 4)
    grob = T.fbm(5, 8, 0.55, 6)
    riss = st(0.05, 0, np.abs(T.fbm(4, 6, 0.55, 10, u=u, v=v))) * st(0.0, 0.3, T.fbm(3, 3, seed=21))
    kante = 0.5 * st(0.10, 0, ea) + 0.35 * st(0.12, 0, eb)
    h = rng01(
        0.95 * T.blur(a, 2)
        + 0.42 * T.blur(b, 1)
        + 0.13 * c
        + 0.30 * lay
        + 0.55 * grob
        + 0.085 * korn
        - 0.55 * riss
        - 0.10 * kante
    )
    hohl = np.clip((T.blur(h, 60) - h) * 7, 0, 1)
    grat = np.clip((h - T.blur(h, 14)) * 16, 0, 1)
    col = lerp(
        (0.062, 0.062, 0.066),
        (0.215, 0.203, 0.188),
        rng01(0.55 * ca + 0.35 * cb + 0.25 * cc + 0.8 * grob + 0.35 * lay + 0.25 * korn),
    )
    col = lerp(col, (0.175, 0.118, 0.070), 0.62 * st(0.02, 0.42, T.fbm(4, 7, 0.62, 9) + 0.25 * lay))
    col = lerp(col, (0.040, 0.040, 0.046), 0.75 * hohl)
    col = lerp(col, (0.36, 0.345, 0.32), 0.55 * grat)
    col = lerp(col, (0.012, 0.012, 0.014), 0.85 * riss)
    quarz = st(0.014, 0.0, np.abs(T.fbm((3, 5), 6, 0.6, 12, u=u, v=v)))
    col = lerp(col, (0.50, 0.48, 0.45), quarz * 0.6)
    li = st(0.10, 0.26, T.fbm(10, 8, 0.74, 11)) * st(0.0, 0.22, T.fbm(3, 4, seed=13))
    col = lerp(col, lerp((0.10, 0.115, 0.055), (0.30, 0.29, 0.17), rng01(T.fbm(70, 4, seed=14))), li * 0.7)
    save("rock", T, col, h, np.clip(0.84 - 0.22 * quarz + 0.08 * li - 0.14 * grat, 0.3, 1), size=2.0, depth=0.17)


def granit():
    """verwitterter Granit: Korn aus Quarz, Feldspat und Glimmer, Abplatzungen, wenige Risse, Flechten"""
    T = Tile(4096, 31)
    u, v = T.warp(3, 0.05)
    big = T.fbm(3, 6, 0.58, 1)
    mid = T.fbm(9, 7, 0.58, 2, "billow", u, v)
    scal = T.fbm((4, 11), 7, 0.56, 3, "ridge", u, v)
    pit = T.fbm(64, 6, 0.62, 4)
    f1, f2, c = T.worley(13, seed=1, u=(u + 0.03 * T.fbm(20, 4, seed=40)) % 1, v=(v + 0.03 * T.fbm(20, 4, seed=41)) % 1)
    spall = (c > 0.60) * st(0.62, 0.50, f1 + 0.12 * T.fbm(30, 5, seed=42))
    p1, _, pc = T.worley(110, seed=2)
    hole = st(0.36, 0.10, p1) * (pc > 0.80)
    ln_ = np.abs(T.fbm(3, 7, 0.55, 10, u=u, v=v))
    gate = st(-0.02, 0.22, T.fbm(4, 3, seed=11))
    crack = st(0.011, 0.001, ln_) * gate
    hair = st(0.010, 0.0, np.abs(T.fbm(8, 6, 0.58, 12, u=u, v=v))) * st(0.05, 0.3, T.fbm(5, 3, seed=13))
    k1, k2, kc = T.worley(430, seed=6)
    g1, g2, gc = T.worley(230, seed=7)
    q = st(0.0, 0.30, k2 - k1)
    h = rng01(
        0.40 * big
        + 0.36 * mid
        + 0.22 * scal
        + 0.13 * pit
        - 0.30 * spall * (0.6 + 0.4 * mid)
        - 0.55 * crack
        - 0.10 * hair
        - 0.22 * hole
        + 0.035 * (kc - 0.5)
        + 0.03 * (gc - 0.5)
    )
    col = lerp((0.075, 0.078, 0.086), (0.250, 0.246, 0.238), rng01(big + 0.8 * mid + 0.6 * pit))
    gr = lerp((0.055, 0.055, 0.060), (0.50, 0.49, 0.47), kc**1.6)
    col = lerp(col, gr, 0.34 * q * (0.4 + 0.6 * st(0.2, 0.8, rng01(mid))))
    col = lerp(col, (0.30, 0.245, 0.205), 0.30 * (gc > 0.72) * st(0.0, 0.3, g2 - g1))
    col = lerp(col, (0.31, 0.30, 0.285), 0.45 * spall)
    rust = st(0.12, 0.5, T.fbm((6, 3), 6, 0.62, 20))
    col = lerp(col, (0.150, 0.098, 0.058), 0.30 * rust)
    streak = st(0.05, 0.45, T.fbm((26, 3), 5, 0.6, 21))
    col = lerp(col, (0.050, 0.052, 0.056), 0.38 * streak)
    col = lerp(col, (0.020, 0.020, 0.022), 0.85 * crack + 0.4 * hair + 0.55 * hole)
    # Flechten: runde, vom Rand her wachsende Rosetten in zwei Arten
    li = 0
    for n, sd, thr, a, b in (
        (9, 50, 0.86, (0.17, 0.19, 0.145), (0.33, 0.35, 0.28)),
        (26, 51, 0.955, (0.20, 0.105, 0.022), (0.36, 0.20, 0.045)),
        (22, 52, 0.86, (0.20, 0.21, 0.185), (0.38, 0.39, 0.355)),
    ):
        r1, _, rc = T.worley(
            n,
            seed=sd,
            u=(u + 0.55 / n * T.fbm(2 * n, 6, 0.68, sd + 20)) % 1,
            v=(v + 0.55 / n * T.fbm(2 * n, 6, 0.68, sd + 21)) % 1,
        )
        R = 0.14 + 0.34 * np.modf(rc * 17.3)[0]
        ring = r1 / R
        tex = rng01(T.fbm(170, 4, 0.7, sd + 23, "billow") + 0.5 * T.fbm(60, 5, 0.65, sd + 24))
        m = (rc > thr) * st(1.05, 0.80, ring + 0.35 * (tex - 0.5))
        m = m * st(0.18, 0.52, tex * 0.75 + 0.45 * st(0.15, 0.9, ring))
        col = lerp(col, lerp(a, b, np.clip(ring * 0.55 + tex * 0.5, 0, 1)), m * 0.78)
        li = np.maximum(li, m)
        h = h + 0.030 * m * (tex - 0.1)
    col = col * (0.62 + 0.62 * rng01(h))[..., None]
    save(
        "granit",
        T,
        col,
        np.clip(h, 0, 1),
        np.clip(0.80 + 0.10 * li - 0.16 * q * (kc > 0.8) + 0.06 * pit - 0.12 * streak, 0.3, 1),
        size=2.0,
        depth=0.10,
    )


def ruin():
    """behauene, verwitterte Steinquader mit Fugen und eingeritzten Bändern"""
    T = Tile(4096, 6)
    rows = 6
    y = T.v * rows
    r = np.floor(y).astype(int)
    fy = y - r
    rs = np.random.RandomState(5)
    edges = [np.sort((np.arange(3) + rs.uniform(-0.17, 0.17, 3) + 0.5 * (i % 2) / 1.0) / 3 % 1) for i in range(rows)]
    wu = T.u + 0.006 * T.fbm(9, 4, seed=1)
    wy = fy + 0.05 * T.fbm(8, 4, seed=2)
    dx = np.ones_like(T.u)
    bid = np.zeros_like(T.u)
    for i in range(rows):
        m = r == i
        uu = wu[m] % 1
        e = edges[i]
        d = np.min(np.abs((uu[:, None] - e[None] + 0.5) % 1 - 0.5), 1)
        dx[m] = d * rows
        bid[m] = (np.searchsorted(e, uu) % 3) * 0.31 + i * 0.173
    dist = np.minimum(dx, np.minimum(wy, 1 - wy))
    bid = np.modf(np.sin(bid * 91.7) * 437.5)[0] * 0.5 + 0.5
    joint = st(0.045, 0.012, dist)
    bev = st(0.0, 0.11, dist)
    pit = T.fbm(30, 7, 0.64, 3)
    tool = T.fbm((90, 24), 4, 0.55, 4, "ridge")
    dmg = st(0.12, 0.42, T.fbm(6, 7, 0.62, 6) + 0.5 * (1 - bev))
    g1, g2, gc = T.worley(26, seed=7)
    chip = st(0, 0.1, g2 - g1) * (0.5 + 0.5 * gc)
    h = np.clip(
        0.30 + 0.42 * bev + 0.10 * (bid - 0.5) + 0.09 * pit + 0.035 * tool - dmg * (0.20 + 0.12 * chip) - 0.18 * joint,
        0,
        1,
    )
    big = T.fbm(3, 5, 0.6, 8)
    col = lerp((0.105, 0.100, 0.098), (0.265, 0.250, 0.230), rng01(pit + 0.8 * big + 0.9 * bid))
    col = lerp(col, (0.20, 0.165, 0.125), 0.4 * st(0.1, 0.5, T.fbm(4, 5, 0.6, 9)))
    col = lerp(col, (0.035, 0.032, 0.032), 0.85 * joint + 0.25 * dmg)
    streak = st(0.1, 0.5, T.fbm((28, 3), 5, 0.6, 21))
    col = lerp(col, (0.055, 0.056, 0.058), 0.45 * streak)
    li = st(0.17, 0.28, T.fbm(9, 8, 0.7, 11))
    col = lerp(col, (0.20, 0.22, 0.11), li * 0.6)
    moss = joint * st(-0.1, 0.2, T.fbm(7, 5, seed=30))
    col = lerp(col, (0.045, 0.065, 0.022), moss * 0.8)
    save("ruin", T, col, h, np.clip(0.84 - 0.10 * streak + 0.05 * li, 0, 1), size=3.0, depth=0.10)


def ice():
    T = Tile(2048, 7)
    u, v = T.warp(3, 0.10)
    f1, f2, c = T.worley(4, seed=1, u=u, v=v)
    cr = st(0.035, 0.0, f2 - f1)
    g1, g2, _ = T.worley(9, seed=2, u=u, v=v)
    cr2 = st(0.022, 0, g2 - g1) * st(-0.1, 0.3, T.fbm(3, 3, seed=3))
    cloud = st(-0.2, 0.5, T.fbm(5, 6, 0.6, 4))
    b1, _, bc = T.worley(90, seed=5)
    bub = st(0.30, 0.12, b1) * (bc > 0.82) * cloud
    frost = st(0.10, 0.42, T.fbm(7, 7, 0.66, 6))
    h = rng01(0.4 * T.fbm(4, 4, seed=8) - 0.45 * cr - 0.2 * cr2 + 0.12 * frost + 0.05 * c)
    col = lerp((0.035, 0.120, 0.190), (0.22, 0.42, 0.54), cloud)
    col = lerp(col, (0.70, 0.84, 0.92), np.clip(cr * 0.85 + cr2 * 0.6 + bub * 0.7, 0, 1))
    col = lerp(col, (0.86, 0.91, 0.96), frost * 0.75)
    save("ice", T, col, h, np.clip(0.07 + 0.55 * frost + 0.25 * cr, 0, 1), size=1.5, depth=0.02, ao=0.4, mask=1 - frost)
