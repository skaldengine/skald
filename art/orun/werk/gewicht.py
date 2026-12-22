"""Gewichte und fertige Teile, linke Seite aus der rechten"""

import numpy as np

import skraw
from sdf import F, V
from ..form import R


def fest(P, **k):
    """feste Mischung: fest(P, clav_r=.4, arm_r=.6)"""
    J = np.zeros((len(P), 4), np.uint8)
    W = np.zeros((len(P), 4), F)
    for i, (n, w) in enumerate(k.items()):
        J[:, i] = R.i[n]
        W[:, i] = w
    return J, W


def starr(c, n, namen, k=0.05):
    J, W = R.weights(np.atleast_2d(c).astype(F), namen, k)
    return np.repeat(J, n, 0), np.repeat(W, n, 0)  # je Platte (Mitte c) ein Satz für n Ecken


def glatt_w(namen, k):
    return lambda P: R.weights(P, namen, k)


def teil(mat, P, N, T, w, uv=None, B=None, A=None, G=None):
    C = np.zeros((len(P), 4), F)
    C[:, 0] = 1
    C[:, 1] = 0 if G is None else G
    C[:, 2] = 0.5 if B is None else B
    C[:, 3] = 0 if A is None else A
    J, W = w(P) if callable(w) else w
    return skraw.Part(mat, P, N, T, uv, C, J, W)


def spiegel(p):
    """linke Seite aus der rechten"""
    q = skraw.Part(
        p.mat,
        p.pos * V(-1, 1, 1),
        p.nrm * V(-1, 1, 1),
        p.tris[:, ::-1],
        p.uv.copy(),
        p.col.copy(),
        None,
        p.weights.copy(),
    )
    m = np.arange(256)
    for n, i in R.i.items():
        if n.endswith("_r"):
            m[i] = R.i[n[:-2] + "_l"]
    q.joints = m[p.joints].astype(np.uint8)
    return q


def beide(L):
    L = L if isinstance(L, list) else [L]
    return L + [spiegel(p) for p in L]
