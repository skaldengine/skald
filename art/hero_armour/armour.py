import numpy as np

from hero_form import Form
from sdf import F, V
from .ornaments import PROF, R, dragon, cloud


def discs(S, w0):
    X, Y = 0.083, 1.332
    kr = lambda r, n=40: np.c_[
        8.3 + np.cos(np.linspace(0, 2 * np.pi, n)) * r, 3.2 + np.sin(np.linspace(0, 2 * np.pi, n)) * r
    ]
    S.curve(w0(kr(7.15)), 0.0052, 0.001, tag=1, form=1.6, n=120, up=(0.3, 0, -1))
    S.curve(w0(kr(6.35), 0.02), 0.0022, 0.0005, tag=1, n=120, up=(0.3, 0, -1))
    for a in np.arange(0, 360, 15):
        S.elbow(
            w0([[8.3 + np.cos(np.radians(a)) * 6.75, 3.2 + np.sin(np.radians(a)) * 6.75]], 0.12)[0],
            (0.0021,) * 3,
            0.0003,
            tag=1,
        )
    n0 = len(S.o)
    dragon(S, X, Y, 1.12)
    for i in range(n0, len(S.o)):
        S.o[i] = S.o[i][:4] + (1,) + S.o[i][5:]


def middle(S, w0):
    n0 = len(S.o)
    S.elbow(w0([[0, 7.3]], 0.3)[0], (0.011, 0.011, 0.008), 0.001, sp=False)
    S.curve(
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
        S.curve(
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
        cloud(S, w0, q, 0.30 * g + 0.06, g, s, d)
    for a_, r_ in zip(np.arange(0, 360, 30), [2.9, 5.5] * 6):
        q = np.array([8.3 + np.cos(np.radians(a_ + 12)) * r_, 3.2 + np.sin(np.radians(a_ + 12)) * r_])
        cloud(S, w0, q, 0.15, 0.52, 1, np.radians(a_), 0.0)
    S.curve(
        w0([(0, 5.0), (0, 1), (0, -4), (0, -9.4)], 0.05),
        [0.0036, 0.0052, 0.0056, 0.0040],
        0.0008,
        form=1.4,
        up=(0, 0, -1),
        sp=False,
    )
    for y in (3.2, 0, -3.4, -6.8):
        S.elbow(w0([[0, y]], 0.28)[0], (0.0048, 0.0060, 0.0036), 0.0006, sp=False)
    for i in range(n0, len(S.o)):
        S.o[i] = S.o[i][:4] + (1,) + S.o[i][5:]


def back(S, B):
    H = lambda q, h=0.0: (
        B.hits(np.c_[np.asarray(q, float) / 100 + [0, 1.30], np.full(len(q), 0.5)], (0, 0, -1), 1.0)
        + V(0, 0, 1) * np.broadcast_to(np.asarray(h, F), len(q))[:, None] / 100
    )
    for r, d in ((8.2, 0.0055), (7.2, 0.0024), (3.0, 0.0040)):
        t = np.linspace(0, 2 * np.pi, 40)
        S.curve(H(np.c_[np.cos(t) * r, 2 + np.sin(t) * r]), d, 0.001, tag=1, form=1.6, n=120, up=(0, 0, 1), sp=False)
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
        cloud(S, H, q, 0.32 * g + 0.05, g, s, d)
        S.o[n0] = S.o[n0][:4] + (1,) + S.o[n0][5:]


def pattern(S):
    S.onto()
    S.elbow((0, 1.52, -0.05), (0.108, 0.115, 0.20), 0, tag=0)
    S.shut(0.003, 1)
    S.curve([R.A - V(0.012, 0.02, 0), R.A + R.d * 0.3], [0.074, 0.115], 0.003, mode=1, smooth=False, tag=0)
    S.plane((0, 1.155, 0), (0, -1, 0), 0.003)
    S.plane((0, 1.455, 0), (0, 1, 0), 0.003)
    S.onto()
    S.cuboid((0.18, 1.2, 0.012), (0.06, 0.3, 0.004))
    S.shut(0.002, 1)
    S.rough(0.00035, 45, 3, 7)
    S.shell(0.0050, 0.001)


def rimbulge():
    N = Form()
    N.onto()
    N.trunk(PROF, 0.0265)
    N.elbow((0.080, 1.335, -0.075), (0.0945, 0.0925, 0.0645), 0.03)
    N.shell(0.008, 0.002)

    def reg(T, m):
        T.onto()
        T.plane((0, 1.155 + m, 0), (0, -1, 0), 0, 0)
        T.plane((0, 1.455 - m, 0), (0, 1, 0), 0.004)
        T.onto()
        T.elbow((0, 1.52, -0.05), (0.108 + m, 0.115 + m, 0.20 + m))
        T.shut(0.003, 1)
        T.curve([R.A - V(0.012, 0.02, 0), R.A + R.d * 0.3], [0.074 + m, 0.115 + m], 0.003, mode=1, smooth=False)
        T.onto()
        T.cuboid((0.18, 1.2, 0.012), (0.06, 0.3, 0.004 + m))
        T.shut(0.002, 1)

    reg(N, -0.0005)
    N.shut(0.0022, 2)
    reg(N, 0.0085)
    N.shut(0.0015, 1)
    N.shut(0.001, 0)
    N.o = [(o[0], o[1], o[2], o[3], 1, o[5], o[6]) for o in N.o]
    return N


def chest():
    S = Form()
    S.trunk(PROF, 0.024)
    w0 = lambda q, h=0.0: (
        B.since_front(np.asarray(q, float) / 100 + [0, 1.30])
        + V(0, 0, -1) * np.broadcast_to(np.asarray(h, F), len(q))[:, None] / 100
    )
    S.elbow((0.080, 1.335, -0.075), (0.092, 0.090, 0.062), 0.03)
    S.curve(
        [(0, 1.42, -0.128), (0, 1.33, -0.141), (0, 1.24, -0.137), (0, 1.19, -0.130)],
        [0.010, 0.012, 0.011, 0.002],
        0.02,
        form=1.4,
        up=(0, 0, -1),
        sp=False,
    )
    B = S.stand()
    discs(S, w0)
    middle(S, w0)
    back(S, B)
    pattern(S)
    N = rimbulge()
    S.o += N.o
    return S
