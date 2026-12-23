"""Burg mit Mauerring, Türmen und Palas"""

import numpy as np
from dorf import X, ab, tl, varia
from sdf import F, V, box, noise, rot, st
from werkstoff import hsh, quader, schnee

from .rund import rundturm, spitzdach

# ---------------------------------------------------------------- Burg. Türme: x, z, Radius, Fuß, Kranz, Dachhöhe
BT = [
    (-17, 13, 3.6, -9, 15, 8.5),
    (17, 12, 3.9, -9, 13, 8.0),
    (-16, -14, 3.4, -8, 18, 9),
    (16, -14, 4.2, -8, 22, 11),
    (-4.6, 17.5, 2.6, -8, 11.5, 6),
    (4.6, 17.5, 2.6, -8, 11.5, 6),
    (-6, -7, 4.6, -4, 33, 14),
    (14, -4, 2.4, -4, 25, 9),
]
MA = [
    ((-17, 13), (-4.6, 17.5)),
    ((17, 12), (4.6, 17.5)),
    ((-17, 13), (-16, -14)),
    ((17, 12), (16, -14)),
    ((-16, -14), (16, -14)),
]


def ziegel(p):
    """Schieferreihen, um jeden Turm und auf dem Palas"""
    x, y, z = X(p)
    i = np.argmin(np.stack([np.hypot(x - c[0], z - c[1]) - c[2] for c in BT]), 0)
    cx, cz = np.array([c[0] for c in BT])[i], np.array([c[1] for c in BT])[i]
    r = np.maximum(np.hypot(x - cx, z - cz), 0.3)
    j = np.floor(-y / 0.55)
    f = -y / 0.55 - j
    pal = (ab(x - 5) < 8.2) & (ab(z + 4) < 5.4) & (r > 4.75)
    n = np.maximum(6, np.round(r * 2 * np.pi / 0.62))
    u = np.where(pal, x / 0.6, np.arctan2(z - cz, x - cx) / (2 * np.pi) * n) + 0.5 * (j % 2)
    k = np.floor(u)
    g = np.minimum(u - k, 1 - u + k) * 0.6
    return 0.075 * f + 0.05 * (hsh(k, j) - 0.5) - 0.05 * np.exp(-((g / 0.05) ** 2))


def burg():
    def f(p):
        x, y, z = X(p)
        d = np.minimum.reduce(
            [rundturm(p, (cx, cz), R, a, b, i + 3, 1.1, 0.62) for i, (cx, cz, R, a, b, _) in enumerate(BT)]
        )
        for i, (a, b) in enumerate(MA):
            a, b = np.array(a, F), np.array(b, F)
            l = np.linalg.norm(b - a)
            t = (b - a) / l
            u = (x - a[0]) * t[0] + (z - a[1]) * t[1]
            v = (z - a[1]) * t[0] - (x - a[0]) * t[1]
            ul = ab(u - l / 2) - l / 2
            m = np.maximum(np.maximum(ul, ab(v) - 1.1 - 0.05 * np.maximum(3 - y, 0)), np.maximum(-9 - y, y - 8.2))
            m, _ = quader(m, u, y, 20 + i, 1.2, 0.62, 0.045)
            br = np.maximum(np.maximum(ul, ab(ab(v) - 1.0) - 0.28), np.maximum(8 - y, y - 9.6))
            br = np.maximum(br, -np.maximum(ab(np.mod(u, 2.4) - 1.2) - 0.42, 8.95 - y))
            m = np.minimum(m, br)
            m = np.maximum(
                m, -np.maximum(np.maximum(ab(np.mod(u, 7.0) - 3.5) - 0.16, ab(y - 4.6) - 0.75), ab(ab(v) - 1.2) - 0.6)
            )
            d = np.minimum(d, m)
        t = np.maximum(np.maximum(ab(x) - 3.2, ab(z - 17.5) - 2.0), np.maximum(-9 - y, y - 10.4))
        t, _ = quader(t, np.where(ab(z - 17.5) > 1.9, x, z), y, 40, 1.1, 0.62, 0.045)
        t = np.maximum(
            t, -np.maximum(np.maximum(np.hypot(ab(x) + 1.2, np.maximum(y - 2.6, 0)) - 2.9, 15.9 - z), -0.4 - y)
        )
        zi = np.maximum(ab(x) - 3.4, ab(z - 17.5) - 2.2)
        zi = np.maximum(np.maximum(zi, -0.45 - zi), np.maximum(10.3 - y, y - 11.7))
        zi = np.maximum(zi, -np.maximum(ab(np.mod(np.where(ab(z - 17.5) > 1.75, x, z), 1.7) - 0.85) - 0.38, 11.0 - y))
        d = np.minimum(d, np.minimum(t, zi))
        q = np.maximum(np.maximum(ab(x - 5) - 8.0, ab(z + 4) - 4.6), np.maximum(-3 - y, y - 14.5))
        q, _ = quader(q, np.where(ab(z + 4) > 4.5, x, z), y, 60, 1.1, 0.62, 0.045)
        q = np.maximum(
            q,
            -np.maximum(
                np.maximum(ab(np.mod(x - 5, 2.6) - 1.3) - 0.48, ab(y - 10.2) - 1.35), ab(ab(z + 4) - 4.6) - 0.35
            ),
        )  # Palas
        gi = np.maximum(np.maximum(ab(ab(x - 5) - 7.6) - 0.45, (y - 14.5) + ab(z + 4) * 1.45 - 6.9), 14 - y) * 0.6
        d = np.minimum(d, np.minimum(q, gi))
        d = np.minimum(d, np.maximum(np.maximum(ab(x) - 15, ab(z) - 12), ab(y + 4.5) - 4.0))
        return d + 0.05 * noise(p, 0.9, 3, seed=2) + 0.02 * noise(p, 4, 3, seed=3)

    def dach(p):
        x, y, z = X(p)
        s = np.maximum(np.maximum(ab(x - 5) - 7.9, ((y - 14.4) + ab(z + 4) * 1.45 - 7.3) * 0.57), 14.3 - y)
        return np.minimum.reduce(
            [spitzdach(p, (cx, cz), R + 0.05, b + 0.4, h) for cx, cz, R, _, b, h in BT] + [s]
        ) * 0.95 - ziegel(p)

    def sn(p):
        d = dach(p)
        return np.maximum(
            d - 0.20 - 0.22 * noise(p, 0.35, 4, seed=5) + 0.55 * st(0.25, 0.55, noise(p, 0.22, 3, seed=8)), 0.05 - d
        )

    r = np.random.RandomState(8)
    FE = [
        (cx, cz, R, rot("y", r.uniform(-75, 75)), r.uniform(max(a, 0) + 4, b - 2))
        for cx, cz, R, a, b, _ in BT
        for k in range(9 if R > 4 else 5)
    ]

    def fe(p):
        x, y, z = X(p)
        d = np.maximum(
            np.maximum(ab(np.mod(x - 5, 2.6) - 1.3) - 0.40, ab(y - 10.2) - 1.25),
            np.maximum(ab(ab(z + 4) - 4.42) - 0.06, ab(x - 5) - 7.5),
        )
        for cx, cz, R, M, yy in FE:
            d = np.minimum(d, box((p - V(cx, yy, cz)) @ M, (0, 0, R + 0.02), (0.24, 0.62, 0.09)))
        return d

    def g(P, N, C):
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = np.clip(0.6 + 0.6 * noise(P, 0.4, 2, seed=2), 0.15, 1)

    return [
        tl(f, (-23, -9, -20), (23, 36, 22), 0.0700, "burgstein", schnee(0.5, 0.9, 1.0)),
        tl(dach, (-22, 11, -19), (22, 48, 21), 0.0480, "burgdach", varia(0.5, 0.5, 0.8)),
        tl(sn, (-23, 11, -20), (23, 49, 22), 0.0900, "schneedecke"),
        tl(fe, (-23, 3, -20), (23, 34, 22), 0.0600, "fenster", g),
    ]
