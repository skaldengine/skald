"""Kachelbares Rauschen, Zellen, Unschärfe und weiche Übergänge"""

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

F = np.float32


class Tile:
    def __init__(s, n, seed):
        s.n = n
        s.seed = seed
        s.v, s.u = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n, indexing="ij")
        s.u = s.u.astype(F)
        s.v = s.v.astype(F)

    def perlin(s, fx, fy, seed, u=None, v=None):
        u = s.u if u is None else u
        v = s.v if v is None else v
        g = np.random.RandomState(s.seed * 977 + seed).uniform(0, 2 * np.pi, (fy, fx))
        gx, gy = np.cos(g).astype(F), np.sin(g).astype(F)
        x = u * fx
        y = v * fy
        x0 = np.floor(x)
        y0 = np.floor(y)
        dx = x - x0
        dy = y - y0
        x0 = x0.astype(np.int32)
        y0 = y0.astype(np.int32)
        w = lambda t: t * t * t * (t * (t * 6 - 15) + 10)
        wx = w(dx)
        wy = w(dy)
        r = 0
        for j in (0, 1):
            for i in (0, 1):
                a = (y0 + j) % fy
                b = (x0 + i) % fx
                r = r + (wx if i else 1 - wx) * (wy if j else 1 - wy) * (gx[a, b] * (dx - i) + gy[a, b] * (dy - j))
        return r * 1.55

    def fbm(s, f, oct=5, gain=0.5, seed=0, mode=None, u=None, v=None):
        fx, fy = f if isinstance(f, tuple) else (f, f)
        r = 0
        a = 1
        t = 0
        for o in range(oct):
            if max(fx, fy) > s.n / 2.5:
                break
            q = s.perlin(int(fx), int(fy), seed * 31 + o, u, v)
            if mode == "ridge":
                q = 1 - 2 * np.abs(q)
            elif mode == "billow":
                q = 2 * np.abs(q) - 0.5
            r = r + a * q
            t += a
            a *= gain
            fx *= 2
            fy *= 2
        return r / t

    def warp(s, f, amt, seed=0, oct=3):
        """verzerrte Koordinaten, weiterhin periodisch"""
        return (s.u + amt * s.fbm(f, oct, seed=seed + 501)) % 1, (s.v + amt * s.fbm(f, oct, seed=seed + 502)) % 1

    def worley(s, fx, fy=None, seed=0, jitter=1.0, u=None, v=None):
        """F1, F2 (in Zellgrößen), Zufallswert je Zelle"""
        fy = fy or fx
        r = np.random.RandomState(s.seed * 131 + seed)
        u = s.u if u is None else u
        v = s.v if v is None else v
        j, i = np.meshgrid(np.arange(fy), np.arange(fx), indexing="ij")
        p = np.stack(
            [
                (i.ravel() + 0.5 + (r.rand(fx * fy) - 0.5) * jitter) % fx,
                (j.ravel() + 0.5 + (r.rand(fx * fy) - 0.5) * jitter) % fy,
            ],
            1,
        )
        q = np.stack([(u * fx).ravel() % fx, (v * fy).ravel() % fy], 1)
        d, k = cKDTree(p, boxsize=[fx + 1e-6, fy + 1e-6]).query(q, 2, workers=4)
        return (
            d[:, 0].reshape(s.n, s.n).astype(F),
            d[:, 1].reshape(s.n, s.n).astype(F),
            r.rand(fx * fy)[k[:, 0]].reshape(s.n, s.n).astype(F),
        )

    def facetten(s, fx, fy, seed, kipp=1.0, u=None, v=None):
        """Bruchflächen: jede Zelle ist eine eigene schräge Ebene. Gibt Höhe, Rand (0 = Kante), Zufall"""
        r = np.random.RandomState(s.seed * 313 + seed)
        u = s.u if u is None else u
        v = s.v if v is None else v
        j, i = np.meshgrid(np.arange(fy), np.arange(fx), indexing="ij")
        p = np.stack([(i.ravel() + r.rand(fx * fy)) % fx, (j.ravel() + r.rand(fx * fy)) % fy], 1)
        q = np.stack([(u * fx).ravel() % fx, (v * fy).ravel() % fy], 1)
        d, k = cKDTree(p, boxsize=[fx + 1e-6, fy + 1e-6]).query(q, 2, workers=4)
        o = q - p[k[:, 0]]
        o[:, 0] -= fx * np.round(o[:, 0] / fx)
        o[:, 1] -= fy * np.round(o[:, 1] / fy)
        g = r.normal(size=(fx * fy, 2)) * kipp
        c = r.rand(fx * fy)
        sh = (s.n, s.n)
        return (
            ((g[k[:, 0]] * o).sum(1) + c[k[:, 0]]).reshape(sh).astype(F),
            (d[:, 1] - d[:, 0]).reshape(sh).astype(F),
            c[k[:, 0]].reshape(sh).astype(F),
        )

    def blur(s, a, r):
        return gaussian_filter(a, r * s.n / 2048, mode="wrap")

    def scratches(s, count, length, width, seed=0, angle=None, spread=3.2):
        """feine Kratzer als Linien mit weichem Rand"""
        r = np.random.RandomState(s.seed * 17 + seed)
        a = np.zeros((s.n, s.n), F)
        for _ in range(count):
            L = length * r.uniform(0.3, 1.4) * s.n
            th = (angle if angle is not None else 0) + r.uniform(-spread, spread) / 2
            m = int(L * 1.5) + 2
            t = np.linspace(0, 1, m)
            bend = r.normal() * 0.12
            x = r.uniform(0, s.n) + np.cos(th + bend * t) * L * t
            y = r.uniform(0, s.n) + np.sin(th + bend * t) * L * t
            amp = np.sin(t * np.pi) ** 0.6 * r.uniform(0.25, 1)
            a[y.astype(int) % s.n, x.astype(int) % s.n] = np.maximum(a[y.astype(int) % s.n, x.astype(int) % s.n], amp)
        return np.clip(gaussian_filter(a, width * s.n / 2048, mode="wrap") * width * 2.6, 0, 1)


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def lerp(a, b, t):
    a = np.asarray(a, F)
    b = np.asarray(b, F)
    t = np.asarray(t, F)
    if a.ndim == 1 or b.ndim == 1 or a.ndim == 3:
        t = t[..., None]
    return a + (b - a) * t


def rng01(a):
    lo, hi = np.percentile(a, [0.2, 99.8])
    return np.clip((a - lo) / (hi - lo), 0, 1).astype(F)
