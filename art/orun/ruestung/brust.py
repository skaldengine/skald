"""Brustplatte mit Quellringen, Bachlauf und Grünspan"""

import numpy as np

from held_form import Form, nz
from held_ruestung import wolke
from sdf import F, V, rot, st
from .blech import MB, aufgerissen, huelle, rand


class Rost:
    """Rechts frisst sich der Grünspan durch: Narben, Löcher, ausgefressener Saum"""

    def __init__(s, S):
        s.S = S

    def f(s, p):
        n = nz(p, 24, 4, 0.58, 5)
        r = st(-0.06, 0.14, p[:, 0] + 0.05 * nz(p, 9, 2, s=8))
        return (
            r,
            r * (0.0020 * nz(p, 60, 4, 0.6, 9) + 0.0011 * np.abs(nz(p, 130, 3, s=2))) + 0.0004 * nz(p, 40, 3, s=1),
            (n - 0.62 + 0.34 * r) * 0.03 * (r > 0.05) - (r <= 0.05) * 1.0,
        )

    def __call__(s, p):
        p = np.asarray(p, F)
        d = s.S(p)
        n = np.nonzero(np.abs(d) < 0.012)[0]
        if len(n):
            r, a, G = s.f(p[n])
            d[n] = np.maximum(d[n] + a, G)
        return d

    def marke(s, p):
        m = s.S.marke(p)
        r, a, G = s.f(p)
        return np.where(
            (m == 2) & (r + 0.55 * nz(p, 26, 4, 0.6, 3) > 0.62),
            6,
            np.where((m == 1) & (r + 0.5 * nz(p, 26, 3, s=4) > 0.85), 6, np.where(m == 0, 2, m)),
        )


def quellringe(S, w, g, kr):
    """Quelle: Jadetropfen, Goldring, auslaufende Wellen; jede Welle verebbt an anderer Stelle"""
    S.kurve(w(kr(2.15)), 0.0040, 0.0008, tag=1, n=90, up=(0.2, 0, -1))
    S.ell(w([[0, 0]], 0.10)[0], (0.0165, 0.0165, 0.0085), 0.0006, tag=5)
    for i, r in enumerate((3.3, 4.7, 6.3, 8.1, 10.2, 12.6)):
        for k in range(2):
            a0 = g.uniform(0, 60) + 180 * k
            q = kr(r, a0, a0 + g.uniform(120, 172), 40, 0.96)
            S.kurve(
                w(q, 0.02),
                np.r_[0.0006, np.full(38, 0.0030 - 0.00022 * i), 0.0006],
                0.0022,
                form=1.7,
                up=(0.2, 0, -1),
                n=100,
                tag=2,
            )
    for i, r in enumerate((4.0, 5.5, 7.2, 9.1, 11.4)):
        S.kurve(w(kr(r)), 0.002, amp=0.0011, breit=0.0022, n=110)


def bachlauf(S, w):
    """Bachlauf nach unten, Wellenschnecken am Saum und unter den Schlüsselbeinen"""
    for x0, a in ((-0.9, 0.8), (0, 1.0), (0.9, 0.7)):
        t = np.linspace(0, 1, 14)
        S.kurve(
            w(np.c_[x0 + 0.55 * np.sin(t * 7 + x0 * 2) * a, -2.4 - t * 12.6], 0.03),
            np.r_[0.0008, np.full(12, 0.0022), 0.0010],
            0.0012,
            form=1.5,
            up=(0, 0, -1),
            tag=1,
        )
    for q, gr, s, d in (
        ((3.6, -12.6), 1.35, 1, 0.1),
        ((6.9, -13.2), 1.2, 1, 0.2),
        ((9.8, -12.4), 1.1, 1, 0.35),
        ((12.4, -10.6), 0.95, 1, 0.6),
        ((5.2, -9.9), 0.9, 1, 0.1),
        ((8.4, -10.0), 0.85, 1, 0.2),
        ((6.6, 8.6), 1.05, -1, 0.2),
        ((9.6, 8.2), 0.95, -1, -0.2),
        ((3.9, 7.9), 0.8, -1, 0.3),
        ((11.9, 5.4), 0.85, -1, -0.9),
        ((8.0, 5.7), 0.7, -1, 0),
    ):
        for m in (-1, 1):
            n0 = len(S.o)
            wolke(S, lambda a, h=0.0, m=m: w(np.asarray(a) * [m, 1], h), q, 0.30 * gr + 0.05, gr, s, d)
            S.o[n0:] = [o[:4] + ((2,) if i % 2 else (1,)) + o[5:] for i, o in enumerate(S.o[n0:])]


def rueckengrat(S, B):
    """Rücken: Grat aus Wirbelplatten, zwei Bögen"""
    H = lambda q: B.treffer(np.c_[np.asarray(q, float) / 100 + [0, MB[1]], np.full(len(q), 0.5)], (0, 0, -1), 1.0)
    for i in range(8):
        p = H([[0, 9.5 - 3.1 * i]])[0]
        S.quader(p + V(0, 0, 0.002), (0.017 - 0.0008 * i, 0.0125, 0.006), 0.004, 0.003, rot("x", 12), tag=2)
        S.ell(p + V(0, 0, 0.009), (0.004,) * 3, 0.001, tag=1)
    for s in (-1, 1):
        [
            S.kurve(
                H([(2.6 * s, 9 - j * 3), (6 * s, 7.2 - j * 3.2), (10 * s, 6.8 - j * 3.4), (13.6 * s, 7.4 - j * 3.4)]),
                [0.0034, 0.0040, 0.0036, 0.0010],
                0.002,
                form=1.6,
                up=(0, 0, 1),
                tag=2,
            )
            for j in range(6)
        ]


def goldwulst(zorn, S):
    """Goldener Randwulst"""
    # Goldener Randwulst
    N = Form(False)
    N.auf()
    T = huelle(0.0235)
    N.o += T.o
    N.schale(0.0085, 0.002)
    if zorn:
        aufgerissen(N, 0.010)
    rand(N, -0.0008)
    N.auf()
    T = huelle(0.03)
    N.o += T.o
    rand(N, 0.0075)
    N.zu(0.0012, 1)
    N.zu(0.001, 0)
    S.o += [(o[0], o[1], o[2], o[3], 1, o[5], o[6]) for o in N.o]


def brust(zorn=False):
    """Marken: 2 Bronze, 1 Gold, 4 innen, 5 Jade, 6 Grünspan"""
    S = huelle()
    B = S.stand()
    w = lambda q, h=0.0: (
        B.von_vorn(np.asarray(q, float) / 100 + [0, MB[1]])
        + V(0, 0, -1) * np.broadcast_to(np.asarray(h, F), len(q))[:, None] / 100
    )
    g = np.random.RandomState(4)
    kr = lambda r, a0=0, a1=360, n=44, e=1.0: np.c_[
        np.cos(np.radians(np.linspace(a0, a1, n))) * r, np.sin(np.radians(np.linspace(a0, a1, n))) * r * e
    ]
    quellringe(S, w, g, kr)
    bachlauf(S, w)
    rueckengrat(S, B)
    rand(S, 0)
    S.auf()
    [S.quader((0.18 * s, 1.2, 0.030), (0.06, 0.3, 0.003)) for s in (-1, 1)]
    S.zu(0.002, 1)
    S.rauh(0.0005, 30, 3, 7)
    S.schale(0.0055, 0.001)
    if zorn:
        aufgerissen(S, 0)
    goldwulst(zorn, S)
    return Rost(S)
