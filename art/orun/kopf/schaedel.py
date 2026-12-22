"""Drachenschädel, der wie ein Helm über der Maske sitzt"""

import numpy as np

from held_form import Form
from sdf import V, rot
from ..form import MS, Satz
from .umbau import Umbau, knochenrisse

DS = rot("x", -5)
MK = MS + V(0, 0.020, 0)


def schaedel(sc=1.12, M=None, D=None):
    """Oberer Drachenschädel, sitzt wie ein Helm über der Maske. Marken: 0 Knochen, 1 Zahn, 2 Bronze, 4 dunkel"""
    S = Form()
    H = Satz(S, MK if M is None else M, DS if D is None else D, sc)
    E, K = H.E, H.K
    haft = H.haft
    E(0, 1.6, -3.2, 5.4, 4.0, 6.6)
    E(0, 1.2, 3.0, 4.9, 3.4, 5.5, 2.2)  # Hirnschädel, Stirn
    K(
        [(0, 1.5, 4), (0, 1.4, 9), (0, 0.7, 15), (0, 0.1, 20), (0, -0.5, 23.4)],
        [4.2, 3.35, 2.6, 2.35, 1.7],
        1.8,
        flach=0.80,
        up=(0, 1, -0.1),
    )
    E(0, 0.1, 22.0, 2.15, 1.35, 1.9, 1.2)
    K(
        [(0, 0.9, 19.5), (0, 1.0, 22.6), (0, 0.1, 24.6), (0, -1.6, 25.0)],
        [0.6, 0.8, 0.75, 0.15],
        0.7,
        form=1.5,
        sp=False,
    )  # Schnauze mit breiter Nase
    K(
        [(1.6, 3.6, -4), (2.3, 4.2, 2), (2.0, 3.5, 8), (1.5, 2.6, 14), (1.2, 1.8, 19)],
        [0.5, 0.9, 0.75, 0.55, 0.3],
        0.8,
        form=1.5,
    )
    K([(0, 4.6, -8), (0, 5.2, -3), (0, 4.4, 3), (0, 3.5, 9)], [0.5, 0.8, 0.6, 0.1], 0.8, form=1.4, sp=False)
    # Oberkieferleiste, Jochbogen, Hinterhaupt
    K(
        [(2.0, -1.4, 21.5), (2.9, -1.5, 16), (3.7, -1.7, 10), (4.7, -1.9, 4.5), (5.9, -1.8, 0.5)],
        [0.95, 1.0, 1.1, 1.1, 0.9],
        0.9,
        form=2.0,
    )
    K(
        [(4.6, -0.6, 5), (6.7, -0.9, 1.6), (7.3, -1.0, -3), (6.2, -0.7, -7), (4.6, 0.4, -8.6)],
        [0.85, 0.80, 0.75, 0.85, 0.9],
        0.7,
        form=1.7,
        flach=0.8,
    )
    K([(4.4, 2.4, 3.2), (5.9, 1.4, 1.2), (6.8, -0.6, 0.2)], [0.8, 0.55, 0.6], 0.5)
    K([(3.6, 4.2, 5.2), (5.0, 4.8, 3.0), (6.2, 5.6, -0.6), (7.3, 6.9, -4)], [0.9, 1.0, 0.7, 0.05], 0.7, form=1.6)
    K([(4.8, 3.6, -3.2), (6.2, 4.2, -5.0)], [1.6, 2.0], 0.9)  # Brauenhorn, Rosenstock
    for x, y, f, L in ((5.0, 0.4, -8.5, 3.4), (3.4, 2.0, -9.2, 4.2), (6.6, -1.4, -6.2, 2.8)):
        K([(x, y, f), (x * 1.25, y + 0.5, f - L * 0.6), (x * 1.38, y + 1.3, f - L)], [0.8, 0.5, 0.05], 0.6, form=1.6)
    # Öffnungen: Augen, Fenster davor, Nase, Schläfe
    E(4.6, 1.5, 4.0, 1.9, 1.75, 2.3, 0.5, rot("z", -18), mode=1, tag=4)
    E(5.0, 1.0, 3.0, 2.2, 1.2, 1.6, 0.5, mode=1, tag=4)
    K([(3.9, 0.9, 8.0), (3.4, 0.7, 12.5)], [1.15, 0.55], 0.4, mode=1, tag=4)
    K([(1.35, 1.35, 18.9), (1.55, 0.75, 22.4)], [0.62, 0.72], 0.30, mode=1, tag=4)
    E(5.0, 1.7, -4.5, 1.7, 1.7, 2.2, 0.6, mode=1, tag=4)
    for f in np.linspace(9, 20, 7):
        E(3.4 - 0.10 * (f - 9), -0.5, f, 0.22, 0.26, 0.7, 0.1, mode=1, tag=4)
    # innen hohl, unten offen
    E(0, -2.2, -2.5, 5.6, 4.9, 7.4, 0.5, mode=1, tag=4)
    K([(0, -2.6, 3), (0, -2.6, 12), (0, -2.4, 20)], [3.4, 2.5, 1.4], 0.5, mode=1, tag=4)
    # Zähne: ungleich, einzelne fehlen
    g = np.random.RandomState(7)
    f = 21.6
    i = 0
    while f > 0.8:
        for s in (-1, 1):
            x = np.interp(f, [0.5, 4.5, 10, 16, 21.5], [5.85, 4.7, 3.7, 2.9, 2.0])
            gross = {1: 3.0, 2: 3.6, 5: 3.4, 6: 2.6}.get(i, 1.7) * g.uniform(0.8, 1.15)
            kaputt = g.rand() < 0.14
            r = 0.30 + 0.115 * gross
            if g.rand() < 0.06:
                continue
            q = np.array(
                [
                    (x, -2.0, f),
                    (x * 1.04, -2.3 - gross * 0.55, f + 0.10 * gross),
                    (x * 1.0, -2.3 - gross, f - 0.16 * gross),
                ]
            )
            q = q[:2] if kaputt else q
            q[:, 0] *= s
            K(q, [r, r * 0.70, 0.04][: len(q)], 0.25, tag=1, sp=False)
        f -= g.uniform(1.25, 1.75)
        i += 1
    for f in (22.8, 23.6):
        K(
            [(0.75 * (24.4 - f), -1.7, f), (0.75 * (24.4 - f), -3.1, f + 0.2), (0.7 * (24.4 - f), -4.0, f - 0.1)],
            [0.42, 0.28, 0.04],
            0.2,
            tag=1,
        )
    # Reif aus Bronze um die Schnauze und die Stirn, Kordelloch
    for f0, y0, w in ((13.4, 0.9, 0.55), (-0.6, 1.4, 0.75)):
        t = np.linspace(-0.12 * np.pi, 1.12 * np.pi, 26)
        Q = haft(np.c_[np.cos(t) * 9, y0 + np.sin(t) * 9, np.full(26, f0)], 0.10, (0, y0 - 1.0, f0), 1)
        K(Q, [w] * 26, 0.05, form=3.0, flach=0.34, tag=2, sp=False, n=70)
        for a in Q[2:-1:3]:
            q = np.array([0, y0 - 1, f0])
            d = (a - q) / np.linalg.norm(a - q)
            E(*(a + d * 0.16), 0.24, 0.24, 0.24, 0.03, tag=2, sp=False)
    S.rauh(0.0010, 26, 3, 3)
    return Umbau(S, knochenrisse(2))
