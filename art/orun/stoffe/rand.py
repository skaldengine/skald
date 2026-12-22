"""Säume, Löcher und die Verteilung eines Stoffs auf Werkstoffe"""

import numpy as np
from scipy.spatial import cKDTree

from held_form import nz
from sdf import st
from ..werk import teil


def saum(z, k1, k2, seed, f=17):
    return lambda u, v: (
        v
        < (k2 if z else k1)
        + (0.13 if z else 0.045) * nz(np.stack([u * f + seed, 0 * u, 0 * u], 1), 1, 5, 0.62, seed)
        - (0.64 if z else 0.20)
        * np.clip(nz(np.stack([u * f * 3.1, v * 1.2 + seed, 0 * u], 1), 1, 3, 0.6, seed + 1) - 0.12, 0, 1)
        * v
    )


def loecher(u, v, dicht, seed):
    return nz(np.stack([u * 9, v * 7, 0 * u + seed], 1), 1, 4, 0.55, seed) < dicht


def rand_ab(P, T):
    """Abstand jeder Ecke zum offenen Rand des Netzes"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    k, i, c = np.unique(e[:, 0].astype(np.int64) * len(P) + e[:, 1], return_index=True, return_counts=True)
    r = np.unique(e[i[c == 1]])
    return cKDTree(P[r]).query(P)[0] if len(r) else np.full(len(P), 1.0)


def stoffe(P, N, T, w, u, v, z, seed, teile, nass=0.70, oben=0.10):
    """Netz auf Werkstoffe verteilen: teile = [(Werkstoff, Maske je Dreieck, uv)]. A = verrotteter
    oder verkohlter Rand; z: die letzten Millimeter glimmen"""
    d = rand_ab(P, T)
    a = np.clip(st(nass, 1.04, v + 0.20 * nz(P, 8, 5, s=seed)), 0, 1) * 0.9
    d = np.where(v > oben, d, 1.0)
    if z:
        a = np.maximum(
            np.maximum(a * 0.5, 0.95 * st(0.17, 0.0, d + 0.075 * nz(P, 13, 5, 0.6, s=seed))),
            0.8 * st(0.10, 0.55, nz(P, 6, 6, 0.62, s=seed + 5)) * st(0.05, 0.4, v),
        )
    else:
        a = np.maximum(a, 0.55 * st(0.020, 0.0, d))
    if teile[0][0] == "o_banner":
        a = np.maximum(a, 0.62 * st(-0.05, 0.5, nz(P, 9, 6, 0.62, s=seed + 8)))
    b = 0.5 + 0.38 * nz(P, 7, 4, s=seed + 1)
    out = []
    glut = np.exp(-((d / 0.0040) ** 2)) * st(-0.05, 0.40, nz(P, 16, 4, 0.6, s=seed + 2)) if z else 0 * d
    gl = glut[T].max(1) > 0.04
    for m, k, U in teile + ([("o_glutrand", None, teile[0][2])] if z else []):
        t = gl if k is None else k & ~gl
        if not t.any():
            continue
        i, j = np.unique(T[t], return_inverse=True)
        out.append(
            teil(
                m,
                P[i] - N[i] * (2e-5 * len(out)),
                N[i],
                j.reshape(-1, 3).astype(np.uint32),
                (w[0][i], w[1][i]),
                U[i],
                glut[i] if m == "o_glutrand" else b[i],
                a[i],
            )
        )
    return out
