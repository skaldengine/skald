"""Totenmaske aus Jade und Gold"""

import numpy as np
from scipy.ndimage import gaussian_filter1d

from held_form import Form
from sdf import rot
from ..form import MG, Satz
from .bruch import Bruch


def maskenform(E, K):
    """Schädel, schmales Untergesicht, Kinn, Wangenbeine, flache Augenhöhlen, hohe Brauen"""
    # Schädel, schmales Untergesicht, Kinn, Wangenbeine
    E(0, 0.9, -0.4, 6.9, 10.4, 8.6)
    E(0, -4.6, 2.2, 5.1, 5.6, 6.5, 2.4)
    E(0, -8.0, 6.9, 1.9, 1.5, 1.9, 1.8)
    E(3.55, -1.6, 5.0, 2.25, 2.0, 2.4, 2.0, rot("z", 18))
    E(2.4, -6.0, 5.0, 1.7, 2.6, 2.0, 1.5)
    # Augenhöhlen flach, hohe geschwungene Brauen als feiner Grat
    E(2.95, 0.95, 9.5, 2.05, 1.20, 2.1, 1.3, rot("z", 4), mode=1)
    K(
        [(0.75, 1.6, 8.4), (1.5, 2.65, 8.5), (2.9, 3.25, 7.9), (4.5, 2.95, 6.5), (5.9, 1.7, 4.4)],
        [0.30, 0.36, 0.34, 0.30, 0.10],
        0.55,
        form=1.5,
    )


def lider(E, K, haft, Z):
    """geschlossene Lider: gewölbter Augapfel, Lidspalte tief gezogen, Lidfalte darüber"""
    E(2.95, 0.72, 6.35, 1.62, 1.22, 1.45, 0.45, rot("z", -2))
    lid = [(1.35, 0.62), (1.9, 0.18), (2.75, -0.12), (3.6, -0.02), (4.35, 0.38), (4.85, 0.72)]
    K(haft([(x, y + 0.10, 7.5) for x, y in lid], 0.02, Z), [0.10, 0.17, 0.20, 0.20, 0.17, 0.04], 0.10, form=1.6, tag=1)
    K(haft([(x, y - 0.17, 7.5) for x, y in lid], -0.02, Z), [0.05] * 6, amp=0.0016, breit=0.0009)
    K(haft([(x * 1.0 + 0.05, y * 0.55 + 1.38, 7.3) for x, y in lid], -0.01, Z), [0.05] * 6, amp=0.0012, breit=0.0011)


def nase(E, K):
    """Nase: langer schmaler Rücken"""
    K([(0, 2.4, 8.05), (0, 0.9, 8.75), (0, -0.7, 9.75), (0, -1.75, 10.45)], [0.62, 0.56, 0.62, 0.66], 1.25, form=1.9)
    E(0, -1.95, 10.35, 0.82, 0.66, 0.80, 0.45)
    E(0.98, -2.15, 9.35, 0.62, 0.58, 0.85, 0.35, rot("y", 14))
    E(0.52, -2.72, 9.75, 0.30, 0.26, 0.62, 0.16, mode=1, tag=4)


def mund(E, K, haft, Z):
    """Mund: volle, ruhige Lippen, Winkel kaum gehoben"""
    E(0, -4.0, 7.0, 2.7, 2.1, 2.45, 1.5)
    K(
        [(0, -3.92, 9.38), (0.55, -3.72, 9.36), (1.25, -3.92, 8.95), (2.05, -4.10, 8.15), (2.5, -4.08, 7.65)],
        [0.34, 0.40, 0.35, 0.22, 0.05],
        0.22,
        form=1.7,
    )
    K(
        [(0, -4.88, 9.25), (0.9, -4.86, 9.02), (1.7, -4.52, 8.35), (2.35, -4.16, 7.75)],
        [0.52, 0.46, 0.30, 0.05],
        0.22,
        form=1.8,
    )
    K(
        haft([(0, -4.38, 9), (0.6, -4.28, 9), (1.4, -4.34, 8.6), (2.2, -4.20, 7.8), (2.85, -3.92, 7.1)], -0.05, Z),
        [0.05] * 5,
        amp=0.0026,
        breit=0.0009,
    )
    K(haft([(0, -2.95, 9), (0, -3.6, 9)], 0, Z), [0.05] * 2, amp=0.0014, breit=0.0022, sp=False)
    K(haft([(0, -5.95, 9), (0.9, -5.85, 8.6)], 0, Z), [0.05] * 2, amp=0.0018, breit=0.0035)


def ohren(S, G, K):
    """lange Ohren mit Ring"""
    K(
        [
            (6.5, 1.6, 0.2),
            (7.3, 2.6, -0.8),
            (7.75, 1.6, -1.7),
            (7.6, -0.6, -1.6),
            (7.3, -2.4, -1.0),
            (7.35, -5.2, -0.7),
            (7.2, -6.6, -0.5),
            (6.9, -5.4, -0.2),
            (6.8, -2.6, 0.2),
            (6.75, -0.6, 0.4),
            (6.6, 1.0, 0.5),
        ],
        [0.30, 0.42, 0.42, 0.38, 0.36, 0.42, 0.46, 0.30, 0.26, 0.26, 0.22],
        0.25,
        form=1.8,
    )
    K([(6.9, 1.0, -0.3), (7.15, -0.4, -0.7), (6.95, -1.8, -0.3)], [0.35, 0.42, 0.25], 0.3)
    S.ring(G.P(7.25, -7.35, -0.55), (0.15, 0, 1), 0.0078, 0.0019, 0, tag=1)
    S.ell(G.P(7.3, -8.55, -0.55), (0.0036, 0.0062, 0.0036), 0.001, tag=1)


def goldrand(K, haft, Z):
    """Randwulst aus Gold rund um das Gesicht"""
    # Gold: Randwulst, Tränenbahnen, Quellzeichen auf der Stirn
    pts = np.array(
        [
            (-90, 0, -9.7, 7.6),
            (-72, 2.0, -9.3, 6.4),
            (-55, 3.8, -7.9, 4.6),
            (-35, 5.3, -5.2, 3.0),
            (-12, 6.2, -1.6, 2.2),
            (10, 6.55, 1.6, 2.0),
            (32, 6.35, 4.8, 2.0),
            (55, 4.6, 7.8, 2.6),
            (75, 2.0, 9.6, 3.0),
            (90, 0, 10.0, 3.1),
        ]
    )
    rand = haft([[np.interp(a, pts[:, 0], pts[:, k]) for k in (1, 2, 3)] for a in np.linspace(-90, 90, 60)], 0.06, Z, 3)
    rand = np.stack(
        [
            np.interp(
                np.linspace(0, 59, 40),
                np.arange(60),
                gaussian_filter1d(rand[:, k], 3, mode="nearest"),
            )
            for k in range(3)
        ],
        1,
    )
    rand[[0, -1], 0] = 0
    K(rand, [0.42] * 40, 0.06, form=2.4, flach=0.7, tag=1, n=140)
    K(rand * [0.945, 0.955, 1] + [0, 0, 0.55], [0.13] * 40, 0.04, tag=1, n=140)


def traenenbahnen(K, haft, Z):
    """Tränenbahnen aus Gold"""
    for i, (x0, dx, r) in enumerate(((2.75, 0.55, 0.17), (3.35, 1.0, 0.12))):
        t = np.linspace(0, 1, 9)
        K(
            haft(
                np.c_[
                    x0 + dx * t - 1.0 * t**2.4 * (1 + i * 0.4) + 0.10 * np.sin(t * 9 + i),
                    -0.35 - t * (7.0 - i * 1.5),
                    7.5 - 2.2 * t,
                ],
                0.03,
                Z,
                1,
            ),
            np.r_[[0.06], np.full(7, r), [r * 1.6]],
            0.05,
            form=1.6,
            tag=1,
        )


def quellzeichen(E, K, haft, Z):
    """Quellzeichen auf der Stirn"""
    for r, w in ((1.55, 0.15), (1.05, 0.12)):
        t = np.linspace(-0.5 * np.pi, 0.5 * np.pi, 14)
        K(
            haft(np.c_[np.cos(t) * r, 5.6 + np.sin(t) * r * 1.25, np.full(14, 8.0)], 0.02, Z),
            [w] * 14,
            0.04,
            form=1.7,
            tag=1,
        )
    E(*haft([(0, 5.5, 8.0)], 0.05, Z)[0], 0.55, 0.85, 0.40, 0.05, tag=1, sp=False)
    K(haft([(0, 6.6, 8), (0, 7.9, 7), (0, 9.3, 5.6)], 0.04, Z), [0.30, 0.22, 0.08], 0.05, form=1.5, tag=1, sp=False)


def scherben(zorn, G):
    """Mitten der Scherben, dicht um den Schlag am rechten Jochbein, und welche davon fehlen"""
    # Scherben: dicht um den Schlag am rechten Jochbein
    g = np.random.RandomState(11)
    q = g.uniform((-7, -9.5, 0), (7, 10.5, 0), (150, 3))
    w = np.exp(-((q[:, 0] - 4.2) ** 2 + (q[:, 1] - 3.5) ** 2) / 16) * 0.7 + 0.13
    q = q[g.rand(150) < w * (1.2 if zorn else 0.62)]
    q[:, 2] = 8.6 - 0.105 * q[:, 0] ** 2 - 0.035 * (q[:, 1] - 0.5) ** 2
    C = np.array([G.P(a) for a in q])
    if zorn:
        weg = q[:, 0] + 0.22 * q[:, 1] + 1.1 * np.sin(q[:, 1] * 1.1) > -0.2
        weg |= (q[:, 0] + 3) ** 2 + (q[:, 1] + 7.4) ** 2 < 3.0
    else:
        e = np.array([(4.9, 6.4), (3.3, 7.3), (5.6, 4.2), (3.9, 4.6), (4.0, 8.6), (4.6, -6.6), (3.1, -7.4)])
        q = np.r_[
            q[np.hypot(q[:, 0] - 4.6, q[:, 1] - 6.2) > 2.6],
            np.c_[e, 8.6 - 0.105 * e[:, 0] ** 2 - 0.035 * (e[:, 1] - 0.5) ** 2],
        ]
        C = np.array([G.P(a) for a in q])
        weg = np.arange(len(q)) == len(q) - 7
        weg[-2] = True
    return C, weg


def maske(zorn=False):
    """Ruhiges, geschlossenes Gesicht. Marken: 0 Jade, 1 Gold, 4 innen, 7 Goldnaht"""
    S = Form()
    G = Satz(S, MG)
    E, K, haft = G.E, G.K, G.haft
    Z = (0, -0.5, -1)
    maskenform(E, K)
    lider(E, K, haft, Z)
    nase(E, K)
    mund(E, K, haft, Z)
    ohren(S, G, K)
    G.basis = S.stand()
    goldrand(K, haft, Z)
    traenenbahnen(K, haft, Z)
    quellzeichen(E, K, haft, Z)
    G.basis = None
    S.rauh(0.00028, 60, 3, 2)
    S.rauh(0.0005, 14, 2, 5)
    S.schale(0.0040, 0.0008)
    # nur die Vorderseite, unten offen
    S.auf()
    S.ebene(G.P(0, 0, 1.4), (0, -0.10, 1), 0, 0)
    [S.auf(), S.ebene(G.P(0, 0, -2.6), (0, 0, 1), 0, 0), S.ebene(G.P(6.25, 0, 0), (-1, 0, 0), 0, 2), S.zu(0, 0)]
    S.zu(0.0008, 2)
    C, weg = scherben(zorn, G)
    return Bruch(S, C, weg)
