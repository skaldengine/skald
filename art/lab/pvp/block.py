import os

import numpy as np

import human  # noqa: F401
import skraw
from places import ROOT

OUT = os.path.join(ROOT, "tests", "lab", "models")
F = np.float32
UPPER = np.array([3.0, 4.0])
CORNER = np.array([[x, y, z] for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)], float)


def _casing():
    n = np.zeros((24, 3))
    for i, e in enumerate(CORNER):
        for a in range(3):
            n[i * 3 + a, a] = e[a]
    nr = lambda e, a: int((e[0] > 0) * 4 + (e[1] > 0) * 2 + (e[2] > 0)) * 3 + a
    q = []
    for a in range(3):
        b, c = (a + 1) % 3, (a + 2) % 3
        for s in (-1, 1):
            v = []
            for u, w in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                e = [0, 0, 0]
                e[a], e[b], e[c] = s, u, w
                v.append(nr(e, a))
            q.append(v if s > 0 else v[::-1])
        for u in (-1, 1):
            for w in (-1, 1):
                e0, e1 = [0, 0, 0], [0, 0, 0]
                e0[a], e0[b], e0[c] = -1, u, w
                e1[a], e1[b], e1[c] = 1, u, w
                v = [nr(e0, b), nr(e1, b), nr(e1, c), nr(e0, c)]
                q.append(v if u * w < 0 else v[::-1])
    t = [[a, b, c] for a, b, c, d in q] + [[a, c, d] for a, b, c, d in q]
    for i, e in enumerate(CORNER):
        v = [i * 3, i * 3 + 1, i * 3 + 2]
        t.append(v if e.prod() > 0 else v[::-1])
    t = np.array(t)
    p = np.repeat(CORNER, 3, 0) + n * 0.1
    m = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    wrong = (m * p[t].mean(1)).sum(1) < 0
    t[wrong] = t[wrong][:, ::-1]
    return n, t


KN, KT = _casing()


class Build:
    def __init__(s):
        s.t = {}
        s.f = {}

    def mesh(s, textile, p, n, t, col=None, uv=None):
        p = np.asarray(p, float)
        if col is None:
            col = np.tile(np.array([1, 0, 0.45, 0], F), (len(p), 1))
        if uv is None:
            uv = np.tile(UPPER if textile == "pvp_brick" else np.zeros(2), (len(p), 1))
        s.t.setdefault(textile, []).append((p, np.asarray(n, float), np.asarray(t, int), col, uv))

    def casing(s, textile, lo, hi, bevel=0.008, R=None, about=None, var=0.45):
        lo, hi = np.asarray(lo, float), np.asarray(hi, float)
        c, h = (lo + hi) / 2, np.abs(hi - lo) / 2
        f = min(bevel, h.min() * 0.45)
        p = np.repeat(CORNER, 3, 0) * (h - f) + KN * f
        n = KN
        if R is not None:
            R = np.asarray(R, float)
            m = c if about is None else np.asarray(about, float)
            p = (p + c - m) @ R.T + m
            n = n @ R.T
        else:
            p = p + c
        col = np.tile(np.array([1, 0, var, 0], F), (24, 1))
        s.mesh(textile, p, n, KT, col)

    def beam(s, textile, a, b, wide, high, bevel=0.004, upper=(0, 1, 0), var=0.45):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = b - a
        l = np.linalg.norm(d)
        x = d / l
        o = np.asarray(upper, float)
        if abs(x @ o) > 0.95:
            o = np.array([1.0, 0, 0])
        z = np.cross(x, o)
        z /= np.linalg.norm(z)
        R = np.stack([x, np.cross(z, x), z], 1)
        m = (a + b) / 2
        s.casing(textile, m - [l / 2, high / 2, wide / 2], m + [l / 2, high / 2, wide / 2], bevel, R, var=var)

    def girder(s, textile, a, b, wide=0.2, high=0.3, thick=0.014, upper=(0, 1, 0)):
        a, b = np.asarray(a, float), np.asarray(b, float)
        x = (b - a) / np.linalg.norm(b - a)
        o = np.asarray(upper, float)
        o = o - x * (o @ x)
        o /= np.linalg.norm(o)
        for k in (-1, 1):
            v = o * k * (high / 2 - thick / 2)
            s.beam(textile, a + v, b + v, wide, thick, 0.003, o)
        s.beam(textile, a, b, thick * 0.8, high - thick * 2, 0.002, o)

    def pipe(s, textile, pts, r, sides=12, jingles=0):
        pts = np.asarray(pts, float)
        d = np.gradient(pts, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        o = np.array([0, 1.0, 0]) if abs(d[0][1]) < 0.9 else np.array([1.0, 0, 0])
        w = np.linspace(0, 2 * np.pi, sides + 1)[:-1]
        P, N = [], []
        for p, x in zip(pts, d):
            z = np.cross(x, o)
            z /= np.linalg.norm(z)
            o = np.cross(z, x)
            n = np.cos(w)[:, None] * o + np.sin(w)[:, None] * z
            P.append(p + n * r)
            N.append(n)
        i = np.arange(len(pts) - 1)[:, None] * sides + np.arange(sides)
        j = np.arange(len(pts) - 1)[:, None] * sides + (np.arange(sides) + 1) % sides
        q = np.stack([i, i + sides, j + sides, j], -1).reshape(-1, 4)
        t = np.concatenate([q[:, [0, 2, 1]], q[:, [0, 3, 2]]])
        s.mesh(textile, np.concatenate(P), np.concatenate(N), t)

    def grid(s, textile, o, u, v, n, cell, opened=(), colour=None, offset=None):
        o, u, v, n = (np.asarray(x, float) for x in (o, u, v, n))
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        a = {0.0, lu} | {x for r in opened for x in (r[0], r[2])}
        b = {0.0, lv} | {x for r in opened for x in (r[1], r[3])}

        def line(m, l):
            m = sorted(x for x in m if -1e-6 <= x <= l + 1e-6)
            out = [m[0]]
            for p, q in zip(m[:-1], m[1:]):
                k = max(1, int(np.ceil((q - p) / cell)))
                out += list(np.linspace(p, q, k + 1)[1:])
            return np.array(out)

        ga, gb = line(a, lu), line(b, lv)
        A, B = np.meshgrid(ga, gb, indexing="ij")
        P = o + A[..., None] * u / lu + B[..., None] * v / lv
        P = P.reshape(-1, 3)
        N = np.tile(n, (len(P), 1))
        if offset is not None:
            P = P + n * offset(P, A.ravel(), B.ravel())[:, None]
        k = len(gb)
        i = (np.arange(len(ga) - 1)[:, None] * k + np.arange(k - 1)).ravel()
        ma, mb = (ga[:-1] + ga[1:]) / 2, (gb[:-1] + gb[1:]) / 2
        MA, MB = np.meshgrid(ma, mb, indexing="ij")
        way = np.zeros(MA.shape, bool)
        for r in opened:
            way |= (MA > r[0]) & (MA < r[2]) & (MB > r[1]) & (MB < r[3])
        i = i[~way.ravel()]
        t = np.concatenate([np.stack([i, i + k, i + k + 1], 1), np.stack([i, i + k + 1, i + 1], 1)])
        if np.cross(u, v) @ n < 0:
            t = t[:, ::-1]
        col = None if colour is None else colour(P, A.ravel(), B.ravel())
        s.mesh(textile, P, N, t, col)

    def metal(s, textile, o, u, v, n, wave=0.076, deep=0.018, rows=1, var=0.45, dent=0.0, sowing=0):
        o, u, v, n = (np.asarray(x, float) for x in (o, u, v, n))
        lu = np.linalg.norm(u)
        k = max(4, int(lu / wave * 6)) + 1
        a = np.linspace(0, lu, k)
        b = np.linspace(0, 1, rows + 1)
        A, B = np.meshgrid(a, b, indexing="ij")
        w = np.sin(A / wave * 2 * np.pi)
        P = (o + A[..., None] * u / lu + B[..., None] * v + (w * deep / 2)[..., None] * n).reshape(-1, 3)
        if dent:
            from sdf import noise

            P = P + n * (noise((P + sowing).astype(F), 1.3, 2, seed=sowing % 50) * dent)[:, None]
        st = np.cos(A / wave * 2 * np.pi) * deep * np.pi / wave
        N = (n - st[..., None] * u / lu).reshape(-1, 3)
        N /= np.linalg.norm(N, axis=1, keepdims=True)
        r = rows + 1
        i = (np.arange(k - 1)[:, None] * r + np.arange(rows)).ravel()
        t = np.concatenate([np.stack([i, i + r, i + r + 1], 1), np.stack([i, i + r + 1, i + 1], 1)])
        if np.cross(u, v) @ n < 0:
            t = t[:, ::-1]
        col = np.tile(np.array([1, 0, var, 0], F), (len(P), 1))
        s.mesh(textile, P, N, t, col)
        s.mesh(textile, P - n * 0.0015, -N, t[:, ::-1], col)

    def firm(s, art, lo, hi, R=None, about=None):
        b = Build()
        b.casing("x", lo, hi, 0.0005, R, about)
        p, n, t, _, _ = b.t["x"][0]
        s.f.setdefault(art, []).append((p, n, t))

    def both(s, textile, art, lo, hi, bevel=0.008, R=None, about=None, var=0.45):
        s.casing(textile, lo, hi, bevel, R, about, var)
        s.firm(art, lo, hi, R, about)

    def emit(s, name):
        parts = []
        for textile, l in s.t.items():
            off = np.cumsum([0] + [len(x[0]) for x in l])
            parts.append(
                skraw.Part(
                    textile, np.concatenate([x[0] for x in l]), np.concatenate([x[1] for x in l]),
                    np.concatenate([x[2] + o for x, o in zip(l, off)]), np.concatenate([x[4] for x in l]),
                    np.concatenate([x[3] for x in l]),
                )
            )  # fmt: skip
        skraw.write(os.path.join(OUT, name + ".skraw"), parts)
        for art, l in s.f.items():
            off = np.cumsum([0] + [len(x[0]) for x in l])
            t = skraw.Part(
                "pvp_firm_" + art, np.concatenate([x[0] for x in l]), np.concatenate([x[1] for x in l]),
                np.concatenate([x[2] + o for x, o in zip(l, off)]),
            )  # fmt: skip
            skraw.write(os.path.join(OUT, "%s_%s.skraw" % (name, art)), [t])


def turn_y(degree):
    c, s = np.cos(np.radians(degree)), np.sin(np.radians(degree))
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
