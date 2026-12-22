"""Banner und Bannzettel mit erfundenen Schriftzeichen"""

import numpy as np

from held_form import spirale
from held_tex import muster, platt
from sdf import F
from textures import Tile, lerp, rng01, save, st


def _zeichen(zug, x, y, b, h, g, r):
    """Erfundenes Schriftzeichen in einen Kasten: Balken, Haken, Tropfen, Kringel"""
    art = g.randint(0, 5)
    X_ = lambda a: x + a * b / 2
    Y_ = lambda a: y + a * h / 2
    w = lambda *q: np.array(q) * r
    if art == 0:
        zug([(X_(-0.8), Y_(-0.65)), (X_(0.1), Y_(-0.72)), (X_(0.85), Y_(-0.55))], w(0.7, 1.0, 0.5))
        zug([(X_(0), Y_(-0.95)), (X_(-0.05), Y_(0)), (X_(0.02), Y_(0.9))], w(0.8, 1.0, 0.3))
        zug([(X_(-0.05), Y_(0.0)), (X_(-0.5), Y_(0.5)), (X_(-0.9), Y_(0.7))], w(0.7, 0.8, 0.2))
        zug([(X_(0.0), Y_(0.05)), (X_(0.5), Y_(0.45)), (X_(0.92), Y_(0.75))], w(0.7, 1.0, 0.5))
    elif art == 1:
        q = np.array(spirale((0, 0), 0.75, 0.12, g.uniform(0, 360), 1.5, 18))
        zug(np.c_[X_(q[:, 0]), Y_(q[:, 1] * 0.75 - 0.15)], np.linspace(1.0, 0.5, 18) * r)
        zug([(X_(-0.7), Y_(0.8)), (X_(0.0), Y_(0.7)), (X_(0.8), Y_(0.85))], w(0.5, 0.9, 0.4))
    elif art == 2:
        [
            zug(
                [
                    (X_(-0.75 + 0.1 * i), Y_(-0.7 + 0.5 * i)),
                    (X_(0.1), Y_(-0.78 + 0.5 * i)),
                    (X_(0.75 - 0.1 * i), Y_(-0.62 + 0.5 * i)),
                ],
                w(0.6, 0.9, 0.4),
            )
            for i in range(3)
        ]
        zug(
            [(X_(0.3), Y_(-0.9)), (X_(0.35), Y_(0.3)), (X_(0.0), Y_(0.9)), (X_(-0.4), Y_(0.75))], w(0.8, 0.9, 0.7, 0.15)
        )
    elif art == 3:
        zug([(X_(-0.7), Y_(-0.8)), (X_(-0.65), Y_(0.1)), (X_(-0.75), Y_(0.85))], w(0.7, 0.9, 0.4))
        zug(
            [(X_(-0.65), Y_(-0.75)), (X_(0.65), Y_(-0.8)), (X_(0.7), Y_(0.7)), (X_(0.4), Y_(0.85))],
            w(0.6, 0.8, 0.9, 0.2),
        )
        zug([(X_(-0.2), Y_(-0.2)), (X_(0.05), Y_(0.15))], w(0.9, 0.4))
        zug([(X_(-0.3), Y_(0.45)), (X_(0.3), Y_(0.4))], w(0.7, 0.5))
    else:
        zug([(X_(0.0), Y_(-0.9)), (X_(-0.7), Y_(0.0)), (X_(-0.2), Y_(0.35)), (X_(0.6), Y_(0.2))], w(0.6, 1.0, 0.8, 0.3))
        zug([(X_(0.45), Y_(-0.6)), (X_(0.5), Y_(-0.3))], w(1.0, 0.3))
        zug([(X_(-0.6), Y_(0.8)), (X_(0.1), Y_(0.65)), (X_(0.75), Y_(0.9))], w(0.4, 0.9, 0.6))
    if g.rand() < 0.5:
        p = (X_(g.uniform(-0.8, 0.8)), Y_(g.uniform(-0.9, 0.9)))
        zug([p, (p[0] + b * 0.05, p[1] + h * 0.06)], w(1.0, 0.4))


def o_banner():
    """Vier Bahnen nebeneinander, je ein Viertel breit, v = 0 oben: verblichenes Safran, Tusche, Zinnobersiegel,
    Wasserflecken"""
    n = 2048
    zug, fertig = muster(n, 1.0)
    g = np.random.RandomState(12)
    for k in range(4):
        x = (k + 0.5) / 4
        if k in (0, 2):
            y = 0.10
            while y < 0.90:
                s = g.uniform(0.052, 0.078)
                _zeichen(zug, x + g.normal(0, 0.003), y, 0.118, s, g, 0.0082)
                y += s * 1.28
        else:
            for j, y in enumerate((0.17, 0.50, 0.80)):
                [
                    zug(
                        np.c_[
                            x + np.cos(np.linspace(0, 6.2832, 24) + j) * r,
                            y + np.sin(np.linspace(0, 6.2832, 24) + j) * r,
                        ],
                        w,
                    )
                    for r, w in ((0.085, 0.0055), (0.064, 0.0030), (0.040, 0.0038), (0.018, 0.0070))
                ]
                [_zeichen(zug, x + o, y + 0.135, 0.042, 0.045, g, 0.0040) for o in (-0.05, 0, 0.05)]
    tusche = fertig()
    zug, fertig = muster(n, 1.0)
    for k in range(4):
        x0 = k / 4
        for s in (0.012, 0.238):
            zug([(x0 + s, 0.012), (x0 + s, 0.5), (x0 + s, 0.988)], 0.0022)
        for y in (0.012, 0.988):
            zug([(x0 + 0.012, y), (x0 + 0.238, y)], 0.0030)
        for y in (0.955, 0.045):
            q = np.linspace(0.02, 0.23, 60)
            zug(np.c_[x0 + q, y + 0.010 * np.sin(q * 170)], 0.0022)
    gold = fertig()
    T = Tile(n, 207)
    siegel = np.zeros((n, n), F)
    for k, y in ((0, 0.945), (2, 0.93), (1, 0.34), (3, 0.66)):
        x = (k + 0.72) / 4
        sx, sy = np.abs(T.u - x) / 0.019, np.abs(T.v - y) / 0.019
        siegel = np.maximum(
            siegel, (np.maximum(sx, sy) < 1) * (np.maximum(np.abs(sx - 0.45), np.abs(((sy * 3) % 1) - 0.5)) > 0.16)
        )
    fa = 400
    ket = np.sin(T.u * fa * 2 * np.pi) * 0.5 + 0.5
    sch = np.sin(T.v * fa * 1.3 * 2 * np.pi) * 0.5 + 0.5
    aus = st(0.0, 0.5, T.fbm(5, 7, 0.64, 6))
    troc = T.fbm((160, 30), 4, 0.6, 5)
    wr = T.fbm((4, 3), 7, 0.60, 8)
    rand_ = st(0.030, 0.0, np.abs(wr - 0.08)) + 0.6 * st(0.02, 0.0, np.abs(wr + 0.18))
    tief = st(-0.02, 0.30, wr + 0.15 * T.fbm(20, 5, seed=3))
    ti = st(0.0010, -0.0010, tusche + 0.0022 * T.fbm(60, 4, 0.6, 4)) * np.clip(
        0.92 - 0.75 * aus * st(-0.2, 0.3, troc) - 0.25 * st(0.0, 0.5, troc), 0, 1
    )
    go = st(0.0008, -0.0008, gold) * (1 - 0.6 * aus)
    si = siegel * np.clip(0.9 - 0.7 * st(-0.1, 0.3, troc + aus * 0.4), 0, 1)
    dreck = st(0.10, 0.5, T.fbm(7, 7, 0.66, 11))
    c = lerp(
        (0.155, 0.098, 0.036), (0.345, 0.238, 0.110), 0.30 * ket + 0.45 * rng01(wr) + 0.2 * rng01(T.fbm(40, 4, seed=9))
    )
    c = lerp(c, (0.33, 0.285, 0.195), aus * 0.40)
    c = lerp(c, (0.080, 0.058, 0.033), tief * 0.50 + rand_ * 0.35)
    c = lerp(c, (0.42, 0.265, 0.095), go * 0.65)
    c = lerp(c, (0.300, 0.036, 0.020), si * 0.85)
    c = lerp(c, (0.011, 0.011, 0.011), ti * 0.93)
    c = lerp(c, (0.055, 0.052, 0.034), dreck * 0.45)
    h = np.clip(0.30 + 0.12 * ket * sch + 0.14 * troc + 0.16 * go - 0.05 * ti, 0, 1)
    platt("o_banner", c, h, np.clip(0.78 - 0.15 * go + 0.10 * dreck - 0.12 * ti, 0, 1), 0.25 * go, 0.6, 0.0010, 0.5)


def o_papier():
    """Bannzettel, 4 × 2: gegilbtes Papier, Zinnoberzeichen, verlaufen und eingerissen"""
    n = 1024
    zug, fertig = muster(n, 1.0)
    g = np.random.RandomState(31)
    for k in range(8):
        x, y0 = ((k % 4) + 0.5) / 4, (k // 4) * 0.5
        zug([(x - 0.085, y0 + 0.035), (x + 0.085, y0 + 0.035)], 0.0045)
        y = y0 + 0.085
        for s in (0.075, 0.095, 0.06, 0.085):
            _zeichen(zug, x, y + s / 2, 0.145, s, g, 0.0085)
            y += s * 1.12
        zug([(x, y0 + 0.05), (x + g.uniform(-0.02, 0.02), y0 + 0.25), (x, y0 + 0.46)], 0.0022)
    D = fertig()
    T = Tile(n, 208)
    f = T.fbm(6, 7, 0.62, 1)
    faser = T.fbm((40, 60), 5, 0.62, 2)
    knick = st(0.70, 0.97, T.fbm(5, 5, 0.58, 3, "ridge"))
    wr = T.fbm(4, 6, 0.6, 4)
    r = st(0.03, 0.0, np.abs(wr - 0.08))
    ti = st(0.0025, -0.0012, D + 0.004 * T.fbm(40, 4, 0.6, 5)) * np.clip(
        0.9 - 0.55 * st(0.0, 0.5, T.fbm(14, 5, seed=6)), 0, 1
    )
    c = lerp((0.250, 0.185, 0.085), (0.500, 0.410, 0.245), rng01(f + 0.4 * faser))
    c = lerp(c, (0.145, 0.095, 0.045), r * 0.55 + knick * 0.45 + 0.4 * st(0.1, 0.4, wr))
    c = lerp(c, (0.330, 0.030, 0.016), ti * 0.9)
    save(
        "o_papier", T, c, np.clip(0.5 + 0.15 * faser - 0.3 * knick + 0.05 * f, 0, 1), 0.86, 0.0, size=0.2, depth=0.0010
    )
