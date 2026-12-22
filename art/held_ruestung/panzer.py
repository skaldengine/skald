"""Brustpanzer mit Drachenrelief"""

import numpy as np

from held_form import Form
from sdf import F, V
from .zierrat import PROF, R, drache, wolke


def scheiben(S, w0):
    """Runde Scheiben mit Wulstrand und Nieten, darin je ein Drache"""
    # Scheiben mit Wulstrand
    X, Y = 0.083, 1.332
    kr = lambda r, n=40: np.c_[
        8.3 + np.cos(np.linspace(0, 2 * np.pi, n)) * r, 3.2 + np.sin(np.linspace(0, 2 * np.pi, n)) * r
    ]
    S.kurve(w0(kr(7.15)), 0.0052, 0.001, tag=1, form=1.6, n=120, up=(0.3, 0, -1))
    S.kurve(w0(kr(6.35), 0.02), 0.0022, 0.0005, tag=1, n=120, up=(0.3, 0, -1))
    for a in np.arange(0, 360, 15):
        S.ell(
            w0([[8.3 + np.cos(np.radians(a)) * 6.75, 3.2 + np.sin(np.radians(a)) * 6.75]], 0.12)[0],
            (0.0021,) * 3,
            0.0003,
            tag=1,
        )
    n0 = len(S.o)
    C_ = S.stand()
    drache(S, X, Y, 1.12)
    for i in range(n0, len(S.o)):
        S.o[i] = S.o[i][:4] + (1,) + S.o[i][5:]


def mitte(S, w0):
    """Mitte: flammende Perle, Wolken, Bänder"""
    n0 = len(S.o)
    S.ell(w0([[0, 7.3]], 0.3)[0], (0.011, 0.011, 0.008), 0.001, sp=False)
    S.kurve(
        w0(np.c_[np.cos(np.linspace(0, 6.283, 30)) * 1.55, 7.3 + np.sin(np.linspace(0, 6.283, 30)) * 1.55]),
        0.0018,
        0.0004,
        sp=False,
        up=(0, 0, -1),
        n=70,
    )
    for a, L in ((90, 2.6), (62, 2.1), (118, 2.1), (30, 1.7), (150, 1.7), (-30, 1.4), (210, 1.4)):
        d = np.array([np.cos(np.radians(a)), np.sin(np.radians(a))])
        q = np.array([-d[1], d[0]])
        S.kurve(
            w0(
                [[0, 7.3] + d * 1.6, [0, 7.3] + d * (1.6 + L * 0.5) + q * 0.25, [0, 7.3] + d * (1.6 + L) - q * 0.10],
                [0.05, 0.12, 0.1],
            ),
            [0.0036, 0.0032, 0.0003],
            0.0006,
            form=1.4,
            up=(0, 0, -1),
            sp=False,
        )
    for q, g, s, d in (
        ((2.6, -3.0), 1.25, 1, 0.5),
        ((2.9, -7.6), 1.55, 1, 0.0),
        ((7.6, -7.4), 1.7, 1, 0.05),
        ((12.4, -7.0), 1.6, 1, 0.3),
        ((15.4, -3.6), 1.2, 1, 0.9),
        ((5.2, -10.8), 1.25, -1, 0.0),
        ((10.2, -10.9), 1.3, -1, 0.05),
        ((14.4, -10.0), 1.1, -1, 0.15),
        ((2.7, 10.3), 0.9, 1, 0.5),
        ((13.8, 10.0), 1.1, -1, -0.7),
        ((15.6, 7.0), 0.8, -1, -1.2),
    ):
        wolke(S, w0, q, 0.30 * g + 0.06, g, s, d)
    for a_, r_ in zip(np.arange(0, 360, 30), [2.9, 5.5] * 6):
        q = np.array([8.3 + np.cos(np.radians(a_ + 12)) * r_, 3.2 + np.sin(np.radians(a_ + 12)) * r_])
        wolke(S, w0, q, 0.15, 0.52, 1, np.radians(a_), 0.0)
    S.kurve(
        w0([(0, 5.0), (0, 1), (0, -4), (0, -9.4)], 0.05),
        [0.0036, 0.0052, 0.0056, 0.0040],
        0.0008,
        form=1.4,
        up=(0, 0, -1),
        sp=False,
    )
    for y in (3.2, 0, -3.4, -6.8):
        S.ell(w0([[0, y]], 0.28)[0], (0.0048, 0.0060, 0.0036), 0.0006, sp=False)
    for i in range(n0, len(S.o)):
        S.o[i] = S.o[i][:4] + (1,) + S.o[i][5:]


def ruecken(S, B):
    """Rücken: große Scheibe, Wolken"""
    H = lambda q, h=0.0: (
        B.treffer(np.c_[np.asarray(q, float) / 100 + [0, 1.30], np.full(len(q), 0.5)], (0, 0, -1), 1.0)
        + V(0, 0, 1) * np.broadcast_to(np.asarray(h, F), len(q))[:, None] / 100
    )
    for r, d in ((8.2, 0.0055), (7.2, 0.0024), (3.0, 0.0040)):
        t = np.linspace(0, 2 * np.pi, 40)
        S.kurve(H(np.c_[np.cos(t) * r, 2 + np.sin(t) * r]), d, 0.001, tag=1, form=1.6, n=120, up=(0, 0, 1), sp=False)
    for q, g, s, d in (
        ((2.2, 6.9), 1.3, 1, 0.1),
        ((5.2, 3.4), 1.3, 1, 1.0),
        ((4.9, -0.9), 1.3, 1, 1.9),
        ((1.9, -3.4), 1.2, 1, 2.8),
        ((12.2, 7.0), 1.7, 1, 0),
        ((12.4, 1.6), 1.6, -1, 0),
        ((12.2, -4.2), 1.7, 1, 0.2),
        ((6.4, -9.2), 1.7, -1, 0),
        ((1.8, -10.2), 1.1, 1, 0),
    ):
        n0 = len(S.o)
        wolke(S, H, q, 0.32 * g + 0.05, g, s, d)
        S.o[n0] = S.o[n0][:4] + (1,) + S.o[n0][5:]


def zuschnitt(S):
    """Zuschnitt: Hals, Arme, Unterkante, Seitenspalt"""
    S.auf()
    S.ell((0, 1.52, -0.05), (0.108, 0.115, 0.20), 0, tag=0)
    S.zu(0.003, 1)
    S.kurve([R.A - V(0.012, 0.02, 0), R.A + R.d * 0.3], [0.074, 0.115], 0.003, mode=1, glatt=False, tag=0)
    S.ebene((0, 1.155, 0), (0, -1, 0), 0.003)
    S.ebene((0, 1.455, 0), (0, 1, 0), 0.003)
    S.auf()
    S.quader((0.18, 1.2, 0.012), (0.06, 0.3, 0.004))
    S.zu(0.002, 1)
    S.rauh(0.00035, 45, 3, 7)
    S.schale(0.0050, 0.001)


def randwulst():
    """Randwulst rundum: dieselbe Schale etwas größer, nur am Rand"""
    N = Form()
    N.auf()
    N.rumpf(PROF, 0.0265)
    N.ell((0.080, 1.335, -0.075), (0.0945, 0.0925, 0.0645), 0.03)
    N.schale(0.008, 0.002)

    def reg(T, m):
        T.auf()
        T.ebene((0, 1.155 + m, 0), (0, -1, 0), 0, 0)
        T.ebene((0, 1.455 - m, 0), (0, 1, 0), 0.004)
        T.auf()
        T.ell((0, 1.52, -0.05), (0.108 + m, 0.115 + m, 0.20 + m))
        T.zu(0.003, 1)
        T.kurve([R.A - V(0.012, 0.02, 0), R.A + R.d * 0.3], [0.074 + m, 0.115 + m], 0.003, mode=1, glatt=False)
        T.auf()
        T.quader((0.18, 1.2, 0.012), (0.06, 0.3, 0.004 + m))
        T.zu(0.002, 1)

    reg(N, -0.0005)
    N.zu(0.0022, 2)
    reg(N, 0.0085)
    N.zu(0.0015, 1)
    N.zu(0.001, 0)
    N.o = [(o[0], o[1], o[2], o[3], 1, o[5], o[6]) for o in N.o]
    return N


def brust():
    """Vorder- und Rückenplatte. Marken: 0 Eisenblech, 1 Bronze, 4 innen, 5 Leder"""
    S = Form()
    S.rumpf(PROF, 0.024)
    w0 = lambda q, h=0.0: (
        B.von_vorn(np.asarray(q, float) / 100 + [0, 1.30])
        + V(0, 0, -1) * np.broadcast_to(np.asarray(h, F), len(q))[:, None] / 100
    )
    # Muskelandeutung: gewölbte Brust, Mittelgrat
    S.ell((0.080, 1.335, -0.075), (0.092, 0.090, 0.062), 0.03)
    S.kurve(
        [(0, 1.42, -0.128), (0, 1.33, -0.141), (0, 1.24, -0.137), (0, 1.19, -0.130)],
        [0.010, 0.012, 0.011, 0.002],
        0.02,
        form=1.4,
        up=(0, 0, -1),
        sp=False,
    )
    B = S.stand()
    scheiben(S, w0)
    mitte(S, w0)
    ruecken(S, B)
    zuschnitt(S)
    N = randwulst()
    S.o += N.o
    return S
