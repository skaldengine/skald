"""Wachturm auf dem Hügel"""

import numpy as np
from dorf import X, fuge, maser, tl, varia
from sdf import box, noise, rot, smax, st
from werkstoff import hsh, rau, schnee

from .rund import rundturm


def turm():
    f = lambda p: rau(
        np.maximum(rundturm(p, (0, 0), 3.0, -3, 11.2, 3), -box(p, (0, 1.1, 3.0), (0.55, 1.25, 0.9))), p, 5, 0.02
    )

    def h(p):
        t = box(p, (0, 1.05, 2.75), (0.52, 1.22, 0.06), 0.01) + 0.015 * fuge(p[:, 0], 0.21, 0.006)
        return np.minimum.reduce(
            [box(p, (a * 2.0, 13.0, b * 2.0), (0.13, 1.9, 0.13), 0.02) for a in (-1, 1) for b in (-1, 1)] + [t]
        ) + maser(p, 1, 3, 0.005)

    def dach(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        v = y - 14.7
        k = np.clip(1 - v / 3.6, 0, 1)
        t = v / 0.30
        j = np.floor(t)
        i = np.floor(np.arctan2(z, x) * 24 / np.pi + 0.5 * (j % 2))
        return np.maximum((r - 3.6 * k**0.94) * 0.72 - 0.030 * (1 - t + j) - 0.02 * (hsh(i, j) - 0.5), -v)

    def s(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        k = np.clip(1 - (y - 14.7) / 3.6, 0, 1)
        a = (r - 3.6 * k**0.94) * 0.72
        return np.maximum(
            smax(
                a - 0.19 - 0.12 * noise(p, 0.5, 4, seed=6) + 0.35 * st(0.35, 0.6, noise(p, 0.45, 3, seed=12)),
                14.70 - y,
                0.1,
            ),
            0.03 - a,
        )

    def g(P, N, C):
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = 0.8

    fe = lambda p: np.minimum.reduce(
        [
            box(p @ rot("y", w), (0, yy, 2.99), (0.20, 0.45, 0.06))
            for w, yy in ((40, 5), (-60, 7.5), (170, 6.2), (110, 9))
        ]
    )
    return [
        tl(f, (-3.9, -3, -3.9), (3.9, 12.9, 3.9), 0.0210, "ruin", schnee()),
        tl(h, (-2.4, -0.3, -2.4), (2.4, 15, 3.0), 0.0130, "balken", varia()),
        tl(dach, (-3.8, 14.5, -3.8), (3.8, 18.5, 3.8), 0.0190, "schindel", varia()),
        tl(s, (-4.1, 14.5, -4.1), (4.1, 19, 4.1), 0.0360, "schneedecke"),
        tl(fe, (-3.4, 4, -3.4), (3.4, 10, 3.4), 0.03, "fenster", g),
    ]
