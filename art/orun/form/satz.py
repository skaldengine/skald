"""Bauen in Zentimetern in einem gedrehten eigenen Rahmen"""

import numpy as np

from sdf import F


class Satz:
    """Bauen in Zentimetern in einem gedrehten eigenen Rahmen: x rechts, y oben, f nach vorn. sc skaliert"""

    def __init__(s, S, M, D=None, sc=1.0):
        s.S = S
        s.M = np.asarray(M, float)
        s.D = np.eye(3) if D is None else np.asarray(D, float)
        s.sc = sc
        s.basis = None

    def P(s, *q):
        q = np.asarray(q, float).reshape(-1, 3) * [0.01, 0.01, -0.01] * s.sc
        r = s.M + q @ s.D.T
        return r if len(r) > 1 else r[0]

    def E(s, x, y, f, a, b, d, k=0.0, R=None, **kw):
        s.S.ell(s.P((x, y, f)), np.array([a, b, d]) * s.sc / 100, k * s.sc / 100, s.D if R is None else s.D @ R, **kw)

    def K(s, p, r, k=0.0, **kw):
        s.S.kurve(np.array([s.P(q) for q in p]), np.asarray(r, float) * s.sc / 100, k * s.sc / 100, **kw)

    def Q(s, x, y, f, a, b, d, r=0.0, k=0.0, R=None, **kw):
        s.S.quader(
            s.P((x, y, f)),
            np.array([a, b, d]) * s.sc / 100,
            r * s.sc / 100,
            k * s.sc / 100,
            s.D if R is None else s.D @ R,
            **kw,
        )

    def haft(s, p, heb=0.0, z=(0, 0, 0), glatt=0):
        """Punkte strahlenförmig von außen auf die bisherige Fläche legen und um heb anheben"""
        p = np.asarray(p, float)
        z = np.asarray(z, float)
        d = p - z
        d /= np.linalg.norm(d, axis=1)[:, None]
        o = z + d * 30
        W = np.array([s.P(q) for q in o])
        R_ = (d * [1, 1, -1]) @ s.D.T
        r = (s.basis or s.S).treffer(W.astype(F), (-R_).astype(F), 0.4 * s.sc)
        t = np.linalg.norm(r - s.P(z), axis=1) * 100 / s.sc
        for _ in range(glatt):
            t = np.r_[t[:1], (t[:-2] + 2 * t[1:-1] + t[2:]) / 4, t[-1:]]
        return z + d * (t + np.broadcast_to(np.asarray(heb, float), len(p)))[:, None]
