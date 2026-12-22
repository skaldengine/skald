"""Ranken- und Wolkenmuster: Borte und Brokat"""

import numpy as np

from held_form import spirale, spline
from sdf import F
from textures import Tile, lerp, rng01, st
from .saetze import platt


def muster(n, wieder, seed=0):
    """Ranken- und Wolkenmuster als Abstandsfeld in [0,1]², kachelt in u; wieder = Höhe/Breite"""
    a, b = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(int(n * wieder)) + 0.5) / n)
    D = np.full(a.shape, 9.0, F)

    def zug(q, r):
        nonlocal D
        q = np.asarray(q, float)
        q = spline(np.c_[q, np.broadcast_to(np.asarray(r, float), len(q))], max(len(q) * 6, 12))
        for o in (-1, 0, 1):
            for p0, p1 in zip(q[:-1], q[1:]):
                x0, x1 = min(p0[0], p1[0]) + o - 0.05, max(p0[0], p1[0]) + o + 0.05
                y0, y1 = min(p0[1], p1[1]) - 0.05, max(p0[1], p1[1]) + 0.05
                i0, i1, j0, j1 = [
                    int(np.clip(k * n, 0, l)) for k, l in ((x0, n), (x1, n), (y0, a.shape[0]), (y1, a.shape[0]))
                ]
                if i1 <= i0 or j1 <= j0:
                    continue
                X_, Y_ = a[j0:j1, i0:i1] - o, b[j0:j1, i0:i1]
                d = p1[:2] - p0[:2]
                t = np.clip(((X_ - p0[0]) * d[0] + (Y_ - p0[1]) * d[1]) / (d @ d + 1e-12), 0, 1)
                e = np.hypot(X_ - p0[0] - t * d[0], Y_ - p0[1] - t * d[1]) - (p0[2] + (p1[2] - p0[2]) * t)
                D[j0:j1, i0:i1] = np.minimum(D[j0:j1, i0:i1], e)

    return zug, lambda: D


def h_borte():
    """Brokatborte: 24 cm Rapport, 12 cm breit; Goldfaden auf dunklem Grund, abgewetzt. v = 0 innen, 1 außen am Saum"""
    n = 2048
    zug, fertig = muster(n, 0.5)
    W = 0.5
    for k in range(2):
        x = 0.25 + 0.5 * k
        s = 1 if k == 0 else -1
        m = 0.25
        for sx in (-1, 1):
            q = spirale((x + sx * 0.075, m + s * 0.030), 0.062, 0.010, 90 if s > 0 else -90, 1.45 * sx * s, 22)
            zug(q[::-1], np.linspace(0.0052, 0.0095, 22))
            zug(
                [(x + sx * 0.137 * 0 + sx * 0.075, m + s * 0.092), (x + sx * 0.03, m + s * 0.110), (x, m + s * 0.085)],
                [0.009, 0.008, 0.004],
            )
            zug(
                [
                    (x + sx * 0.137, m + s * 0.03),
                    (x + sx * 0.16, m - s * 0.05),
                    (x + sx * 0.215, m - s * 0.09),
                    (x + sx * 0.25, m - s * 0.06),
                ],
                [0.0085, 0.009, 0.0075, 0.004],
            )
            zug(
                [
                    (x + sx * 0.165, m - s * 0.055),
                    (x + sx * 0.14, m - s * 0.10),
                    (x + sx * 0.10, m - s * 0.105),
                    (x + sx * 0.085, m - s * 0.075),
                    (x + sx * 0.11, m - s * 0.06),
                ],
                [0.008, 0.008, 0.007, 0.006, 0.004],
            )
        for a in range(5):
            g = np.pi * (0.5 + a / 5 * 2)
            zug(
                [
                    (x + np.cos(g) * 0.010, m - s * 0.035 + np.sin(g) * 0.010),
                    (x + np.cos(g) * 0.030, m - s * 0.035 + np.sin(g) * 0.030),
                ],
                [0.007, 0.014],
            )
    D = fertig()
    a, b = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n // 2) + 0.5) / n)
    T = Tile(2048, 108)
    r = lambda y0, w: np.abs(b - y0) - w
    mae = np.minimum(np.abs(((a * 24) % 1) - 0.5) / 24 * 1.1, 9)
    zick = np.abs(b - (0.452 + 0.012 * np.abs(((a * 24) % 1) * 2 - 1))) - 0.0042
    zick2 = np.abs(b - (0.048 - 0.012 * np.abs(((a * 24) % 1) * 2 - 1))) - 0.0042
    D = np.minimum.reduce([D, r(0.415, 0.0055), r(0.085, 0.0055), r(0.483, 0.006), r(0.017, 0.006), zick, zick2])
    half = lambda q: q[: n // 2]
    T2 = Tile(n, 109)
    fa = 180
    sch = np.sin(T2.v * fa * 2 * np.pi) * 0.5 + 0.5
    ket = np.sin(T2.u * fa * 1.2 * 2 * np.pi) * 0.5 + 0.5
    stich = np.abs(((T2.u * fa * 0.6 + np.floor(T2.v * fa) * 0.37) % 1) - 0.5) * 2
    wear = half(st(0.02, 0.42, T2.fbm(5, 7, 0.62, 6)))
    fein = half(T2.fbm(260, 2, 0.6, 7))
    gold = st(0.0022, -0.0010, D + 0.0016 * half(T2.fbm(70, 3, 0.6, 3))) * (
        1 - 0.55 * wear * half(st(-0.1, 0.4, T2.fbm(26, 5, 0.6, 8)))
    )
    hg = 0.55 + 0.25 * half(sch) * half(st(0.05, 0.3, stich))
    hb = 0.20 + 0.14 * half(ket) * half(sch)
    h = hb + (hg - hb) * gold + 0.05 * fein
    c0 = lerp((0.022, 0.008, 0.010), (0.085, 0.020, 0.022), half(ket) * 0.5 + 0.4 * half(rng01(T2.fbm(6, 5, seed=11))))
    c1 = lerp(
        (0.155, 0.088, 0.030), (0.52, 0.335, 0.125), half(sch) * 0.6 + 0.4 * half(T2.fbm(30, 4, seed=12) * 0.5 + 0.5)
    )
    c = lerp(c0, c1, gold)
    c = lerp(c, (0.075, 0.050, 0.034), wear * 0.45)
    platt("h_borte", c, h, np.clip(0.88 - 0.36 * gold + 0.2 * wear, 0, 1), 0.55 * gold * (1 - wear * 0.7), 0.24, 0.0011)


def h_brokat():
    """Brokat für den Schurz: Wolkenrauten in stumpfem Ocker auf dunklem Rot, kachelt in beiden Richtungen"""
    n = 2048
    zug, fertig = muster(n, 1.0)
    for cx, cy in ((0.25, 0.25), (0.75, 0.75)):
        for sx in (-1, 1):
            for sy in (-1, 1):
                q = spirale((cx + sx * 0.085, cy + sy * 0.060), 0.058, 0.010, 0 if sx < 0 else 180, 1.35 * sx * sy, 20)
                zug(q[::-1], np.linspace(0.005, 0.0095, 20))
                zug(
                    [(cx + sx * 0.03, cy + sy * 0.06), (cx + sx * 0.015, cy + sy * 0.12), (cx, cy + sy * 0.175)],
                    [0.009, 0.008, 0.003],
                )
                zug(
                    [(cx + sx * 0.143, cy + sy * 0.05), (cx + sx * 0.185, cy + sy * 0.02), (cx + sx * 0.225, cy)],
                    [0.008, 0.007, 0.003],
                )
        for a in range(6):
            g = np.pi * a / 3
            zug(
                [(cx + np.cos(g) * 0.008, cy + np.sin(g) * 0.008), (cx + np.cos(g) * 0.024, cy + np.sin(g) * 0.024)],
                [0.005, 0.009],
            )
    for k in range(4):
        for s in (-1, 1):
            p = np.array([(0.0, 0.5 * (k % 2)), (0.25, 0.5 * (k % 2) + 0.25 * s), (0.5, 0.5 * (k % 2))]) + [
                0.5 * (k // 2),
                0,
            ]
            [zug(p + [0, o], 0.0032) for o in (-1, 0, 1)]
    D = fertig()
    T = Tile(n, 110)
    fa = 190
    sch = np.sin(T.v * fa * 2 * np.pi) * 0.5 + 0.5
    ket = np.sin(T.u * fa * 2 * np.pi) * 0.5 + 0.5
    stich = np.abs(((T.u * fa * 0.5 + np.floor(T.v * fa) * 0.37) % 1) - 0.5) * 2
    wear = st(0.02, 0.42, T.fbm(5, 7, 0.62, 6))
    gold = st(0.0020, -0.0008, D + 0.0015 * T.fbm(70, 3, 0.6, 3)) * (
        1 - 0.5 * wear * st(-0.1, 0.4, T.fbm(26, 5, 0.6, 8))
    )
    h = np.clip(
        0.22 + 0.13 * ket * sch + (0.30 + 0.22 * sch * st(0.05, 0.3, stich)) * gold + 0.05 * T.fbm(250, 2), 0, 1
    )
    c = lerp((0.038, 0.008, 0.008), (0.140, 0.026, 0.022), 0.5 * ket + 0.4 * rng01(T.fbm(5, 5, seed=11)))
    c = lerp(
        c,
        lerp((0.120, 0.070, 0.026), (0.40, 0.255, 0.100), 0.6 * sch + 0.4 * (T.fbm(30, 4, seed=12) * 0.5 + 0.5)),
        gold,
    )
    c = lerp(c, (0.070, 0.048, 0.034), wear * 0.42)
    platt(
        "h_brokat", c, h, np.clip(0.90 - 0.32 * gold + 0.2 * wear, 0, 1), 0.45 * gold * (1 - wear * 0.7), 0.16, 0.0021
    )
