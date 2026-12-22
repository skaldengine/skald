"""Einfache Figur aus Kapseln für den Bogen"""

import math

import numpy as np

from .drehung import nz, ry
from .felder import V4
from .gestell import Lage, two_bone

HAUT = (196, 168, 140)
STOFF = (120, 126, 138)
LEDER = (92, 74, 60)
ROT = (150, 60, 52)
SEITE = ((84, 110, 150), (150, 110, 84))  # links blau, rechts braun


def rumpf(g):
    nase = g.head + g.rk @ np.array([0, 0.07, -0.06]), g.head + g.rk @ np.array([0, 0.05, -0.125])
    return [
        (g.hip, g.sp, 0.135, 0.125, STOFF),
        (g.sp, g.ch, 0.125, 0.15, STOFF),
        (g.ch, g.neck, 0.15, 0.06, STOFF),
        (g.neck, g.head, 0.055, 0.06, HAUT),
        (g.head + g.rk @ np.array([0, 0.03, -0.01]), g.top, 0.085, 0.085, HAUT),
        (*nase, 0.03, 0.015, ROT),
        (g.sh[0], g.sh[1], 0.07, 0.07, STOFF),
    ]


def arme(R, P, g):
    """Kapseln beider Arme und die Handgelenke (links, rechts)"""
    C = []
    hand = [None, None]
    for k in (1, 0):
        s = -1 if k == 0 else 1
        t = g.mid + P["hand_l" if k == 0 else "hand_r"]
        if k == 0 and P["two"][0] > 0:
            t = t + (hand[1] - nz(P["blade"]) * 0.115 - t) * P["two"][0]
        e = math.radians(P["elbow_l" if k == 0 else "elbow_r"][0] * s)
        c, q = math.cos(e), math.sin(e)
        po = np.array([s * 0.45, -0.75, 0.55])
        po = np.array([c * po[0] - q * po[1], q * po[0] + c * po[1], po[2]])
        el, wr = two_bone(g.sh[k], t, R.la, R.lb, po)
        hand[k] = wr
        C.append((g.sh[k], el, 0.055, 0.045, SEITE[k]))
        C.append((el, wr, 0.045, 0.034, SEITE[k]))
        C.append((wr, wr + nz(wr - el) * 0.08, 0.04, 0.035, LEDER))
    return C, hand


def beine(R, P, g):
    C = []
    for k, n in enumerate(V4):
        s = -1 if k == 0 else 1
        F = P["zeig"][n]
        Y = ry(F[3])
        an = np.array([F[0], F[1] + R.ank, F[2]])
        po = Y @ ry(-P["knees"][k] * s) @ np.array([0, 0.25, -1.0]) * 0.65 + g.rh @ np.array([0, 0, -1.0]) * 0.35
        kn, a = two_bone(g.hp[k], an, R.ba, R.bb, po)
        C.append((g.hp[k], kn, 0.085, 0.06, SEITE[k]))
        C.append((kn, a, 0.058, 0.042, SEITE[k]))
        C.append((a + Y @ np.array([0, -0.03, 0.06]), a + Y @ np.array([0, -0.05, -0.15]), 0.04, 0.032, LEDER))
    return C


def koerper(R, P):
    """Kapseln (Anfang, Ende, zwei Halbmesser, Farbe) und die rechte Hand"""
    g = Lage(R, P)
    C, hand = arme(R, P, g)
    return rumpf(g) + C + beine(R, P, g), hand[1]
