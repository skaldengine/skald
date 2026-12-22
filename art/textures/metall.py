"""Rost, Gold, Stahl, Eisen, Kettenhemd und Email"""

import numpy as np

from .muster import F, Tile, lerp, rng01, st
from .speichern import save


def rost():
    """altes Eisen: Schmiedehaut, Rostblüten, tiefe Narben"""
    T = Tile(2048, 33)
    u, v = T.warp(6, 0.04)
    big = T.fbm(4, 6, 0.6, 1)
    r = st(-0.15, 0.30, T.fbm(7, 7, 0.66, 2, u=u, v=v))
    f1, _, c = T.worley(70, seed=3, u=u, v=v)
    scar = st(0.45, 0.1, f1) * (c > 0.62) * r
    fl = T.fbm(40, 6, 0.64, 4, "billow")
    g1, _, gc = T.worley(300, seed=5)
    h = rng01(0.4 * big + 0.45 * r * fl - 0.55 * scar + 0.05 * gc)
    col = lerp((0.060, 0.058, 0.058), (0.150, 0.148, 0.150), rng01(fl + big))
    rc = lerp((0.070, 0.022, 0.009), (0.310, 0.112, 0.030), rng01(fl + 0.7 * big + 0.5 * gc))
    col = lerp(col, rc, r)
    col = lerp(col, (0.028, 0.012, 0.008), 0.8 * scar)
    save(
        "rost",
        T,
        col,
        h,
        np.clip(0.46 + 0.42 * r + 0.1 * fl, 0, 1),
        metal=np.clip(1 - r * 1.1, 0, 1),
        size=0.5,
        depth=0.010,
    )


def gold():
    T = Tile(2048, 11)
    ham = T.worley(26, seed=1)[0]
    d = T.fbm(5, 6, 0.6, 2)
    fine = T.scratches(2600, 0.05, 1.0, 3)
    deep = T.scratches(120, 0.10, 1.7, 4)
    pit = st(0.26, 0.5, T.fbm(80, 4, 0.6, 5))
    tar = st(0.05, 0.45, d + 0.25 * T.fbm(30, 5, 0.6, 7))
    h = np.clip(0.62 + 0.22 * ham * ham - 0.20 * deep - 0.05 * fine - 0.16 * pit, 0, 1)
    col = lerp((0.90, 0.585, 0.205), (0.98, 0.72, 0.34), rng01(d))
    col = lerp(col, (0.42, 0.235, 0.075), tar * 0.55)
    col = lerp(col, (0.12, 0.065, 0.025), pit * 0.6)
    save(
        "gold",
        T,
        col,
        h,
        np.clip(0.17 + 0.12 * fine + 0.24 * tar + 0.3 * pit + 0.1 * deep, 0, 1),
        1 - 0.25 * pit,
        size=0.25,
        depth=0.0022,
        ao=0.6,
    )


def steel():
    """geschliffene Klinge, Schliff entlang U"""
    T = Tile(2048, 12)
    br = T.fbm((6, 380), 3, 0.65, 1)
    br2 = T.fbm((3, 90), 3, 0.6, 2)
    sc = T.scratches(500, 0.12, 1.0, 3, 0.0, 0.5)
    dm = np.sin((T.v * 9 + 1.1 * T.fbm(4, 5, 0.55, 5) + 0.6 * T.fbm((2, 8), 3, seed=6)) * 2 * np.pi) * 0.5 + 0.5
    stain = st(0.15, 0.5, T.fbm(6, 6, 0.62, 7))
    h = np.clip(0.6 + 0.10 * br + 0.05 * br2 - 0.3 * sc + 0.05 * dm, 0, 1)
    col = lerp((0.52, 0.535, 0.56), (0.70, 0.715, 0.735), dm * 0.6 + 0.4 * rng01(br2))
    col = lerp(col, (0.33, 0.33, 0.335), stain * 0.25)
    save(
        "steel",
        T,
        col,
        h,
        np.clip(0.16 + 0.05 * br + 0.10 * dm + 0.18 * sc + 0.16 * stain, 0.05, 1),
        1.0,
        size=0.25,
        depth=0.0008,
        ao=0.2,
    )


def iron():
    """dunkles, geschmiedetes Rüstungseisen mit Rost und Schrammen"""
    T = Tile(4096, 13)
    u, v = T.warp(6, 0.02)
    ham, _, hc = T.worley(20, seed=1, u=u, v=v)
    ham = np.clip(ham, 0, 1)
    f = T.fbm(20, 8, 0.6, 2)
    rust = st(0.10, 0.42, T.fbm(5, 8, 0.66, 3) + 0.10 * ham)
    pit = st(0.20, 0.5, T.fbm(70, 5, 0.62, 4)) * (0.35 + 0.65 * rust)
    deep = T.scratches(260, 0.09, 2.0, 5)
    fine = T.scratches(3500, 0.04, 1.0, 6)
    edge = st(0.55, 0.8, T.fbm(9, 5, seed=9))
    h = np.clip(0.55 + 0.28 * ham**2 + 0.05 * f - 0.22 * deep - 0.22 * pit + 0.05 * rust, 0, 1)
    col = lerp((0.085, 0.090, 0.098), (0.200, 0.205, 0.215), rng01(f + 0.3 * hc))
    col = lerp(col, (0.46, 0.47, 0.49), np.clip(deep * 0.8 + fine * 0.35, 0, 1))
    rc = lerp((0.085, 0.030, 0.012), (0.300, 0.120, 0.045), T.fbm(40, 5, 0.6, 12) * 0.5 + 0.5)
    col = lerp(col, rc, rust * 0.62)
    col = lerp(col, (0.02, 0.016, 0.014), pit * 0.6)
    save(
        "iron",
        T,
        col,
        h,
        np.clip(0.36 + 0.34 * rust + 0.2 * pit - 0.10 * deep + 0.06 * f - 0.08 * edge, 0.1, 1),
        np.clip(1 - 0.8 * rust - 0.3 * pit, 0, 1),
        size=0.8,
        depth=0.007,
    )


def enamel():
    T = Tile(2048, 14)
    cl = T.fbm(7, 6, 0.6, 1)
    sw = T.fbm(3, 5, 0.55, 2)
    sp, _, sc = T.worley(150, seed=3)
    fl = st(0.25, 0.1, sp) * (sc > 0.8)
    cr1, cr2, _ = T.worley(12, seed=5)
    crack = st(0.015, 0, cr2 - cr1) * st(0, 0.3, T.fbm(4, 4, seed=7))
    h = np.clip(0.6 + 0.12 * sw - 0.35 * crack, 0, 1)
    col = lerp((0.006, 0.018, 0.120), (0.018, 0.085, 0.400), rng01(cl + 0.5 * sw))
    col = lerp(col, (0.32, 0.42, 0.62), fl * 0.35)
    col = lerp(col, (0.01, 0.01, 0.02), crack)
    save(
        "enamel", T, col, h, np.clip(0.10 + 0.08 * rng01(cl) + 0.4 * crack, 0, 1), 0.0, size=0.12, depth=0.0006, ao=0.3
    )


def chain():
    """Kettenhemd: verschränkte Ringe mit echter Tiefe"""
    T = Tile(2048, 20)
    k = 18
    H = np.zeros((T.n, T.n), F)
    tone = np.zeros_like(H)
    rs = np.random.RandomState(4)
    for row in range(2):
        for tilt in (1,):
            x = T.u * k + (0.5 * row)
            y = T.v * k * 1.15 // 1 * 0 + T.v * 21 - 0.5 * row
            ix, iy = np.floor(x), np.floor(y)
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    cx, cy = ix + ox + 0.5, iy + oy + 0.5
                    dx, dy = x - cx, y - cy
                    r = np.hypot(dx, dy)
                    q = np.clip(1 - ((r - 0.56) / 0.155) ** 2, 0, 1)
                    s = 1 if row else -1
                    z = np.sqrt(q) * 0.42 + 0.30 + s * 0.26 * dy
                    z = np.where(q > 0, z, 0)
                    m = z > H
                    H = np.where(m, z, H)
                    tone = np.where(m, rs.rand(41, 41)[(cy.astype(int)) % 21, (cx.astype(int)) % k], tone)
    h = np.clip(H, 0, 1).astype(F)
    rust = st(0.1, 0.45, T.fbm(6, 7, 0.64, 6))
    col = lerp((0.12, 0.125, 0.135), (0.36, 0.37, 0.385), tone * 0.6 + 0.4 * h)
    col = lerp(col, (0.19, 0.080, 0.032), rust * 0.55)
    col = lerp(col, (0.008, 0.007, 0.007), st(0.12, 0.0, h))
    save(
        "chain",
        T,
        col,
        h,
        np.clip(0.34 + 0.34 * rust, 0, 1),
        np.where(h > 0.05, 1 - 0.7 * rust, 0.0),
        size=0.16,
        depth=0.005,
    )
