"""Einfache Körper: Drehteile, gezogene Profile, Rohre, Quader mit runden Kanten."""

import numpy as np
from form import Mesh
from spline import A


def smooth_rows(pts, closed=False, crease=38):
    """Reihe von 2D-Punkten so verdoppeln, dass scharfe Knicke zwei Normalen haben: (Punkte, Normalen, Kanten)"""
    p = A(pts, float)
    n = len(p)
    seg = [(i, (i + 1) % n) for i in range(n if closed else n - 1)]
    d = A([p[b] - p[a] for a, b in seg])
    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-12)
    m = np.stack([d[:, 1], -d[:, 0]], -1)
    out, nrm, edge = [], [], []
    for k, (a, b) in enumerate(seg):
        ends = []
        for at, other in ((a, k - 1), (b, k + 1)):
            if closed:
                other %= len(seg)
            v = m[k]
            if 0 <= other < len(seg) and m[k] @ m[other] > np.cos(np.radians(crease)):
                v = m[k] + m[other]
            ends.append(len(out))
            out.append(p[at])
            nrm.append(v / np.linalg.norm(v))
        edge.append(ends)
    return A(out), A(nrm), A(edge, int)


def revolve(profile, n=96, arc=(0, 2 * np.pi), closed=False, uv=1.0):
    """profile: (x, r) von innen nach außen links herum. Achse x"""
    p, m, e = smooth_rows(profile, closed)
    t = np.linspace(*arc, n + 1)
    c, s = np.cos(t), np.sin(t)
    k = len(p)
    pos = np.stack([np.repeat(p[None, :, 0], n + 1, 0), np.outer(c, p[:, 1]), np.outer(s, p[:, 1])], -1)
    nrm = np.stack([np.repeat(m[None, :, 0], n + 1, 0), np.outer(c, m[:, 1]), np.outer(s, m[:, 1])], -1)
    way = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
    U = np.stack([np.repeat(way[None], n + 1, 0), np.repeat(t[:, None] * p[:, 1].max(), k, 1)], -1) * uv
    i = np.arange(n)[:, None] * k
    a, b = e[:, 0][None] + i, e[:, 1][None] + i
    tri = np.r_[np.stack([a, b, a + k], -1).reshape(-1, 3), np.stack([b, b + k, a + k], -1).reshape(-1, 3)]
    return facing(Mesh(pos.reshape(-1, 3), nrm.reshape(-1, 3), tri, U.reshape(-1, 2)))


def facing(m):
    """Dreiecke so drehen, dass sie zu ihren Normalen passen"""
    a, b, c = (m.pos[m.tri[:, k]] for k in range(3))
    f = np.einsum("ij,ij->i", np.cross(b - a, c - a), m.nrm[m.tri].sum(1)) < 0
    m.tri = np.where(f[:, None], m.tri[:, ::-1], m.tri)
    return m


def loft(rings, crease=38, caps=True, closed=True):
    """Ringe (k, n, 3) mit gleich vielen Punkten verbinden. Knicke im Umriss des mittleren Rings bleiben scharf"""
    r = A(rings, float)
    k, n = r.shape[:2]
    # Normalen je Fläche, dann über weiche Kanten gemittelt
    q = n if closed else n - 1
    a, b = r[:-1, :q], np.roll(r, -1, 1)[:-1, :q]
    c, d = r[1:, :q], np.roll(r, -1, 1)[1:, :q]
    f = np.cross(d - a, c - b)
    f /= np.maximum(np.linalg.norm(f, axis=2, keepdims=True), 1e-12)
    cos = np.cos(np.radians(crease))

    def blend(f, other):
        ok = (f * other).sum(-1, keepdims=True) > cos
        return np.where(ok, f + other, f)

    left = blend(f, np.roll(f, 1, 1)) if closed else blend(f, np.concatenate([f[:, :1], f[:, :-1]], 1))
    right = blend(f, np.roll(f, -1, 1)) if closed else blend(f, np.concatenate([f[:, 1:], f[:, -1:]], 1))
    corner = []
    for g in (left, right):
        g = g / np.linalg.norm(g, axis=2, keepdims=True)
        corner += [blend(g, np.concatenate([g[:1], g[:-1]])), blend(g, np.concatenate([g[1:], g[-1:]]))]
    pos = np.stack([a, c, b, d], 2).reshape(-1, 3)
    nrm = np.stack(corner, 2).reshape(-1, 3)
    i = np.arange((k - 1) * q) * 4
    tri = np.r_[np.c_[i, i + 2, i + 1], np.c_[i + 1, i + 2, i + 3]]
    nrm = nrm / np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-12)
    m = facing(Mesh(pos, nrm, tri))
    if caps and closed:
        for ring, sign in ((r[0], -1), (r[-1], 1)):
            m = m + cap(ring, (r[-1].mean(0) - r[0].mean(0)) * sign)
    # Nach außen
    mid = m.pos.mean(0)
    if closed and np.einsum("ij,ij->i", m.pos - mid, m.nrm).sum() < 0:
        m = Mesh(m.pos, -m.nrm, m.tri[:, ::-1], m.uv)
    return m


def cap(ring, toward):
    ring = A(ring)
    mid = ring.mean(0)
    n = np.cross(ring - mid, np.roll(ring, -1, 0) - mid).sum(0)
    n /= max(np.linalg.norm(n), 1e-12)
    if n @ toward < 0:
        n = -n
    k = len(ring)
    i = np.arange(k)
    return facing(Mesh(np.r_[ring, mid[None]], np.tile(n, (k + 1, 1)), np.c_[i, (i + 1) % k, np.full(k, k)]))


def rounded(w, h, r, n=4):
    """Umriss eines Rechtecks mit runden Ecken, links herum"""
    r = min(r, w / 2 - 1e-5, h / 2 - 1e-5)
    t = np.linspace(0, np.pi / 2, n + 1)
    out = []
    for k, (x, y) in enumerate([(1, 1), (-1, 1), (-1, -1), (1, -1)]):
        a = t + k * np.pi / 2
        out.append(np.c_[x * (w / 2 - r) + r * np.cos(a), y * (h / 2 - r) + r * np.sin(a)])
    return np.concatenate(out)


def box(size, r=0.01, n=3):
    """Quader mit runden Kanten um die Mitte"""
    x, y, z = size
    r = min(r, x / 2.01, y / 2.01, z / 2.01)
    t = np.linspace(0, np.pi / 2, n + 1)
    rows = [(-z / 2 + r - r * np.cos(a), r - r * np.sin(a)) for a in t] + [
        (z / 2 - r + r * np.sin(a), r - r * np.cos(a)) for a in t
    ]
    return loft(
        [np.c_[rounded(x - 2 * q, y - 2 * q, max(r - q, 0.0004), n), np.full(4 * (n + 1), at)] for at, q in rows], 50
    )


def tube(path, r, n=12, caps=True):
    """Rohr entlang von Punkten, `r` Zahl oder je Punkt"""
    p = A(path, float)
    r = np.atleast_1d(A(r, float))
    r = np.interp(np.linspace(0, 1, len(p)), np.linspace(0, 1, len(r)), r)
    d = np.gradient(p, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    up = A([0, 1.0, 0]) if abs(d[0][1]) < 0.9 else A([1.0, 0, 0])
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    rings = []
    for q, e, k in zip(p, d, r):
        a = np.cross(e, up)
        a /= np.linalg.norm(a)
        up = np.cross(a, e)
        rings.append(q + k * (np.outer(np.cos(t), a) + np.outer(np.sin(t), up)))
    return loft(rings, 60, caps)


def bend(pts, n=24):
    """Weiche Kurve durch Punkte (Catmull-Rom)"""
    p = A(pts, float)
    p = np.r_[[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]]
    out = []
    for i in range(1, len(p) - 2):
        t = np.linspace(0, 1, n, endpoint=i == len(p) - 3)[:, None]
        a, b, c, d = p[i - 1 : i + 3]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.concatenate(out)


def turn(axis, deg):
    a = np.radians(deg)
    c, s = np.cos(a), np.sin(a)
    return A(
        {
            "x": [[1, 0, 0], [0, c, -s], [0, s, c]],
            "y": [[c, 0, s], [0, 1, 0], [-s, 0, c]],
            "z": [[c, -s, 0], [s, c, 0], [0, 0, 1]],
        }[axis]
    )


def join(ms):
    ms = [m for m in ms if len(m.tri)]
    off = np.cumsum([0] + [len(m.pos) for m in ms])
    return Mesh(
        *(np.concatenate([getattr(m, k) for m in ms]) for k in ("pos", "nrm")),
        np.concatenate([m.tri + o for m, o in zip(ms, off)]),
        np.concatenate([m.uv for m in ms])
    )
