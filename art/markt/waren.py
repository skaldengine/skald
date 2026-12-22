"""Einzelne Waren: Obst, Brot, Käse, Krüge, Körbe, Kohl, Würste, Stoffballen, Eisen"""

import numpy as np

from dorf import X, ab
from sdf import F, ell, ln, noise, poly, rot, seg, smax, smin, st
from .werkzeug import viele


def apfel(r):
    return lambda q: np.maximum(
        ell(q, (0, 0, 0), (r, r * 0.90, r))
        + 0.30 * r * np.exp(-((np.hypot(q[:, 0], q[:, 2]) / (0.30 * r)) ** 2)) * (q[:, 1] > 0)
        + 0.018 * r * np.sin(5 * np.arctan2(q[:, 2], q[:, 0])),
        -9,
    )


def brot(L, a, s):
    M = rot("y", a)

    def f(q):
        q = q @ M
        x, y, z = X(q)
        d = ell(q, (0, 0, 0), (L, L * 0.38, L * 0.46)) + 0.004 * noise(q, 22, 3, seed=s)
        u = x + 0.45 * z
        k = np.mod(u, L * 0.42) - L * 0.21
        return np.maximum(d + 0.020 * np.exp(-((k / 0.011) ** 2)) * (y > 0.01), -y - L * 0.24)

    return f


def kaese(r, h, a):
    def f(q):
        x, y, z = X(q)
        d = smax(np.hypot(x, z) - r, ab(y) - h, 0.02)
        w = np.angle(np.exp(1j * (np.arctan2(z, x) - a)))
        return np.maximum(d, -np.maximum(ab(w) * np.hypot(x, z) - 0.42 * np.hypot(x, z), -1) * 0.8)

    return f


def krug(h, s):
    def f(q):
        x, y, z = X(q)
        t = np.clip(y / h, 0, 1)
        R = h * np.interp(t, [0, 0.1, 0.4, 0.72, 0.84, 0.93, 1], [0.24, 0.30, 0.39, 0.27, 0.17, 0.17, 0.21]).astype(F)
        r = np.hypot(x, z)
        d = np.maximum(ab(r - R + 0.012) - 0.012, np.maximum(-y, y - h)) * 0.8
        d = np.minimum(d, np.maximum(r - R, ab(y - 0.01) - 0.012))
        w = np.arctan2(z, x)
        d = d - 0.0025 * np.sin(y * 150) * 0.5
        e = (
            np.sqrt(
                (np.sqrt((np.hypot((x * np.cos(s) + z * np.sin(s)) - h * 0.30, y - h * 0.70)) ** 2 + 1e-6) - h * 0.15)
                ** 2
                + (-x * np.sin(s) + z * np.cos(s)) ** 2
            )
            - h * 0.028
        )
        return np.minimum(d, np.maximum(e, R - 0.004 - r))

    return f


def korb(r, h):
    """Geflochtener Korb"""

    def f(q):
        x, y, z = X(q)
        w = np.arctan2(z, x)
        R = r * (0.80 + 0.20 * np.clip(y / h, 0, 1))
        j = y / 0.021
        k = np.floor(j)
        fl = np.sin(w * 13 + np.pi * (k % 2))
        d = np.sqrt((np.hypot(x, z) - R - 0.0085 * fl) ** 2 + ((j - k - 0.5) * 0.021) ** 2) - 0.0112
        d = np.maximum(d, np.maximum(-y, y - h))
        d = np.minimum(d, np.sqrt((np.hypot(x, z) - R) ** 2 + (y - h) ** 2) - 0.0150 - 0.003 * np.sin(w * 42 + y * 90))
        return np.minimum(d, np.maximum(np.hypot(x, z) - R, ab(y - 0.012) - 0.01))

    return f


def kohl(r, s):
    def f(q):
        w = np.arctan2(q[:, 2], q[:, 0])
        d = ln(q) - r
        k = 0

    def g(q):
        w = np.arctan2(q[:, 2], q[:, 0])
        e = np.arcsin(np.clip(q[:, 1] / np.maximum(ln(q), 1e-4), -1, 1))
        d = ln(q) - r * (0.93 + 0.07 * np.sin(w * 2.5 + s + e * 3) + 0.10 * ab(np.sin(w * 1.5 + s)) * st(0.9, -0.3, e))
        return (
            d
            + 0.010 * np.exp(-((np.sin(w * 5 + s + 2 * e) / 0.10) ** 2))
            - 0.006 * ab(np.sin(w * 31 + 5 * np.sin(e * 4))) * st(1.1, 0.2, e)
        )

    return g


TISCH = 0.906  # Höhe der Auslage


def wurst(p):
    """Neun Würste und drei Zöpfe an der Querstange"""
    return viele(
        p,
        [
            (
                (-1.2 + 0.115 * i, 2.14, 0.92),
                0.5,
                lambda q, i=i: (
                    smin(
                        poly(q, [(0, 0, 0), (0.012 * np.sin(i), -0.10, 0.01)], 0.0065),
                        poly(
                            q,
                            [
                                (0.012, -0.10, 0.01),
                                (0.03 * np.sin(i * 2), -0.24, 0.02),
                                (0.0, -0.36 - 0.05 * np.sin(i * 3), 0.0),
                            ],
                            [0.017, 0.021, 0.015],
                        ),
                        0.01,
                    )
                    + 0.0012 * np.sin(q[:, 1] * 190)
                ),
            )
            for i in range(11)
            if i not in (3, 8)
        ]
        + [
            (
                (0.35 + 0.10 * i, 2.16, 0.93),
                0.4,
                lambda q, i=i: np.minimum(
                    seg(q, (0, 0.05, 0), (0, -0.30, 0))[0] - 0.007,
                    np.minimum.reduce(
                        [
                            ell(
                                q,
                                (0.024 * np.cos(j * 2.2), -0.06 - 0.036 * j, 0.024 * np.sin(j * 2.2)),
                                (0.021, 0.023, 0.021),
                            )
                            for j in range(7)
                        ]
                    ),
                ),
            )
            for i in range(3)
        ],
        0.1,
    )


def ballen(p):
    """Sechs gerollte Stoffballen"""
    L = [
        (
            (0.35 + 0.30 * (i % 3), TISCH + 0.060 + 0.115 * (i // 3), 0.36 + 0.03 * (i // 3)),
            0.32,
            lambda q, i=i: (
                lambda y, z, x: (
                    np.maximum(
                        np.hypot(y, z)
                        - 0.058
                        + 0.0045
                        * np.sin(np.hypot(y, z) * 0 + np.arctan2(y, z) + np.hypot(y, z) * 420)
                        * (ab(x) > 0.285),
                        ab(x) - 0.29 - 0.006 * np.sin(np.arctan2(y, z) * 3 + i),
                    )
                    * 0.9
                )
            )(q[:, 1], q[:, 0], q[:, 2]),
        )
        for i in range(6)
    ]
    return viele(p, L, 0.15)


def eisen(p):
    """Vier Eisen an Haken"""
    return viele(
        p,
        [
            (
                (-1.1 + 0.42 * i, 2.12, 0.93),
                0.5,
                lambda q, i=i: np.minimum(
                    seg(q, (0, 0.09, 0), (0, -0.20, 0))[0] - 0.011,
                    np.maximum(
                        ab(np.sqrt(q[:, 0] ** 2 + (q[:, 1] + 0.32) ** 2 + (q[:, 2] * 2.4) ** 2) - 0.125) - 0.011,
                        -q[:, 2] - 0.004,
                    ),
                ),
            )
            for i in range(4)
        ],
        0.1,
    )
