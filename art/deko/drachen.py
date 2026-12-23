"""Geschnitzter Drachenkopf, dazu Mast und Dorftor, die ihn tragen"""

import numpy as np
import skraw
from dorf import N9, X, ab, fuge, glaslaterne, maser, tl, varia
from figure import cloth
from sdf import V, cone, ell, noise, poly, rot, seg, smax, smin, st
from werkstoff import hsh


def drachenkopf(p, s=1.0):
    """Blick nach +z, Halsansatz bei (0,0,0), rund 0.7 m hoch"""
    p = p / s
    q = np.stack([ab(p[:, 0]), p[:, 1], p[:, 2]], 1)
    x, y, z = X(q)
    d = poly(q, [(0, -0.1, 0), (0, 0.18, -0.03), (0, 0.36, 0.03), (0, 0.47, 0.15)], [0.15, 0.135, 0.12, 0.12])
    d = d + 0.012 * ab(np.sin((y + 0.4 * z) * 30)) * st(0.45, 0.1, z + 0.3 * y - 0.05)
    k = smin(ell(q, (0, 0.50, 0.20), (0.115, 0.10, 0.16)), ell(q, (0, 0.485, 0.42), (0.080, 0.062, 0.17)), 0.06)
    k = smin(k, ell(q, (0.045, 0.53, 0.555), (0.040, 0.038, 0.045)), 0.03)
    u = ell(q, (0, 0.375, 0.36), (0.066, 0.032, 0.19), rot("x", 14))
    d = smin(d, k, 0.06)
    d = smin(d, u, 0.035)
    d = np.minimum(d, ell(q, (0.080, 0.555, 0.27), (0.028, 0.030, 0.034)))
    d = smin(d, cone(q, (0.05, 0.60, 0.30), (0.12, 0.62, 0.17), 0.026, 0.020), 0.02)
    d = np.maximum(d, -ell(q, (0.045, 0.545, 0.60), (0.013, 0.011, 0.02)))
    for i in range(6):
        d = np.minimum(
            d,
            cone(
                q,
                (0.058 - 0.004 * i, 0.448, 0.56 - 0.055 * i),
                (0.058 - 0.004 * i, 0.405 - 0.02 * (i == 0), 0.555 - 0.055 * i),
                0.012,
                0.002,
            ),
        )
    for i in range(4):
        d = np.minimum(d, cone(q, (0.045, 0.40, 0.50 - 0.06 * i), (0.045, 0.44, 0.50 - 0.06 * i), 0.010, 0.002))
    d = smin(
        d,
        poly(
            q,
            [(0.07, 0.58, 0.12), (0.12, 0.72, -0.02), (0.11, 0.84, -0.20), (0.15, 0.93, -0.30)],
            [0.034, 0.028, 0.018, 0.005],
        ),
        0.02,
    )
    d = smin(d, cone(q, (0.115, 0.80, -0.12), (0.19, 0.87, -0.10), 0.016, 0.004), 0.01)
    for i in range(6):
        a = i / 5
        d = np.minimum(
            d,
            cone(q, (0, 0.56 - 0.55 * a, 0.02 - 0.10 * a + 0.03), (0, 0.66 - 0.55 * a, -0.16 - 0.10 * a), 0.040, 0.004),
        )
    for i in range(5):
        d = smin(
            d,
            cone(q, (0.10, 0.47 - 0.05 * i, 0.08 - 0.02 * i), (0.21, 0.50 - 0.07 * i, -0.10 - 0.02 * i), 0.030, 0.003),
            0.02,
        )
    return (d + 0.0025 * noise(p, 45, 2)) * s


def mast():
    """Hoher Mast mit Drachenkopf und langem Wimpel"""
    H = 6.2

    def f(p):
        x, y, z = X(p)
        a = np.arctan2(z, x)
        d = np.maximum(
            np.hypot(x, z) - 0.13 + 0.008 * y + 0.012 * ab(np.sin(a * 4 + y * 5)) * st(1.2, 1.4, y) * st(3.4, 3.2, y),
            np.maximum(-0.6 - y, y - H),
        )
        d = np.minimum(d, np.maximum(ab(np.hypot(x, z) - 0.13) - 0.035, ab(np.mod(y - 1.1, 2.4) - 0.1) - 0.05))
        d = np.minimum(d, seg(p, (0, H - 1.0, 0), (1.5, H - 0.55, 0))[0] - 0.04)
        return np.minimum(d + maser(p, 1, 3, 0.005), drachenkopf(p - V(0, H - 0.02, 0), 1.25))

    gold = lambda p: np.maximum(np.hypot(p[:, 0], p[:, 2]) - 0.165, ab(np.mod(p[:, 1] - 1.1, 2.4) - 0.1) - 0.028)
    a = 2.1

    def pos(u, v):
        return np.stack(
            [
                0.12 + 1.3 * u,
                H - 0.98 + 0.44 * u - 2.9 * v,
                0.05 + 0.10 * np.sin(u * 8 + v * 5 + a) * (0.3 + v) + 0.25 * v * v * np.sin(u * 3 + 1),
            ],
            1,
        )

    P, N, T, uv, u, v = cloth(
        pos, 260, 520, 0.005, (1.3, 2.9), 3, lambda u: 0.80 + 0.18 * ab(u - 0.5) * 2 + 0.02 * np.sin(u * 60)
    )
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    C[:, 3] = 0.30 * v * v
    C[:, 1] = 0.35 * st(0.3, 0.8, noise(P, 3, 4) + 0.3 * (1 - v))
    return [
        tl(f, (-0.7, -0.6, -0.7), (1.7, H + 1.3, 1.1), 0.0085, "schnitzholz", varia()),
        tl(gold, (-0.2, 1.0, -0.2), (0.2, 6.1, 0.2), 0.009, "gold"),
        skraw.Part("fahne", P, N, T, uv, C),
    ]


def tor():
    """Dorftor über der Straße, Durchfahrt 5 m, entlang x"""

    def f(p):
        x, y, z = X(p)
        q = ab(x)
        d = N9(p)
        for zz in (-0.75, 0.75):
            d = np.minimum(
                d,
                np.maximum(
                    np.hypot(q - 2.95 + 0.03 * np.sin(y * 1.3), z - zz) - 0.20 + 0.006 * y,
                    np.maximum(-0.8 - y, y - 4.9),
                ),
            )
        for yy, h in ((4.35, 0.17), (3.55, 0.11)):
            d = np.minimum(
                d, np.maximum(np.maximum(ab(y - yy - 0.05 * np.cos(x * 0.6)) - h, ab(ab(z) - 0.75) - 0.12), q - 3.9)
            )
        d = np.minimum(d, seg(np.stack([q, y, ab(z)], 1), (2.9, 2.4, 0.75), (1.3, 3.5, 0.75))[0] - 0.085)
        d = np.minimum(
            d, np.maximum(np.maximum(ab(np.mod(x + 0.6, 1.2) - 0.6) - 0.075, ab(z) - 1.15), ab(y - 4.60) - 0.08)
        )
        d = np.minimum(d, np.maximum(np.maximum(q - 2.95, ab(z) - 0.05), ab(y - 3.95) - 0.22) + 0.02 * fuge(x, 0.24))
        for sx in (-1, 1):
            d = np.minimum(d, drachenkopf((p - V(sx * 3.85, 4.2, 0.75)) @ rot("y", sx * 62), 1.15))
        return d + maser(p, 0, 3, 0.006)

    n = lambda p: (ab(p[:, 2]) * 0.62 + (p[:, 1] - 5.95) * 0.785, ab(p[:, 2]) * 0.785 - (p[:, 1] - 5.95) * 0.62)

    def dach(p):
        x = p[:, 0]
        a, t = n(p)
        j = np.floor(t / 0.22)
        u = x / 0.16 + 0.5 * (j % 2)
        i = np.floor(u)
        return np.maximum(
            np.maximum(
                a
                - 0.03
                - 0.028 * (t / 0.22 - j)
                - 0.012 * hsh(i, j)
                + 0.02 * np.exp(-((np.minimum(u - i, 1 - u + i) * 0.16 / 0.006) ** 2)),
                -a - 0.05,
            )
            * 0.8,
            np.maximum(ab(x) - 4.15, t - 2.05),
        )

    schn = lambda p: (
        np.maximum(
            smax(
                n(p)[0] - 0.26 - 0.10 * noise(p, 0.9, 4, seed=5), smax(ab(p[:, 0]) - 4.25, n(p)[1] - 2.12, 0.18), 0.18
            ),
            0.04 - n(p)[0],
        )
        * 0.8
    )
    return (
        [
            tl(f, (-4.9, -0.8, -1.4), (4.9, 5.5, 1.9), 0.015, "schnitzholz", varia()),
            tl(dach, (-4.3, 4.4, -1.8), (4.3, 6.2, 1.8), 0.015, "schindel", varia()),
            tl(schn, (-4.5, 4.4, -2.0), (4.5, 6.6, 2.0), 0.030, "schneedecke"),
        ]
        + glaslaterne((-1.5, 2.95, 0), 1.35)
        + glaslaterne((1.5, 2.95, 0), 1.35)
    )
