"""Strähnen und Zufallspunkte auf einem Netz"""

import numpy as np

from sdf import F, V, ln


def haare(p, d, n_, L, W, seed, k=5, fall=0.5, kraus=0.16, bueschel=None, spitze=0.12):
    """Strähnen: jede folgt zur Spitze hin der Mitte ihres Büschels, dünn auslaufend. Liefert
    Punkte (n, k+1, 3) und Dicken"""
    g = np.random.RandomState(seed)
    n = len(p)
    t = np.linspace(0, 1, k + 1)
    L = L * g.uniform(0.55, 1.2, n)
    d = d / ln(d)[:, None]
    s = np.cross(d, n_)
    s /= ln(s)[:, None].clip(1e-6)
    sd = g.normal(0, kraus, n)
    weg = (
        p[:, None]
        + d[:, None] * (L[:, None] * t)[..., None]
        + s[:, None] * (L[:, None] * sd[:, None] * t**1.7)[..., None]
        + V(0, -1, 0) * (L[:, None] * t**2 * fall * g.uniform(0.5, 1.4, (n, 1)))[..., None]
        - n_[:, None] * 0.0012 * (t < 0.01)[None, :, None]
    )
    if bueschel:
        from scipy.spatial import cKDTree

        m = max(n // bueschel, 1)
        z = g.choice(n, m, replace=False)
        i = z[cKDTree(p[z]).query(p)[1]]
        f = (t**1.3)[None, :, None] * g.uniform(0.35, 0.82, (n, 1, 1))
        weg = weg * (1 - f) + weg[i] * f
    weg = weg + g.normal(0, 0.0022, (n, 1, 3)) * t[None, :, None]
    return weg, W * g.uniform(0.6, 1.3, n)[:, None] * (1 - t**2.2 * (1 - spitze))[None]


def zonen(P, N, T, n, seed, keep=None):
    """Zufallspunkte auf einem Netz, nach Fläche und keep(Punkte) verteilt"""
    r = np.random.RandomState(seed)
    a, b, c = P[T[:, 0]], P[T[:, 1]], P[T[:, 2]]
    w = ln(np.cross(b - a, c - a)).astype(np.float64) * (1.0 if keep is None else np.maximum(keep((a + b + c) / 3), 0))
    i = r.choice(len(T), n, p=w / w.sum())
    u, v = r.rand(2, n)
    m = u + v > 1
    u[m], v[m] = 1 - u[m], 1 - v[m]
    q = lambda A: A[T[i, 0]] * (1 - u - v)[:, None] + A[T[i, 1]] * u[:, None] + A[T[i, 2]] * v[:, None]
    k = q(N)
    return q(P).astype(F), (k / ln(k)[:, None].clip(1e-9)).astype(F)
