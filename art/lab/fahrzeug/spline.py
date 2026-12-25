"""B-Splines: Kurven, weiche Funktionen und Flächen mit Normale. Koordinaten der Engine, Meter."""

import numpy as np

A = np.asarray


def basis(n, t):
    """Kubische B-Spline-Gewichte mit eingespannten Enden: (len(t), n)"""
    i, w = local(n, np.atleast_1d(t))
    b = np.zeros((len(w), n))
    for x in range(4):
        b[np.arange(len(w)), i + x] = w[:, x]
    return b


def local(n, t):
    """Nur die vier Gewichte, die nicht 0 sind, und das erste, zu dem sie gehören"""
    k = np.concatenate([[0] * 3, np.linspace(0, 1, n - 2), [1] * 3])
    t = np.clip(A(t, float), 0, 1 - 1e-9)
    i = np.minimum((t * (n - 3)).astype(int), n - 4) + 3
    i += (t >= k[i + 1]).astype(int) - (t < k[i]).astype(int)
    w = np.zeros((len(t), 4))
    w[:, 0] = 1
    for d in range(1, 4):
        keep = np.zeros(len(t))
        for r in range(d):
            hi, lo = k[i + r + 1], k[i + r + 1 - d]
            q = w[:, r] / (hi - lo)
            w[:, r] = keep + (hi - t) * q
            keep = (t - lo) * q
        w[:, d] = keep
    return i - 3, w


def curve(pts, t):
    pts = A(pts, float)
    return basis(len(pts), t) @ pts


def through(xs, ys):
    """Weiche Funktion durch die Punkte (monotone Hermite-Stücke, kein Überschwingen)"""
    xs, ys = A(xs, float), A(ys, float)
    h = np.diff(xs)
    d = np.diff(ys) / h
    m = np.zeros_like(ys)
    m[0], m[-1] = d[0], d[-1]
    for i in range(1, len(xs) - 1):
        if d[i - 1] * d[i] > 0:
            a, b = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
            m[i] = (a + b) / (a / d[i - 1] + b / d[i])

    def f(x):
        x = np.clip(A(x, float), xs[0], xs[-1])
        i = np.clip(np.searchsorted(xs, x) - 1, 0, len(xs) - 2)
        t = (x - xs[i]) / h[i]
        t2, t3 = t * t, t * t * t
        return (
            (2 * t3 - 3 * t2 + 1) * ys[i]
            + (t3 - 2 * t2 + t) * h[i] * m[i]
            + (3 * t2 - 2 * t3) * ys[i + 1]
            + (t3 - t2) * h[i] * m[i + 1]
        )

    return f


class Surface:
    """net: (n, m, 3). u läuft über n, v über m. `warp(p)` verschiebt Punkte, für Sicken, Lippen, Hutzen.
    `flip`: Normale nach der anderen Seite"""

    def __init__(s, net, flip=False, warp=None):
        s.net, s.flip, s.warp, s.grids = A(net, float), flip, warp, {}

    def raw(s, u, v):
        (i, a), (j, b) = local(s.net.shape[0], u), local(s.net.shape[1], v)
        p = np.zeros((len(a), 3))
        for x in range(4):
            row = np.zeros_like(p)
            for y in range(4):
                row += b[:, y : y + 1] * s.net[i + x, j + y]
            p += a[:, x : x + 1] * row
        return p if s.warp is None else p + s.warp(p)

    def at(s, u, v, normal=True):
        u, v = A(u, float).ravel(), A(v, float).ravel()
        if not normal:
            return s.raw(u, v)
        e = 2e-4
        a, b = np.clip(u - e, 0, 1), np.clip(u + e, 0, 1)
        c, d = np.clip(v - e, 0, 1), np.clip(v + e, 0, 1)
        n = np.cross(s.raw(b, v) - s.raw(a, v), s.raw(u, d) - s.raw(u, c))
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-14)
        return s.raw(u, v), -n if s.flip else n

    def grid(s, box, size):
        """Punkte eines Rasters, gemerkt für das nächste Blech"""
        key = (box, size)
        if key not in s.grids:
            (u0, u1), (v0, v1) = box
            U, V = np.meshgrid(np.linspace(u0, u1, size[0] + 1), np.linspace(v0, v1, size[1] + 1), indexing="ij")
            uv = np.stack([U.ravel(), V.ravel()], -1)
            made = (uv, *s.at(uv[:, 0], uv[:, 1]))
            # Merken lohnt nur für das Übersichtsraster, die anderen liegen jedes Mal woanders
            if size != (270, 165) and size != (540, 330):
                return made
            s.grids[key] = made
        return s.grids[key]

    def inner(s, by):
        """Dieselbe Fläche, `by` Meter weiter innen"""
        o = Surface(s.net, s.flip)

        def at(u, v, normal=True):
            p, n = s.at(u, v)
            return (p - n * by, n) if normal else p - n * by

        o.at = at
        return o
