"""Netze aus Formen: ausdünnen, säubern, Normalen und Wölbung"""

import os
import sys

import numpy as np

from orte import ROOT
from sdf import F, ln, mesh


def duenner(f, P, N, T, ziel):
    """Netz auf `ziel` Dreiecke ausdünnen, flache Stellen zuerst; Normalen kommen neu aus der Form"""
    sys.path.append(os.path.join(ROOT, "cache", "pylib"))
    import fast_simplification as fs

    if len(T) <= ziel:
        return P, N, T
    m = P.mean(0)
    p, t = fs.simplify(((P - m) * 1000).astype(F), T.astype(np.int32), target_count=int(ziel), agg=7)
    p = p / 1000 + m
    t = t.astype(np.uint32)
    from sdf import grad

    g = grad(f, p.astype(F), 0.00035)
    g /= ln(g)[:, None].clip(1e-9)
    G = normalen(p, t)
    q = (g * G).sum(1) < 0.55
    g[q] = G[q]
    return p.astype(F), g.astype(F), t


def normalen(P, T):
    a = P[T[:, 0]]
    f = np.cross(P[T[:, 1]] - a, P[T[:, 2]] - a)
    n = np.zeros((len(P), 3))
    for k in range(3):
        for x in range(3):
            n[:, x] += np.bincount(T[:, k], f[:, x], len(P))
    return (n / np.linalg.norm(n, axis=1)[:, None].clip(1e-15)).astype(F)


def woelbung(P, N, T, it=4):
    """Krümmung je Ecke in 1/m: positiv = Kante nach außen, negativ = Kehle; it glättet"""
    e = np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]
    d = P[e[:, 1]] - P[e[:, 0]]
    c = -(d * N[e[:, 0]]).sum(1) / (d * d).sum(1).clip(1e-12) * 2
    d2 = -d
    c2 = -(d2 * N[e[:, 1]]).sum(1) / (d * d).sum(1).clip(1e-12) * 2
    i = np.r_[e[:, 0], e[:, 1]]
    w = np.bincount(i, minlength=len(P)).clip(1)
    k = np.bincount(i, np.r_[c, c2], len(P)) / w
    for _ in range(it):
        k = 0.4 * k + 0.6 * (np.bincount(e[:, 0], k[e[:, 1]], len(P)) + np.bincount(e[:, 1], k[e[:, 0]], len(P))) / w
    return k.astype(F)


def saeubern(P, N, T, teil=0.002):
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    n = len(P)
    c = connected_components(
        coo_matrix((np.ones(len(T) * 2, np.int8), (np.r_[T[:, 0], T[:, 1]], np.r_[T[:, 1], T[:, 2]])), (n, n)), False
    )[1]
    k = np.bincount(c[T[:, 0]])
    T = T[k[c[T[:, 0]]] >= teil * len(T)]
    i, j = np.unique(T, return_inverse=True)
    return P[i], N[i], j.reshape(-1, 3).astype(np.uint32)


def netz(f, lo, hi, h, teil=0.002):
    P, N, T = saeubern(*mesh(f, lo, hi, h), teil)
    G = normalen(P, T)
    m = (N * G).sum(1) < 0.6
    N[m] = G[m]
    return P, N, T
