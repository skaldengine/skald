"""Formen aus Abstandsfunktionen: beschreiben, verschmelzen, als dichtes Netz ausgeben.
Alle Funktionen nehmen Punkte (N,3) und geben Abstände (N) zurück, innen negativ."""

import os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import leise
import numpy as np

F = np.float32
_R = np.random.RandomState(4711)
_T = _R.uniform(-1, 1, (64, 64, 64)).astype(F)


def V(*a):
    return np.array(a, F)


try:
    import numba

    @numba.njit(parallel=True, fastmath=True, cache=True)
    def schnell(q, T, o, g):
        """Dasselbe wie _langsam, auf allen Kernen"""
        r = np.empty(len(q), np.float32)
        for k in numba.prange(len(q)):
            x, y, z = q[k, 0], q[k, 1], q[k, 2]
            s, a, t = np.float32(0), np.float32(1), np.float32(0)
            for _ in range(o):
                i, j, l = np.floor(x), np.floor(y), np.floor(z)
                u, v, w = x - i, y - j, z - l
                u, v, w = u * u * (3 - 2 * u), v * v * (3 - 2 * v), w * w * (3 - 2 * w)
                i, j, l = int(i) & 63, int(j) & 63, int(l) & 63
                e, f, h = (i + 1) & 63, (j + 1) & 63, (l + 1) & 63
                c00 = T[i, j, l] + (T[e, j, l] - T[i, j, l]) * u
                c10 = T[i, f, l] + (T[e, f, l] - T[i, f, l]) * u
                c01 = T[i, j, h] + (T[e, j, h] - T[i, j, h]) * u
                c11 = T[i, f, h] + (T[e, f, h] - T[i, f, h]) * u
                c0, c1 = c00 + (c10 - c00) * v, c01 + (c11 - c01) * v
                s += (c0 + (c1 - c0) * w) * a
                t += a
                a *= g
                m, n = np.float32(2.03), np.float32(17.7)
                x, y, z = x * m + n, y * m + n, z * m + n
            r[k] = s / t
        return r

except ImportError:  # geht auch ohne, nur langsamer
    schnell = None


def noise(p, f=1.0, o=1, g=0.5, seed=0):
    """Weiches Rauschen −1..1, f = Wellen je Meter (Zahl oder Vektor), o = Stufen"""
    q = np.asarray(p, F) * np.asarray(f, F) + F(seed * 7.13)
    if schnell is not None:
        return schnell(q.astype(F), _T, o, F(g))
    return _langsam(q, o, g)


def _langsam(q, o, g):
    r = 0
    a = 1
    t = 0
    for _ in range(o):
        i = np.floor(q)
        d = q - i
        d = d * d * (3 - 2 * d)
        i = i.astype(np.int32)
        x, y, z = i[:, 0], i[:, 1], i[:, 2]
        dx, dy, dz = d[:, 0], d[:, 1], d[:, 2]
        g_ = lambda a_, b_, c_: _T[(x + a_) & 63, (y + b_) & 63, (z + c_) & 63]
        l = lambda u, v, w: u + (v - u) * w
        n = l(
            l(l(g_(0, 0, 0), g_(1, 0, 0), dx), l(g_(0, 1, 0), g_(1, 1, 0), dx), dy),
            l(l(g_(0, 0, 1), g_(1, 0, 1), dx), l(g_(0, 1, 1), g_(1, 1, 1), dx), dy),
            dz,
        )
        r = r + n * a
        t += a
        a *= g
        q = q * 2.03 + 17.7
    return r / t


def ln(p):
    return np.sqrt((p * p).sum(-1))


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def rot(ax, deg):
    a = np.radians(deg)
    c, s = np.cos(a), np.sin(a)
    return np.array(
        {
            "x": [[1, 0, 0], [0, c, -s], [0, s, c]],
            "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]],
            "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]],
        }[ax],
        F,
    )


def look(d, up=(0, 1, 0)):
    """Drehmatrix: Spalte y zeigt in Richtung d"""
    y = np.asarray(d, F)
    y = y / np.linalg.norm(y)
    x = np.cross(y, np.asarray(up, F))
    x = x if np.linalg.norm(x) > 1e-3 else np.cross(y, V(1, 0, 0))
    x = x / np.linalg.norm(x)
    return np.stack([x, y, np.cross(x, y)], 1).astype(F)


def loc(p, c, R=None):
    q = p - np.asarray(c, F)
    return q if R is None else q @ R


def ball(p, c, r):
    return ln(p - np.asarray(c, F)) - r


def ell(p, c, r, R=None):
    q = loc(p, c, R)
    r = np.asarray(r, F)
    k0 = ln(q / r)
    k1 = ln(q / (r * r))
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def seg(p, a, b):
    """Abstand zur Strecke und Lage 0..1"""
    a = np.asarray(a, F)
    ab = np.asarray(b, F) - a
    h = np.clip(((p - a) @ ab) / (ab @ ab), 0, 1)
    return ln(p - a - h[:, None] * ab), h


def cone(p, a, b, ra, rb):
    d, h = seg(p, a, b)
    return d - (ra + (rb - ra) * h)


def limb(p, a, b, prof, flat=None):
    """Glied mit Radiusverlauf prof = [(lage, radius)…]; flat = (Richtung, Faktor) drückt es flach"""
    a = np.asarray(a, F)
    b = np.asarray(b, F)
    ab = b - a
    h = ((p - a) @ ab) / (ab @ ab)
    hc = np.clip(h, 0, 1)
    q = p - a - hc[:, None] * ab
    if flat is not None:
        n = np.asarray(flat[0], F)
        n = n / np.linalg.norm(n)
        q = q + (q @ n)[:, None] * n * (1 / flat[1] - 1)
    t, r = zip(*prof)
    return ln(q) - np.interp(hc, t, r).astype(F)


def box(p, c, h, r=0.0, R=None):
    q = np.abs(loc(p, c, R)) - (np.asarray(h, F) - r)
    return ln(np.maximum(q, 0)) + np.minimum(q.max(-1), 0) - r


def cyl(p, a, b, r, e=0.0):
    a = np.asarray(a, F)
    b = np.asarray(b, F)
    L = np.linalg.norm(b - a)
    d = (b - a) / L
    h = (p - a) @ d
    q = ln(p - a - h[:, None] * d)
    x = np.stack([q - (r - e), np.abs(h - L / 2) - (L / 2 - e)], 1)
    return ln(np.maximum(x, 0)) + np.minimum(x.max(-1), 0) - e


def torus(p, c, r, t, R=None, sq=(1, 1)):
    q = loc(p, c, R) / V(sq[0], 1, sq[1])
    d = np.sqrt((np.sqrt(q[:, 0] ** 2 + q[:, 2] ** 2) - r) ** 2 + q[:, 1] ** 2) - t
    return d * min(sq[0], sq[1], 1)


def plane(p, c, n):
    n = np.asarray(n, F)
    return (p - np.asarray(c, F)) @ (n / np.linalg.norm(n))


def poly(p, pts, r):
    """Schlauch entlang von Punkten, r Zahl oder Liste"""
    r = [r] * len(pts) if np.isscalar(r) else r
    d = None
    for i in range(len(pts) - 1):
        e = cone(p, pts[i], pts[i + 1], r[i], r[i + 1])
        d = e if d is None else np.minimum(d, e)
    return d


def smin(a, b, k):
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * 0.25


def smax(a, b, k):
    return -smin(-a, -b, k)


def uni(*d):
    return np.minimum.reduce(d)


def groove(d, x, w, t):
    """Rille der Tiefe t, wo |x| klein ist"""
    return d + t * np.exp(-((x / w) ** 2))


def crystal(p, c, d, L, r, twist=0.0, sides=6):
    """Eiskristall: sechseckige Säule mit Spitze"""
    R = look(d)
    q = loc(p, c, R)
    a = np.arange(sides) * 2 * np.pi / sides + twist
    n = np.stack([np.cos(a), np.sin(a)], 1).astype(F)
    s = (q[:, [0, 2]] @ n.T).max(1)
    h = q[:, 1]
    tip = r * (1.6 + 0.5 * np.sin(twist * 7))
    return np.maximum(
        np.maximum(s - r * (0.82 + 0.18 * np.clip(1 - h / L, 0, 1)), (s + (h - L) * r / tip * 0.93) * 0.72), -h - r
    )


# ---------------------------------------------------------------- Netz
def mesh(f, lo, hi, h, B=12, grow=1.9):
    """Dünn besetzt auswerten (nur Blöcke nahe der Fläche), dann Surface Nets. Gibt pos, nrm, tris"""
    lo = np.asarray(lo, F) - 2 * h
    n = np.ceil((np.asarray(hi, F) + 2 * h - lo) / h).astype(int) + 1
    nb = np.ceil((n - 1) / B).astype(int)
    n = nb * B + 1
    g = np.stack(np.meshgrid(*[np.arange(k) for k in nb], indexing="ij"), -1).reshape(-1, 3)
    c = lo + (g + 0.5) * B * h
    dc = ev(f, c.astype(F))
    act = np.abs(dc) < B * h * 0.866 * grow
    D = np.repeat(np.repeat(np.repeat(np.where(dc < 0, -1, 1).reshape(nb).astype(F), B, 0), B, 1), B, 2)
    D = np.pad(D, ((0, 1),) * 3, "edge")
    o = np.stack(np.meshgrid(*[np.arange(B + 1)] * 3, indexing="ij"), -1).reshape(-1, 3)
    G = g[act]
    for k in range(0, len(G), 400):
        i = (G[k : k + 400, None] * B + o[None]).reshape(-1, 3)
        D[i[:, 0], i[:, 1], i[:, 2]] = ev(f, (lo + i * h).astype(F))
    return nets(D, lo, h, f)


def ev(f, p, m=400000):
    return np.concatenate([np.asarray(f(p[k : k + m]), F) for k in range(0, len(p), m)]) if len(p) else np.zeros(0, F)


def grad(f, p, e):
    return np.stack(
        [
            ev(f, p + V(e, 0, 0)) - ev(f, p - V(e, 0, 0)),
            ev(f, p + V(0, e, 0)) - ev(f, p - V(0, e, 0)),
            ev(f, p + V(0, 0, e)) - ev(f, p - V(0, 0, e)),
        ],
        1,
    ) / (2 * e)


def nets(D, lo, h, f=None):
    S = D < 0
    c = np.zeros(np.array(D.shape) - 1, np.uint8)
    for a in (0, 1):
        for b in (0, 1):
            for d in (0, 1):
                c += S[a : S.shape[0] - 1 + a, b : S.shape[1] - 1 + b, d : S.shape[2] - 1 + d]
    C = np.argwhere((c > 0) & (c < 8))
    idx = np.full(c.shape, -1, np.int32)
    idx[C[:, 0], C[:, 1], C[:, 2]] = np.arange(len(C))
    P = np.zeros((len(C), 3), F)
    W = np.zeros(len(C), F)
    for ax in range(3):
        u, v = [k for k in range(3) if k != ax]
        for a in (0, 1):
            for b in (0, 1):
                o = np.zeros(3, int)
                o[u] = a
                o[v] = b
                q = C + o
                w = q.copy()
                w[:, ax] += 1
                d0 = D[q[:, 0], q[:, 1], q[:, 2]]
                d1 = D[w[:, 0], w[:, 1], w[:, 2]]
                m = (d0 < 0) != (d1 < 0)
                t = d0[m] / (d0[m] - d1[m])
                e = np.tile(o.astype(F), (m.sum(), 1))
                e[:, ax] = t
                P[m] += e
                W[m] += 1
    P = lo + (C + P / W[:, None]) * h
    T = []
    for ax in range(3):
        u, v = [(1, 2), (2, 0), (0, 1)][ax]
        s0 = [slice(None)] * 3
        s1 = [slice(None)] * 3
        s0[ax] = slice(0, -1)
        s1[ax] = slice(1, None)
        m = S[tuple(s0)] != S[tuple(s1)]
        e = np.argwhere(m)
        ok = (e[:, u] > 0) & (e[:, v] > 0) & (e[:, u] < c.shape[u]) & (e[:, v] < c.shape[v])
        e = e[ok]
        fl = S[tuple(s0)][e[:, 0], e[:, 1], e[:, 2]]

        def at(a, b):
            q = e.copy()
            q[:, u] -= a
            q[:, v] -= b
            return idx[q[:, 0], q[:, 1], q[:, 2]]

        q = np.stack([at(1, 1), at(0, 1), at(0, 0), at(1, 0)], 1)
        q[~fl] = q[~fl][:, ::-1]
        T += [q[:, [0, 1, 2]], q[:, [0, 2, 3]]]
    T = np.concatenate(T)
    if f is None:
        return P, None, T
    for _ in range(2):
        n = grad(f, P, h * 0.35)
        L = np.maximum(ln(n), 0.2)
        P = P - (ev(f, P) / L * np.clip(1, 0, 1))[:, None].clip(-h * 0.6, h * 0.6) * n / L[:, None]
    n = grad(f, P, h * 0.3)
    return P.astype(F), (n / np.maximum(ln(n), 1e-6)[:, None]).astype(F), T.astype(np.uint32)


def occlusion(f, p, n, R=(0.006, 0.015, 0.04, 0.09)):
    a = np.ones(len(p), F)
    for r in R:
        a *= 0.5 + 0.5 * np.clip(ev(f, p + n * r) / r, 0, 1) ** 0.7
    return a.clip(0.12, 1)
