"""Glühende Sprünge in Haut oder Blech"""

import numpy as np

from held_form import nz, zellen
from sdf import F, st


class Riss:
    """Glühende Sprünge in Haut oder Blech: feines Netz aus Bruchlinien, zum Ort M hin dichter. Marke 4"""

    def __init__(s, S, M, weit, seed=0, f=17.0, breit=0.05, tief=0.0022, haut=(0,), m=4):
        s.S = S
        s.M = np.atleast_2d(M)
        s.w = weit
        s.seed = seed
        s.f = f
        s.b = breit
        s.t = tief
        s.h = haut
        s.m = m

    def k(s, p):
        q = p + 0.012 * np.stack([nz(p, 22, 3, s=s.seed + a) for a in range(3)], 1)
        a, b, c = zellen(q, s.f, s.seed)
        d = np.min([np.linalg.norm(p - m, axis=1) for m in s.M], 0)
        nah = np.exp(-((d / s.w) ** 2))
        br = s.b * (0.35 + 1.1 * nah)
        v = st(0.62, 0.30, d / s.w - 0.5 * nz(p, 9, 2, s=s.seed + 7) - 0.25)
        return st(br, br * 0.25, b - a + 0.9 * (1 - v))

    def __call__(s, p):
        p = np.asarray(p, F)
        d = s.S(p)
        n = np.nonzero(np.abs(d) < 0.01)[0]
        if len(n):
            d[n] += s.t * s.k(p[n]) * np.isin(s.S.marke(p[n]), s.h)
        return d

    def marke(s, p):
        m = s.S.marke(p)
        return np.where(np.isin(m, s.h) & (s.k(np.asarray(p, F)) > 0.12), s.m, m)

    def glimmen(s, p):
        return st(0.10, 0.85, s.k(np.asarray(p, F)))
