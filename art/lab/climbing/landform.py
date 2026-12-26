import struct

import numpy as np

from form import F, WATER
from noises import noise
from sdf import st

HALF, RASTER = 96.0, 0.25


def _gutter(x, z, pts):
    best = np.full(x.shape, 1e9, F)
    wide = np.zeros(x.shape, F)
    for (ax, az, aw), (bx, bz, bw) in zip(pts[:-1], pts[1:]):
        dx, dz = bx - ax, bz - az
        t = np.clip(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1)
        d = np.hypot(x - ax - t * dx, z - az - t * dz)
        w = aw + (bw - aw) * t
        n = d - w < best - wide
        best, wide = np.where(n, d, best), np.where(n, w, wide)
    return best - wide


GORGE = [(9, 5.6, 1.9), (2, 5.4, 1.5), (-9, 5.4, 1.5), (-20, 6.5, 2.2), (-40, 4, 3.0), (-96, 10, 4.0)]
COVE = [(16, 22, 3.5), (9.5, 24.5, 2.2), (7.4, 28.5, 1.9), (7.6, 31, 1.2)]


def basin(x, z):
    a = np.hypot(np.maximum(np.abs(x - 19.5) - 5.5, 0), np.maximum(np.abs(z - 14.5) - 5.5, 0)) - 4.8
    return np.minimum(np.minimum(a, _gutter(x, z, COVE)), _gutter(x, z, GORGE))


def height(x, z):
    x, z = np.asarray(x, F), np.asarray(z, F)
    p = np.stack([x.ravel(), np.zeros(x.size, F), z.ravel()], 1)
    n = lambda f, o, s: noise(p, f, o, 0.5, s).reshape(x.shape)
    r = np.hypot(x - 2, z - 12)
    y = 0.16 * n(0.16, 3, 1) + 0.04 * n(0.9, 3, 2)
    y = y + st(26, 90, r) * (13 + 11 * n(0.025, 4, 3)) + 1.2 * st(12, 30, r) * np.clip(n(0.07, 3, 4) + 0.2, 0, 1)
    y = y * st(-0.5, 6, _gutter(x, z, GORGE))
    route = st(1.5, 0.4, np.abs(x - 0.5 * np.sin(z * 0.4))) * st(11, 12.5, z) * st(31, 28, z)
    y = y - 0.05 * route
    u = basin(x, z) + 0.5 * n(0.35, 3, 5)
    deep = st(1.4, -3.2, u) * 4.2
    gorge = _gutter(x, z, GORGE)
    deep = np.where((gorge < 1.5) & (x < 8), np.maximum(st(1.0, -1.0, gorge) * 2.6, 0), deep)
    y = np.where(u < 1.4, np.minimum(y, y * st(-1, 1.4, u) - deep), y)
    y = y + 0.10 * n(1.2, 3, 6) * st(0.5, -1, u)
    return y.astype(F), u, route


def fields():
    a = np.arange(-HALF, HALF + 1e-3, RASTER, F)
    x, z = np.meshgrid(a, a)
    y, u, route = height(x, z)
    return a, x, z, y, u, route


def emit_heights(route, a, y):
    open(route, "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -HALF, RASTER) + y.astype("<f4").tobytes())


def mesh(a, x, z, y, u, route):
    from skraw import Part

    n = len(a)
    N = np.stack([-np.gradient(y, RASTER, axis=1), np.ones_like(y), -np.gradient(y, RASTER, axis=0)], -1)
    N /= np.linalg.norm(N, axis=-1)[..., None]
    shore = st(1.6, 0.0, u)
    patch = noise(np.stack([x.ravel(), z.ravel() * 0, z.ravel()], 1), 0.45, 4, 0.5, 8).reshape(x.shape)
    ground = np.clip(np.maximum(np.maximum(route * 0.9, shore), st(0.18, 0.42, patch) * 0.7), 0, 1)
    hollow = np.clip(1 - 1.6 * np.clip(_smooth(y, 6) - y, 0, 0.35), 0.35, 1)
    P = np.stack([x, y, z], -1)
    C = np.stack([hollow, ground, 0.5 + 0.5 * patch, np.zeros_like(y)], -1)
    parts = []
    k = 48
    for i in range(0, n - 1, k):
        for j in range(0, n - 1, k):
            far = np.hypot(x[i + k // 2, j + k // 2] - 3, z[i + k // 2, j + k // 2] - 10)
            q = 1 if far < 34 else 2 if far < 58 else 6
            iu, ju = np.arange(i, i + k + 1, q), np.arange(j, j + k + 1, q)
            idx = (iu[:, None] * n + ju[None]).ravel()
            w = len(ju)
            nr = np.arange(len(idx)).reshape(-1, w)
            g = nr[:-1, :-1].ravel()
            T = [np.stack([g, g + w, g + 1], 1), np.stack([g + 1, g + w, g + w + 1], 1)]
            p, m, c = (f.reshape(-1, f.shape[-1])[idx] for f in (P, N, C))
            rand = np.concatenate([nr[0, :-1], nr[:-1, -1], nr[-1, :0:-1], nr[:0:-1, 0]])
            e = np.arange(len(rand))
            f = (e + 1) % len(rand)
            deep = p[rand] - np.array([0, 0.6, 0], F)
            o = len(p)
            T += [np.stack([rand, rand[f], o + e], 1), np.stack([rand[f], o + f, o + e], 1)]
            p, m, c = np.concatenate([p, deep]), np.concatenate([m, m[rand]]), np.concatenate([c, c[rand]])
            parts.append(((i, j), Part("climbing_ground", p, m, np.concatenate(T), None, c)))
    return parts


def _smooth(y, r):
    from scipy.ndimage import uniform_filter

    return uniform_filter(y, 2 * r + 1)
