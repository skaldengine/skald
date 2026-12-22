"""Bart und Haar"""

import numpy as np

from sdf import V, st
from ..grund import bart_f, baue, dreh, haar_f, setzen, vorlage, zusammen
from .straehnen import bahn_w, straehnen, wirr


@baue
def bart(z):
    g = np.random.RandomState(23)
    n = 44
    k = 20
    u = np.sort(g.rand(n))
    tief = g.rand(n)
    L = (
        (0.55 + 0.45 * np.sin(np.pi * np.clip(u, 0.02, 0.98)))
        * g.uniform(0.62, 1.05, n)
        * (np.where(u > 0.62, 0.62, 0.34) * g.uniform(0.8, 1.25, n) if z else 1.0)
    )
    t = np.linspace(0, 1, k)
    W = np.stack([bart_f(u[i] + 0.05 * np.sin(t * g.uniform(5, 10) + g.uniform(0, 6)) * t, t * L[i]) for i in range(n)])
    W[..., 2] += (tief * 0.052 - 0.012)[:, None] * (1 - 0.2 * t)
    W += wirr(n, k, t, 3.6, 0.020, 2)
    w = bahn_w("bart", bart_f)
    out = straehnen(W, 0.0062 + 0.0058 * g.rand(n), 115, 4, w, "o_bart")
    for i in np.linspace(4, n - 5, 7).astype(int):
        j = g.randint(7, 13)
        out += setzen(
            vorlage("wirbel"), dreh(W[i, j + 1] - W[i, j - 1], V(0, 0, -1)), W[i, j], 0.72, w
        )  # Wirbel in einzelnen Strähnen
    return zusammen(out)


@baue
def haar(z):
    g = np.random.RandomState(29)
    n = 58
    k = 22
    u = np.sort(np.r_[g.rand(n - 12), g.uniform(-0.10, 0.06, 6), g.uniform(0.94, 1.10, 6)])
    L = g.uniform(0.52, 1.02, n) * (0.85 + 0.15 * np.sin(np.pi * np.clip(u, 0, 1)))
    t = np.linspace(0, 1, k)
    W = np.stack([haar_f(u[i] + 0.04 * np.sin(t * g.uniform(4, 9) + g.uniform(0, 6)) * t, t * L[i]) for i in range(n)])
    W[..., 2] -= (g.rand(n) * 0.030)[:, None]
    W += wirr(n, k, t, 3.2, 0.022, 12)
    s = np.abs(u - 0.5) > 0.44
    W[s, :, 2] -= 0.10 * st(0, 0.5, t) * (1 - 0.2 * t)
    return straehnen(
        W, 0.0075 + 0.0065 * g.rand(n), 92, 6, bahn_w("haar", haar_f), "o_haar"
    )  # Seitensträhnen fallen nach vorn
