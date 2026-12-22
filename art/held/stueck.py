"""Macht aus Punkten und Formen fertige Teile, spiegelt und trennt sie nach Werkstoff"""

import numpy as np

import skraw
from held_form import duenner, netz, nz, woelbung
from held_ruestung import R
from sdf import F, V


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


def trennen(S, P, N, T, mats, w, uv=None, B=None):
    """Netz nach Marken auf Werkstoffe verteilen (um Hundertstelmillimeter versetzt: gemeinsame Ecken dürfte der Packer
    nie vereinfachen, das Strahlennetz bliebe riesig); Kanten außen heller (B), Mulden bekommen Belag (A)"""
    m = S.marke(P)
    k = woelbung(P, N, T, 3)
    M = m[T]
    t = np.where(M[:, 1] == M[:, 2], M[:, 1], M[:, 0])
    out = []
    b = np.clip(0.46 + 0.20 * nz(P, 11, 3, s=4) + 0.0011 * np.clip(k - 70, 0, 400), 0, 1)
    a = np.clip(-0.0040 * (k + 45), 0, 1)
    J, W = w(P) if callable(w) else w
    U = None if uv is None else uv(P)
    for g in np.unique([mats.get(int(x), mats[0]) for x in np.unique(t)]):
        q = T[np.isin(t, [x for x in np.unique(t) if mats.get(int(x), mats[0]) == g])]
        i, j = np.unique(q, return_inverse=True)
        out.append(
            teil(
                g,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                (J[i], W[i]),
                None if U is None else U[i],
                b[i],
                a[i],
            )
        )
    return out


def gussteil(S, kasten, h, ziel, mats, w, uv=None):
    P, N, T = netz(S, *kasten, h)
    P, N, T = duenner(S, P, N, T, ziel)
    return trennen(S, P, N, T, mats, w, uv)
