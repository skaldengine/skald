"""Wurzelstock mit Ästen, Bachkieseln und Sinter"""

import numpy as np

from held_form import Form, nz, spline
from sdf import F, V, rot, st
from ..form import R, SB, o_
from ..kopf import Umbau
from .wurzelwege import wurzelwege

# Äste: Punkte um die Schulter und Dicken
AST = [
    (
        [
            (-0.01, 0.02, 0.03),
            (0.030, 0.085, 0.055),
            (0.012, 0.150, 0.040),
            (0.050, 0.205, 0.010),
            (0.036, 0.262, -0.012),
        ],
        [0.040, 0.031, 0.025, 0.019, 0.012],
    ),
    (
        [(0.022, 0.118, 0.046), (0.075, 0.150, 0.080), (0.080, 0.200, 0.110), (0.112, 0.232, 0.120)],
        [0.018, 0.014, 0.010, 0.006],
    ),
    (
        [
            (0.05, 0.0, -0.02),
            (0.115, 0.040, -0.050),
            (0.150, 0.086, -0.030),
            (0.212, 0.110, -0.035),
            (0.235, 0.168, -0.010),
        ],
        [0.038, 0.028, 0.022, 0.016, 0.010],
    ),
    ([(0.150, 0.086, -0.030), (0.170, 0.125, -0.075), (0.215, 0.150, -0.098)], [0.015, 0.011, 0.006]),
    (
        [(-0.05, 0.03, 0.04), (-0.050, 0.085, 0.100), (-0.088, 0.125, 0.118), (-0.092, 0.180, 0.135)],
        [0.028, 0.021, 0.015, 0.008],
    ),
    (
        [
            (0.055, -0.02, 0.03),
            (0.120, -0.015, 0.065),
            (0.172, 0.022, 0.055),
            (0.215, 0.010, 0.080),
            (0.262, 0.040, 0.092),
        ],
        [0.030, 0.022, 0.017, 0.012, 0.006],
    ),
    ([(0.172, 0.022, 0.055), (0.205, 0.060, 0.040), (0.250, 0.078, 0.050)], [0.012, 0.009, 0.005]),
    ([(0.02, 0.05, -0.05), (0.040, 0.105, -0.095), (0.018, 0.140, -0.120)], [0.022, 0.015, 0.008]),
]


def aeste(S, g, O):
    """Knorrige Äste: drei bis vier verdrehte Stränge, gegabelt, an den Enden abgebrochen und gesplittert"""
    # Knorrige Äste: je drei bis vier verdrehte Stränge, gegabelt, an den Enden abgebrochen und gesplittert
    for nr, (p, r) in enumerate(AST):
        n = 34
        q = spline(np.c_[O + np.array(p), r], n)
        t = np.linspace(0, 1, n)
        q[:, :3] += (
            np.stack([nz(np.c_[t * 4.5, 0 * t + nr * 7.3, 0 * t], 1, 3, s=k + 4) for k in range(3)], 1)
            * 0.020
            * np.sin(np.pi * t)[:, None]
        )
        T_ = np.gradient(q[:, :3], axis=0)
        T_ /= np.linalg.norm(T_, axis=1)[:, None]
        u = np.cross(T_, V(0.3, 0.2, 0.9))
        u /= np.linalg.norm(u, axis=1)[:, None]
        v = np.cross(T_, u)
        m_ = 4 if r[0] > 0.025 else 3
        for k in range(m_):
            a = k / m_ * 6.28 + t * (4.2 if nr % 2 else -3.6) + 0.5 * nz(np.c_[t * 4, 0 * t + k, 0 * t + nr], 1, 2, s=3)
            S.kurve(
                q[:, :3] + (u * np.cos(a)[:, None] + v * np.sin(a)[:, None]) * q[:, 3:] * 0.55,
                q[:, 3] * (0.58 + 0.20 * nz(np.c_[t * 6, 0 * t + k * 3, 0 * t + nr], 1, 2, s=9)),
                0.004,
                glatt=False,
            )
        d, e = T_[-1], q[-1, :3]
        rr = q[-1, 3]
        for k in range(6):
            a = k / 6 * 6.28 + g.uniform(-0.3, 0.3)
            c = e + (u[-1] * np.cos(a) + v[-1] * np.sin(a)) * rr * 0.6
            h = g.uniform(0.008, 0.034) * (rr / 0.012) ** 0.5
            S.kurve(
                [c - d * 0.012, c + d * h * 0.5, c + d * h + g.normal(0, 0.002, 3)],
                [rr * 0.46, rr * 0.30, 0.0005],
                0.002,
                tag=7,
                form=1.5,
            )
        for i in (8, 15, 22):
            a = g.uniform(0, 6.28)
            d = (u[i] * np.cos(a) + v[i] * np.sin(a)) * 0.8 + T_[i] * 0.5
            c = q[i, :3]
            S.kurve(
                [c, c + d * q[i, 3] * 1.5, c + d * q[i, 3] * g.uniform(1.9, 3.4)],
                [q[i, 3] * 0.55, q[i, 3] * 0.38, q[i, 3] * 0.18],
                0.006,
                glatt=False,
            )


def bachkiesel(S, g, O):
    """Bachkiesel, von den Wurzeln umschlossen"""
    T = S.stand()
    for x, y, z, r in (
        (0.030, 0.035, -0.062, 0.030),
        (0.075, 0.000, -0.050, 0.020),
        (-0.070, 0.030, -0.050, 0.017),
        (0.045, -0.045, -0.085, 0.015),
        (-0.02, 0.045, 0.085, 0.026),
        (0.085, -0.02, 0.065, 0.018),
        (-0.02, -0.09, -0.095, 0.013),
    ):
        c = O + V(x, y, z)
        e = V(x, y + 0.02, z)
        e /= np.linalg.norm(e)
        c = T.treffer((c + e * 0.10)[None].astype(F), (-e)[None].astype(F), 0.3)[0]
        S.ell(
            c - e * r * 0.42,
            (r * g.uniform(0.9, 1.4), r * g.uniform(0.55, 0.7), r * g.uniform(0.9, 1.2)),
            0.004,
            rot("y", g.uniform(0, 180)) @ rot("z", g.uniform(-30, 30)),
            tag=8,
        )


def sinter(S, g):
    """Sinter: Kruste am Oberarm, Zapfen"""
    for i in range(20):
        t = g.uniform(0.03, 0.30)
        a = g.uniform(-2.4, 2.4)
        D = o_ * np.cos(a) + V(0, 0, -1) * np.sin(a)
        r = g.uniform(0.008, 0.020)
        S.ell(R.A + R.d * t + D * (0.054 - 0.05 * t), (r, r * 1.3, r), 0.022, tag=3)
    for i in range(15):
        t = g.uniform(0.05, 0.34)
        a = g.uniform(-1, 1)
        p = R.A + R.d * t + R.inw * (0.040 - 0.03 * t) * 1.1 + V(0, 0, 0.035 * a)
        l = g.uniform(0.022, 0.085) * (1 - 0.5 * abs(a))
        S.kurve([p + V(0, 0.015, 0), p - V(0, l * 0.35, 0), p - V(0, l, 0)], [0.011, 0.0055, 0.0013], 0.008, tag=3)


def wurzeln(zorn=False):
    """Wurzelstock und kriechende Wurzeln. Marken: 0 Holz, 3 Sinter, 8 Stein, 9 Moos, 7 Bruchholz"""
    S = Form(False)
    g = np.random.RandomState(8)
    O = SB + V(0.004, 0.030, 0.0)
    S.ell(O, (0.082, 0.070, 0.086), 0.02)
    S.ell(O + V(-0.07, 0.040, 0.02), (0.060, 0.042, 0.060), 0.03)
    S.ell(O + V(0.055, -0.03, 0), (0.055, 0.062, 0.070), 0.03)
    for w in wurzelwege(zorn):
        S.kurve(w[:, :3], w[:, 3], 0.0055, glatt=False)
    aeste(S, g, O)
    bachkiesel(S, g, O)
    sinter(S, g)

    def fu(p):
        q = p + 0.020 * np.stack([nz(p, 9, 2, s=k) for k in range(3)], 1)
        rinde = np.abs(nz(q, (95, 26, 95), 4, 0.6, 5))
        m = S.marke(p)
        h = m == 0
        return np.where(
            h | (m == 7),
            0.0032 * rinde - 0.0010 + 0.0015 * nz(p, 28, 2, s=2) - 0.0035 * moos(p) * h,
            np.where(m == 3, 0.0022 * nz(p, 60, 4, 0.6, 7), 0.0006 * nz(p, 50, 3, s=6)),
        )

    def moos(p):
        return st(0.02, 0.34, nz(p, 15, 4, 0.58, 12) + 0.10 + 0.9 * (p[:, 1] - 1.42) * 1.2)

    def m(p, k):
        e = V(0, 0.004, 0)
        o = (S(p + e) - S(p - e)) / 0.008
        return np.where((k == 0) & (moos(p) > 0.5) & (o > -0.10 + 0.45 * nz(p, 30, 2, s=3)), 9, k)

    return Umbau(S, fu, 0.012, m)
