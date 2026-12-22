"""Offene linke Hand"""

import numpy as np

from held_form import Form
from sdf import V
from ..form import R, o_
from ..kopf import Umbau
from .arm import _arm, _handruecken
from .haut import Ph, haut, nagel


def hand_l():
    """Offene linke Hand (rechts gebaut, wird gespiegelt): Finger lang, leicht gekrallt, Nägel wie Dornen"""
    S = Form(False)
    _arm(S)
    FZ = _handruecken(S, True)
    S.auf()
    for i, z in enumerate(FZ):
        s = (0.95, 1.06, 1.02, 0.84)[i]
        r = 0.0074 * s
        w = np.radians(np.array([(14, 34, 52), (9, 34, 56), (12, 40, 62), (18, 46, 66)][i]))
        L = np.array([0.047, 0.033, 0.025]) * s * 1.12
        q = np.array([0.0815, 0.0115])
        Q = [np.array(Ph(*q, z))]
        sp = (-0.15, -0.03, 0.07, 0.20)[i]
        for a, l in zip(np.cumsum(np.r_[w[0], np.diff(w)]), L):
            q = q + l * np.array([np.cos(a), -np.sin(a)])
            Q.append(np.array(Ph(q[0], q[1], z + sp * (q[0] - 0.08))))
        S.kurve(Q, [r * 1.12, r * 1.0, r * 0.90, r * 0.74], 0.0006, glatt=False)
        for q, f in zip(Q[1:3], (1.17, 1.10)):
            S.ell(q, (r * f,) * 3, 0.005)
        nagel(S, Q[2], Q[3], o_ * 0.8 + R.d * 0.6, r * 0.80, 0.032 * s, kr=0.30)
    S.zu(0.0045)
    T = [Ph(0.006, -0.004, -0.024), Ph(0.036, -0.014, -0.052), Ph(0.066, -0.026, -0.068), Ph(0.090, -0.037, -0.074)]
    S.kurve(T, [0.0125, 0.0098, 0.0088, 0.0068], 0.009, glatt=False)
    S.ell(T[1], (0.0112,) * 3, 0.005)
    S.ell(T[2], (0.0102,) * 3, 0.004)
    nagel(S, T[2], T[3], o_ * 0.5 - V(0, 0, 1), 0.0066, 0.026, kr=0.25)
    return Umbau(S, haut(9))
