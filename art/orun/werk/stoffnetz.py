"""Feine Netze aus simuliertem Stoff und Fransen an ihren Kanten"""

import numpy as np

from held_form import normalen, nz
from sdf import F, V, ln
from .schnur import schnuere


def rand_glatt(P, T, X=(), fest=None, n=5):
    """Offene Kanten entlang des Randes glätten, damit Risse nicht den Gitterstufen folgen. X: weitere Werte je Ecke"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    _, i, c = np.unique(e[:, 0].astype(np.int64) * len(P) + e[:, 1], return_index=True, return_counts=True)
    e = e[i[c == 1]]
    if fest is not None:
        e = e[~(fest[e[:, 0]] & fest[e[:, 1]])]
    g = np.bincount(e.ravel(), minlength=len(P))
    r = g > 0
    r = r if fest is None else r & ~fest
    A = np.c_[P, np.stack(X, 1)].astype(float) if len(X) else P.astype(float)
    for _ in range(n):
        s = np.zeros_like(A)
        np.add.at(s, e[:, 0], A[e[:, 1]])
        np.add.at(s, e[:, 1], A[e[:, 0]])
        A[r] = A[r] * 0.45 + 0.55 * s[r] / g[r][:, None]
    A = A.astype(F)
    return (A[:, :3],) + tuple(A[:, 3 + k] for k in range(len(X)))


FEIN = 0.90
FRANS = 0.68  # Sparregler: Maschenweite der Stoffe, Dichte der Fransen


def stoffnetz(q, fein, zu, uvm, mat, w, dicke=0.0, hem=None, A=None, maske=None):
    """Simuliertes Gitter fein unterteilen (glatte Kurven), Ausschnitte entfernen, feine Knitter zugeben"""
    from scipy.ndimage import map_coordinates

    n, m = q.shape[:2]
    fein = fein * FEIN
    nu, nv = int(n * fein), int(m * fein)
    u = np.linspace(0, n if zu else n - 1, nu + 1 if zu else nu)
    v = np.linspace(0, m - 1, nv)
    U, Vv = np.meshgrid(u, v, indexing="ij")
    Q = np.pad(q, ((6, 6), (0, 0), (0, 0)), "wrap") if zu else q
    P = np.stack(
        [map_coordinates(Q[..., k], [U + (6 if zu else 0), Vv], order=3, mode="nearest") for k in range(3)], -1
    )
    nu = P.shape[0]
    P = P.reshape(-1, 3).astype(F)
    i = np.arange((nu - 1) * nv).reshape(nu - 1, nv)[:, :-1].ravel()
    T = np.r_[np.stack([i, i + nv, i + nv + 1], 1), np.stack([i, i + nv + 1, i + 1], 1)]
    uu = (U / (n if zu else n - 1)).ravel().astype(F)
    vv = (Vv / (m - 1)).ravel().astype(F)
    N = normalen(P, T)
    if zu:
        a, b = np.arange(nv), np.arange(nv) + (nu - 1) * nv
        N[a] = N[b] = (N[a] + N[b]) / 2
    if maske is not None:
        k = maske(uu, vv, P)
        T = T[k[T].min(1) > 0]
    P = (
        P
        + N
        * (
            0.0007 * nz(np.stack([uu * uvm[0], vv * uvm[1], 0 * uu], 1), 55, 3, s=2)
            + 0.0010 * nz(np.stack([uu * uvm[0], vv * uvm[1], 0 * uu], 1), 17, 2, s=5)
        )[:, None]
    )
    i, j = np.unique(T, return_inverse=True)
    T = j.reshape(-1, 3).astype(np.uint32)
    P, uu, vv = P[i], uu[i], vv[i]
    P, uu, vv = rand_glatt(P, T, (uu, vv), (uu < 1e-5) | (uu > 1 - 1e-5) if zu else None)
    N = normalen(P, T)
    N = N / np.linalg.norm(N, axis=1)[:, None].clip(1e-9)
    return P, N, T, uu, vv


def aussen(P, N, T, mitte):
    """Wicklung so drehen, dass die Normalen von der Körpermitte weg zeigen"""
    return (P, N, T) if (N * (P - mitte)).sum() > 0 else (P, -N, T[:, ::-1])


def fransen(P, T, u, v, w, mat, seed, L, wo, dicht=700):
    """Ausgefranste Fäden an der offenen Kante"""
    e = np.sort(np.r_[T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]], 1)
    k, i, c_ = np.unique(e[:, 0].astype(np.int64) * len(P) + e[:, 1], return_index=True, return_counts=True)
    e = e[i[c_ == 1]]
    e = e[wo(v[e].min(1))]
    g = np.random.RandomState(seed)
    l = ln(P[e[:, 0]] - P[e[:, 1]])
    n = int(l.sum() * dicht * FRANS)
    i = g.choice(len(e), n, p=(l / l.sum()).astype(np.float64) / (l / l.sum()).astype(np.float64).sum())
    a = g.rand(n)[:, None]
    p = P[e[i, 0]] * (1 - a) + P[e[i, 1]] * a
    t = np.linspace(0, 1, 4)
    d = g.normal(0, 0.55, (n, 3)) + V(0, -1, 0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    b = g.normal(0, 0.75, (n, 3))
    ll = L * g.uniform(0.15, 1, n) ** 1.6
    weg = (
        p[:, None]
        - d[:, None] * 0.002
        + (d[:, None] * t[None, :, None] + b[:, None] * (t[None, :, None] ** 2)) * ll[:, None, None]
    )
    J, W = w(p.astype(F))
    return [schnuere(weg, np.linspace(0.00055, 0.00022, 4), (J, W), up=(0.3, 0.1, 0.95), seiten=2, mat=mat, seed=seed)]
