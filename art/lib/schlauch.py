"""Netze entlang von Linien: Schläuche, Seile, Drehkörper"""

import numpy as np


def grid_faces(nu, nv, wrap_v=False, wrap_u=False, off=0, flip=False):
    u = np.arange(nu if wrap_u else nu - 1)
    v = np.arange(nv if wrap_v else nv - 1)
    U, V = np.meshgrid(u, v, indexing="ij")
    U = U.ravel()
    V = V.ravel()
    U2 = (U + 1) % nu
    V2 = (V + 1) % nv
    f = np.stack([U * nv + V, U2 * nv + V, U2 * nv + V2, U * nv + V2], 1) + off
    return f[:, ::-1] if flip else f


def frames(path):
    """parallel transport frames for polyline"""
    p = np.asarray(path, float)
    t = np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    n = np.zeros_like(p)
    a = np.array([0, 0, 1.0]) if abs(t[0, 2]) < 0.9 else np.array([1.0, 0, 0])
    n[0] = np.cross(t[0], a)
    n[0] /= np.linalg.norm(n[0])
    for i in range(1, len(p)):
        v = n[i - 1] - t[i] * np.dot(n[i - 1], t[i])
        n[i] = v / np.linalg.norm(v)
    return p, t, n, np.cross(t, n)


def tube(path, r, seg=12, closed=False, cap=True):
    """returns verts, faces. r scalar, (n,) or (n,seg)"""
    p, t, n, b = frames(path)
    N = len(p)
    th = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    r = np.asarray(r, float)
    r = np.broadcast_to(r[:, None] if r.ndim == 1 else r, (N, seg))
    v = p[:, None] + r[..., None] * (np.cos(th)[None, :, None] * n[:, None] + np.sin(th)[None, :, None] * b[:, None])
    v = v.reshape(-1, 3)
    f = [grid_faces(N, seg, wrap_v=True, wrap_u=closed)]
    if cap and not closed:
        v = np.vstack([v, p[0], p[-1]])
        i = np.arange(seg)
        j = (i + 1) % seg
        f.append(np.stack([np.full(seg, N * seg), i, j], 1))
        f.append(np.stack([np.full(seg, N * seg + 1), (N - 1) * seg + j, (N - 1) * seg + i], 1))
    return v, f


def resample(path, step, closed=False):
    p = np.asarray(path, float)
    if closed:
        p = np.vstack([p, p[:1]])
    d = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    n = max(3, int(d[-1] / step))
    s = np.linspace(0, d[-1], n, endpoint=not closed)
    return np.stack([np.interp(s, d, p[:, k]) for k in range(3)], 1)


def spline(pts, n=200):
    """Catmull-Rom"""
    p = np.asarray(pts, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    o = []
    m = len(p) - 3
    t = np.linspace(0, m, n)
    k = np.minimum(t.astype(int), m - 1)
    u = (t - k)[:, None]
    a, b, c, d = p[k], p[k + 1], p[k + 2], p[k + 3]
    return 0.5 * ((2 * b) + (-a + c) * u + (2 * a - 5 * b + 4 * c - d) * u**2 + (-a + 3 * b - 3 * c + d) * u**3)


def rope(path, r, strands=2, pitch=0.6, closed=False, seg=10, step=None):
    """twisted wire; returns merged verts, faces"""
    path = resample(path, step or r * 0.6, closed)
    p, t, n, b = frames(path)
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    tot = L[-1]
    if closed:
        tot += np.linalg.norm(p[0] - p[-1])
        pitch = tot / max(1, round(tot / pitch))
    parts = []
    rs = r * (0.5 if strands == 2 else 0.46)
    for k in range(strands):
        ph = 2 * np.pi * (L / pitch + k / strands)
        q = p + (r - rs) * (np.cos(ph)[:, None] * n + np.sin(ph)[:, None] * b)
        parts.append(tube(q, rs, seg, closed=closed))
    return merge(parts)


def merge(parts):
    V = []
    F = {}
    o = 0
    for v, f in parts:
        for a in f if isinstance(f, list) else [f]:
            a = np.asarray(a)
            if len(a):
                F.setdefault(a.shape[1], []).append(a + o)
        V.append(np.asarray(v, np.float32))
        o += len(v)
    return np.vstack(V), [np.vstack(x) for x in F.values()]


def lathe_x(s, prof, seg, xdir=1, x0=0, sy=1, sz=1):
    """surface around X axis. s (n,), prof (n,seg)"""
    th = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    x = np.broadcast_to((x0 + xdir * s)[:, None], prof.shape)
    v = np.stack([x, prof * np.cos(th) * sy, prof * np.sin(th) * sz], -1).reshape(-1, 3)
    return v, [grid_faces(len(s), seg, wrap_v=True, flip=xdir > 0)]
