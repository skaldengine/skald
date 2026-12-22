"""Krone aus Orgelpfeifen"""

import numpy as np

from held_form import Form, nz
from sdf import st
from ..form import MS, Satz, pfeifen
from .umbau import Umbau


def krone(zorn=False):
    """Orgelpfeifen: links Bronze mit Jadekuppen, nach rechts hin versteinert. Marken: 2 Bronze, 5 Jade,
    3 Sinter, 1 Gold"""
    S = Form(False)
    H = Satz(S, MS)
    g = np.random.RandomState(9)
    for i, (a, b, r, v) in enumerate(pfeifen()):
        a, b = np.array(a), np.array(b)
        d = b - a
        L = np.linalg.norm(d)
        d = d / L
        k = g.uniform(0.93, 1.04)
        if v < 0.5:
            if zorn and g.rand() < 0.3:
                k *= g.uniform(0.35, 0.7)
            e = a + d * L * k
            H.K([a, e - d * 1.4], [r, r * 0.90], 0, tag=2, glatt=False)
            H.K([e - d * 2.4, e - d * 1.7, e + d * 0.3, e + d * 1.5], [r * 0.70, r * 0.80, r * 0.62, 0.12], 0.1, tag=5)
            for q in (0.18, 0.52, 0.80):
                c_ = a + d * L * k * q
                S.zyl(H.P(c_), (d[0], d[1], -d[2]), (r + 0.20) / 100, 0.0042, 0.0015, 0.0006, tag=1 if q == 0.80 else 2)
            S.zyl(H.P(e - d * 1.5), (d[0], d[1], -d[2]), (r + 0.26) / 100, 0.0034, 0.0012, 0.0003, tag=1)
            out = np.array([a[0], 0, a[2] + 2.2])
            out /= np.linalg.norm(out)
            c_ = a + d * L * k * 0.35 + out * r
            H.E(*c_, 0.52, 1.1, 0.52, 0.2, mode=1, tag=4)
        else:
            n = 9
            t = np.linspace(0, 1, n)
            L *= k * g.uniform(0.75, 1.05)
            q = a + d * (t[:, None] * L) + np.c_[g.normal(0, 0.16, n), 0 * t, g.normal(0, 0.16, n)]
            H.K(
                q,
                r * (1.45 - 0.95 * t**0.8) * (1 + 0.16 * np.sin(t * 17 + i)) * np.r_[np.ones(n - 1), 0.35],
                1.2,
                tag=3,
            )
    # Reifen und Stirnkranz
    for y, rr, h in ((2.0, 8.9, 1.05), (4.6, 8.4, 0.5)):
        t = np.radians(np.linspace(-112, 58, 40))
        H.K(
            np.c_[np.sin(t) * rr * 1.05, y + 1.2 * np.cos(t), -2.2 - np.cos(t) * rr * 1.02],
            [h] * 40,
            0.1,
            form=4.0,
            flach=0.42,
            tag=2,
            up=None,
            n=90,
        )
    for a in np.linspace(-104, 44, 13):
        w = np.radians(a)
        H.E(
            np.sin(w) * 9.25 * 1.05,
            2.0 + 1.2 * np.cos(w),
            -2.2 - np.cos(w) * 9.25 * 1.02,
            0.55,
            0.75,
            0.55,
            0.08,
            tag=5,
        )
    for i in range(46):  # Sinterknollen rechts
        a = np.radians(g.uniform(35, 125))
        r = g.uniform(0.5, 1.7)
        y = g.uniform(-1.5, 9) * g.rand()
        H.E(
            np.sin(a) * (7.7 + g.normal(0, 0.8)),
            y + 0.6,
            -2.2 - np.cos(a) * 7.6 + g.normal(0, 0.8),
            r,
            r * g.uniform(0.5, 1.0),
            r,
            0.9,
            tag=3,
        )
    for i in range(12):
        a = np.radians(g.uniform(50, 130))
        x, f = np.sin(a) * 8.8, -2.2 - np.cos(a) * 8.6
        L = g.uniform(1.5, 4.5)
        H.K([(x, 1.5, f), (x * 1.02, -0.5, f), (x * 1.02, -0.5 - L, f)], [0.75, 0.5, 0.10], 0.5, tag=3)

    def fu(p):
        return 0.0004 * nz(p, 60, 3, s=3) + 0.0022 * nz(p, 45, 4, 0.6, 7) * st(-0.02, 0.05, p[:, 0])

    return Umbau(S, fu, m=lambda p, m: np.where((m == 2) & (nz(p, 30, 3, s=2) + p[:, 0] * 9 > 0.55), 3, m))
