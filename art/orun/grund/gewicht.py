"""Gewichte für Kopf und Rock"""

import numpy as np
from scipy.spatial import cKDTree

from sdf import F, st
from ..form import R
from ..werk import fest
from .knochen import ROCK, SC, SR

KOPF = lambda P: fest(P, head=1.0)


def rock_uv(u, v):
    """Rock: je Ecke drei Stoffknochen und das Schienbein ihrer Seite, das den Rock bei weitem Stand
    mitnimmt; oben fest an der Hüfte"""
    v = np.clip(v, 0, 1)
    a = (u % 1) * SC
    a0 = np.floor(a).astype(int)
    fa = a - a0
    b = np.clip(v / ROCK * SR - 0.5, 0, SR - 1)
    b0 = np.minimum(np.floor(b).astype(int), SR - 1)
    fb = b - b0
    b1 = np.minimum(b0 + 1, SR - 1)
    c0, c1 = a0 % SC, (a0 + 1) % SC
    g = R.i["skirt_0_0"]
    K = lambda c, r: g + c * SR + r
    t = fa + fb < 1
    J = np.stack([np.where(t, K(c0, b0), K(c1, b1)), K(c1, b0), K(c0, b1)], 1)
    W = np.stack([np.where(t, 1 - fa - fb, fa + fb - 1), np.where(t, fa, 1 - fb), np.where(t, fb, 1 - fa)], 1)
    s_ = np.sin(u * 2 * np.pi)
    k = 0.74 * st(0.20, 0.46, v) * st(0.06, 0.62, np.abs(s_))
    h = st(0.03, 0.20, v)
    J4 = np.where(v < 0.22, R.i["hips"], np.where(s_ > 0, R.i["shin_r"], R.i["shin_l"]))
    w4 = np.where(v < 0.22, 1 - h, k)
    return np.c_[J, J4].astype(np.uint8), np.c_[W * (1 - w4)[:, None], w4].astype(F)


def rock_w(P):
    P = np.atleast_2d(P)
    th = np.arctan2(P[:, 0], -(P[:, 2] - 0.015))
    return rock_uv((th / (2 * np.pi)) % 1, (1.035 - P[:, 1]) / 1.0)


def nah(P, w):
    b = cKDTree(P)
    return lambda p: (lambda i: (w[0][i], w[1][i]))(b.query(p)[1])
