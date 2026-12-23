"""Felswand und gefrorener Wasserfall"""

import numpy as np
from dorf import N9, X, ab, tl
from figure import ganz
from sdf import V, ell, noise, smax, smin, st
from werkstoff import hsh


def klippe(s, L, H, T_):
    """Felswand mit Schichten, Klüften und Absätzen. Steht auf y = 0, Vorderseite +z"""
    r = np.random.RandomState(s)
    E = []
    for _ in range(26):
        a = r.uniform(-1.25, 1.25)
        n = V(np.sin(a), r.uniform(-0.30, 0.42), np.cos(a))
        E.append((n / np.linalg.norm(n), r.uniform(0.60, 1.05)))
    kl = [(r.uniform(-0.8, 0.8) * L, r.uniform(-0.35, 0.35), r.uniform(0.05, 0.16)) for _ in range(9)]

    def grob(p):
        q = (
            p
            + np.stack(
                [noise(p, 0.33, 3, seed=s), 0.4 * noise(p, 0.4, 2, seed=s + 1), noise(p, 0.33, 3, seed=s + 2)], 1
            )
            * 0.75
        )
        x, y, z = X(q)
        d = np.sqrt((x / L) ** 2 + (z / T_) ** 2 + (np.maximum(y, 0) / H) ** 2 + 1e-6) - 1
        d = d * min(T_, H) * 0.85
        c = (q - V(0, H * 0.35, 0)) / V(L, H * 0.72, T_)
        for n, o in E:
            d = smax(d, ((c @ n) - o) * min(L, T_) * 0.9, 0.10)
        return d, q

    def f(p):
        d, q = grob(p)
        x, y, z = X(q)
        t = y / 0.95 + 0.30 * np.sin(y * 0.9 + s) + 0.45 * noise(p, 0.4, 3, seed=s + 4) + 0.16 * x
        j = np.floor(t)
        u = t - j
        k = hsh(j, s)
        d = (
            d
            - 0.17 * (k - 0.5)
            - 0.06 * st(0, 0.30, u) * st(1.0, 0.86, u)
            + 0.055 * np.exp(-((np.minimum(u, 1 - u) / 0.03) ** 2))
        )  # Schichten, dazwischen ausgewittert
        b = x / (0.9 + 0.7 * k) + k * 7 + 0.35 * noise(p, 0.9, 2, seed=s + 6)
        i = np.floor(b)
        v = b - i
        d = d - 0.20 * (hsh(i, j, s) - 0.5) + 0.07 * np.exp(-((np.minimum(v, 1 - v) / 0.05) ** 2))  # Blöcke
        for c, sl, w in kl:
            d = d + 0.55 * np.exp(-(((x - c - sl * y + 0.25 * noise(p, 0.8, 3, seed=s + 7)) / w) ** 2))
        return (
            np.maximum(
                d
                + 0.13 * noise(p, 1.5, 4, 0.55, seed=s + 8)
                + 0.05 * ab(noise(p, 4.3, 3, 0.6, seed=s + 9))
                + 0.014 * noise(p, 15, 3, seed=s + 3),
                -0.8 - y,
            )
            * 0.72
        )

    def col(P, N, C):
        C[:, 1] = 0.97 * st(0.50, 0.80, N[:, 1] + 0.22 * noise(P, 1.3, 3, seed=s))
        C[:, 2] = 0.5 + 0.5 * noise(P, 0.7, 4, seed=s + 5)

    return [ganz(tl(f, (-L - 1.2, -0.8, -T_ - 1.2), (L + 1.2, H + 1.2, T_ + 1.2), 0.042, "klippe", col))]


def eisfall():
    """Gefrorener Wasserfall, 9 m hoch, lehnt an der Wand (Rückseite −z)"""
    r = np.random.RandomState(5)
    K = []
    for i in range(46):
        x = r.normal() * 1.35
        o = 8.6 + r.uniform(-0.5, 0.5)
        l = r.uniform(2.2, 9.4) if i > 14 else 9.4
        K.append((x, r.uniform(-0.25, 0.45) + 0.25 * np.exp(-x * x), o, l, r.uniform(0.10, 0.30)))

    def f(p):
        x, y, z = X(p)
        d = N9(p)
        vor = 0.9 * st(8.8, 5.5, y) + 0.9 * st(4.4, 1.2, y)
        for a, b, o, l, q in K:
            h = np.clip((o - y) / l, 0, 1)
            w = q * (1.1 - 0.85 * h**1.6) + 0.02
            d = smin(
                d,
                np.maximum(
                    np.hypot(x - a - 0.10 * np.sin(y * 0.9 + a * 4), z - b - vor) - w,
                    np.maximum(y - o - 0.1, o - l - y) * 0.7,
                ),
                0.16,
            )
        for yy, zz, w in ((0.05, 2.3, 2.2), (4.25, 1.15, 1.6)):
            d = smin(d, ell(p, (0, yy, zz), (w, 0.45, 0.9)), 0.5)
        a = np.arctan2(z - vor, x)
        return (
            d
            + 0.035 * np.sin(y * 9 + 3 * noise(p, 1.4, 3)) * 0.8
            + 0.05 * noise(p, 2.4, 3, seed=3)
            + 0.008 * noise(p, 16, 2)
            + 0.02 * np.sin(x * 16 + 2 * noise(p, 1, 2))
        ) * 0.8

    return [
        tl(
            f,
            (-4, -0.4, -0.8),
            (4, 9.4, 3.6),
            0.036,
            "eisfall",
            lambda P, N, C: C.__setitem__((slice(None), 1), 0.9 * st(0.55, 0.85, N[:, 1])),
        )
    ]
