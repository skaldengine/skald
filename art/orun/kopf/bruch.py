"""Zersprungene Form: Scherben, Goldnähte, offene Sprünge"""

import numba as nb
import numpy as np

from held_form import fb
from sdf import F


@nb.njit(parallel=True, fastmath=True)
def _risse(P, C, weg, amp, f):
    """je Punkt: Abstand zur nächsten Bruchkante, Nummer der Scherbe, Nummer der Nachbarin, Lage zu den
    fehlenden Scherben (>0 = fehlt)"""
    n = len(P)
    E = np.empty(n, np.float32)
    I = np.empty(n, np.int32)
    J = np.empty(n, np.int32)
    G = np.empty(n, np.float32)
    for i in nb.prange(n):
        x, y, z = P[i, 0], P[i, 1], P[i, 2]
        x += amp * fb(x * f, y * f, z * f, 3, 0.55)
        y += amp * fb(x * f + 9.1, y * f, z * f + 3.3, 3, 0.55)
        z += amp * fb(x * f, y * f + 5.7, z * f + 1.9, 3, 0.55)
        b = 1e9
        k = 0
        a0 = 1e9
        a1 = 1e9
        k0 = 0
        k1 = 0
        for c in range(len(C)):
            d = (x - C[c, 0]) ** 2 + (y - C[c, 1]) ** 2 + (z - C[c, 2]) ** 2
            if d < b:
                b = d
                k = c
            if weg[c]:
                if d < a1:
                    a1 = d
                    k1 = c
            elif d < a0:
                a0 = d
                k0 = c
        e = 1e9
        j = k
        for c in range(len(C)):
            if c == k:
                continue
            ux = C[c, 0] - C[k, 0]
            uy = C[c, 1] - C[k, 1]
            uz = C[c, 2] - C[k, 2]
            l = np.sqrt(ux * ux + uy * uy + uz * uz) + 1e-9
            g = (
                -(
                    (x - (C[c, 0] + C[k, 0]) / 2) * ux
                    + (y - (C[c, 1] + C[k, 1]) / 2) * uy
                    + (z - (C[c, 2] + C[k, 2]) / 2) * uz
                )
                / l
            )
            if g < e:
                e = g
                j = c
        E[i] = e
        I[i] = k
        J[i] = j
        if a1 > 1e8:
            G[i] = -1.0
        else:
            l = np.sqrt((C[k0, 0] - C[k1, 0]) ** 2 + (C[k0, 1] - C[k1, 1]) ** 2 + (C[k0, 2] - C[k1, 2]) ** 2)
            G[i] = (a0 - a1) / (2 * l)
    return E, I, J, G


class Bruch:
    """Form mit Sprüngen: manche mit Gold gefüllt (Marke gold), manche offen, einzelne Scherben fehlen. Jede Scherbe
    sitzt ein wenig anders"""

    def __init__(
        s, S, C, weg=None, gold=0.62, wulst=0.0006, breit=0.00085, amp=0.012, f=26.0, marke=7, versatz=0.0004, seed=3
    ):
        s.S = S
        s.C = np.asarray(C, np.float64)
        s.weg = np.zeros(len(C), np.bool_) if weg is None else np.asarray(weg, np.bool_)
        s.gold = gold
        s.w = wulst
        s.b = breit
        s.amp = amp
        s.f = f
        s.m = marke
        g = np.random.RandomState(seed)
        s.v = (g.normal(0, versatz, len(C))).astype(F)
        s.h = g.rand(len(C), len(C))
        s.h = (s.h + s.h.T) % 1

    def _r(s, p):
        return _risse(np.asarray(p, np.float64), s.C, s.weg, s.amp, s.f)

    def __call__(s, p):
        p = np.asarray(p, F)
        d = s.S(p)
        n = np.nonzero(np.abs(d) < 0.02)[0]
        if len(n):
            E, I, J, G = s._r(p[n])
            g = s.h[I, J] < s.gold
            e = np.exp(-((E / s.b) ** 2)).astype(F)
            q = d[n] + s.v[I] * (1 - e)
            q = np.where(g, q - s.w * e, q + s.w * 1.6 * np.exp(-((E / (s.b * 0.6)) ** 2)))
            d[n] = np.maximum(q, G) if s.weg.any() else q
        return d

    def marke(s, p):
        m = s.S.marke(p)
        E, I, J, G = s._r(p)
        return np.where((E < s.b * 1.5) & (s.h[I, J] < s.gold) & ((m == 0) | (m == 3)) & (G < -0.0006), s.m, m)

    def glimmen(s, p):
        return np.exp(-((s._r(p)[0] / (s.b * 0.80)) ** 2)).astype(F)
