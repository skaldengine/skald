"""Strahlen gegen ein Netz und die Verdeckung daraus"""

import numpy as np

from sdf import F, V, ln


class Strahl:
    def __init__(s, P, T):
        from embreex import rtcore_scene as rs
        from embreex.mesh_construction import TriangleMesh

        s.sc = rs.EmbreeScene()
        s.P = np.asarray(P, F)
        s.T = np.asarray(T, np.int64)
        s.m = TriangleMesh(s.sc, s.P[s.T])

    def treffer(s, o, d, weit=1e6):
        """Entfernung (weit = nichts) und Dreieck"""
        r = s.sc.run(np.asarray(o, F), np.asarray(d, F), dists=np.full(len(o), weit, F), query="INTERSECT", output=1)
        return r["tfar"], r["primID"], np.stack([1 - r["u"] - r["v"], r["u"], r["v"]], 1)

    def zu(s, o, d, weit):
        return (
            s.sc.run(np.asarray(o, F), np.asarray(d, F), dists=np.full(len(o), weit, F), query="OCCLUDED") >= 0
            if False
            else s.sc.run(np.asarray(o, F), np.asarray(d, F), dists=np.full(len(o), weit, F), query="INTERSECT") >= 0
        )


def kugel(n, seed=0):
    """gleichmäßige Richtungen auf der Halbkugel, kosinusgewichtet (x, y, z=oben)"""
    i = np.arange(n) + 0.5
    r = np.sqrt(i / n)
    a = i * 2.399963 + seed
    return np.stack([r * np.cos(a), r * np.sin(a), np.sqrt(1 - r * r)], 1).astype(F)


def rahmen(N):
    a = np.where(np.abs(N[:, 1:2]) < 0.9, V(0, 1, 0), V(1, 0, 0))
    t = np.cross(a, N)
    t /= ln(t)[:, None].clip(1e-9)
    return t.astype(F), np.cross(N, t).astype(F)


def verdeckung(S, P, N, n=48, weit=0.08, eps=0.0004, seed=1):
    """Anteil freier Strahlen, nahe Treffer zählen voll, ferne kaum. Jede Ecke dreht ihr Muster anders"""
    r = np.random.RandomState(seed)
    out = np.zeros(len(P), F)
    K = kugel(n)
    m = 200000
    for a in range(0, len(P), m):
        p, q = P[a : a + m], N[a : a + m]
        t, b = rahmen(q)
        w = r.uniform(0, 2 * np.pi, len(p))
        c, s = np.cos(w).astype(F), np.sin(w).astype(F)
        acc = np.zeros(len(p), F)
        for k in K:
            d = t * (k[0] * c - k[1] * s)[:, None] + b * (k[0] * s + k[1] * c)[:, None] + q * k[2]
            f = S.treffer(p + q * eps, d, weit)[0]
            acc += np.where(f < weit, (f / weit).clip(0, 1) ** 0.7, 1)
        out[a : a + m] = acc / n
    return out
