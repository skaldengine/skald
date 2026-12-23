"""Bausteine für Modelle aus Stein und Holz, die in jedem Spiel gehen: Verwitterung, Mauerfugen, Quader, Fasern,
Farbunterschiede und fertige Teile ohne Knochen. Gerechnet wird mit Abstandsfeldern, siehe sdf.py."""

import figure  # noqa: F401  zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist
import numpy as np
from figure import solid
from sdf import F, V, box, ln, noise, smin, st

IDENT = lambda P: (np.zeros((len(P), 4), np.uint8), np.tile(V(1, 0, 0, 0), (len(P), 1)))


def hsh(*a):
    x = sum(np.asarray(b, np.float64) * k for b, k in zip(a, (12.9898, 78.233, 37.719, 9.151)))
    return np.modf(np.abs(np.sin(x) * 43758.5453))[0].astype(F)


def rau(d, p, s, a=0.03):
    """Verwitterung: große Dellen, Schieferung, Abplatzungen, Korn"""
    n = noise(p, 1.3, 3, seed=s)
    w = p + 0.12 * np.stack(
        [noise(p, 2.1, 2, seed=s + 1), noise(p, 2.1, 2, seed=s + 2), noise(p, 2.1, 2, seed=s + 3)], 1
    )
    lay = noise(w, V(1.2, 9, 1.2), 3, seed=s + 4)
    chip = np.clip(np.abs(noise(w, 4.2, 2, seed=s + 5)) - 0.10, 0, 0.35)
    return (
        d
        + a * n
        + a * 0.55 * np.clip(lay, -0.2, 0.6)
        - a * 1.1 * chip
        + a * 0.22 * noise(p, 13, 3, seed=s + 6)
        + 0.0022 * noise(p, 60, 2, seed=s + 7)
    )


def quader(d, u, y, s, cu=0.62, cy=0.36, tief=0.030):
    """Fugen und je Stein eigener Versatz. u läuft entlang der Mauer"""
    j = np.floor(y / cy)
    uu = u / cu + 0.5 * (j % 2) + 0.23 * np.sin(j * 7.3 + s)
    i = np.floor(uu)
    fx = np.minimum(uu - i, 1 - uu + i) * cu
    fy = np.minimum(y / cy - j, 1 - y / cy + j) * cy
    e = -smin(-np.minimum(fx, fy) * 1.0, -np.minimum(fx, fy) * 1.0, 0.001)
    e = np.minimum(fx, fy)
    k = hsh(i, j, s)
    return d + tief * np.exp(-((e / 0.013) ** 2)) + 0.012 * np.exp(-((e / 0.045) ** 2)) + (k - 0.5) * 0.030, k


def schnee(lo=0.45, hi=0.85, s=0.9):
    return lambda P, N, C: C.__setitem__((slice(None), 1), st(lo, hi, N[:, 1] + noise(P, 5, 3, seed=9) * 0.35) * s)


def tube(P, R_, n, u0=0.0):
    """Schlauch entlang von Punkten P (M,3) mit Radien"""
    d = np.gradient(P, axis=0)
    d /= ln(d)[:, None]
    s = np.cross(d, V(0.3, 0.1, 1.0))
    s /= ln(s)[:, None]
    b = np.cross(d, s)
    a = np.linspace(0, 2 * np.pi, n + 1)
    c = np.cos(a), np.sin(a)
    N = s[:, None] * c[0][None, :, None] + b[:, None] * c[1][None, :, None]
    pos = P[:, None] + N * R_[:, None, None]
    L = np.concatenate([[0], np.cumsum(ln(np.diff(P, axis=0)))])
    uv = np.stack(np.broadcast_arrays((a / (2 * np.pi) * max(0.35, 2 * np.pi * R_.max()))[None], L[:, None] + u0), -1)
    i = np.arange((len(P) - 1) * (n + 1)).reshape(-1, n + 1)[:, :-1].ravel()
    w = n + 1
    T = np.concatenate([np.stack([i, i + w, i + w + 1], 1), np.stack([i, i + w + 1, i + 1], 1)])
    q = pos.reshape(-1, 3)
    m = N.reshape(-1, 3)
    k = np.cross(q[T[:, 1]] - q[T[:, 0]], q[T[:, 2]] - q[T[:, 0]])
    T = T if (k * m[T[:, 0]]).sum() > 0 else T[:, ::-1]
    return q.astype(F), m.astype(F), T, uv.reshape(-1, 2).astype(F)


# ---------------------------------------------------------------- Holz
ab = np.abs
N9 = lambda p: np.full(len(p), 9.0, F)


def X(p):
    return p[:, 0], p[:, 1], p[:, 2]


def bx(p, lo, hi, r=0.0):
    """Quader zwischen zwei Ecken"""
    lo, hi = V(*lo), V(*hi)
    return box(p, (lo + hi) / 2, (hi - lo) / 2 - r, r)


def maser(p, ax, s=0, a=0.004):
    """Holzfasern entlang einer Achse"""
    k = [34.0, 34.0, 34.0]
    k[ax] = 1.6
    g = [120.0, 120.0, 120.0]
    g[ax] = 5.0
    return a * noise(p, V(*k), 3, seed=s) + a * 0.35 * noise(p, V(*g), 2, seed=s + 1)


def fuge(u, b, w=0.005):
    """Rille alle b Meter, 1 in der Fuge"""
    g = np.mod(u, b)
    return np.exp(-((np.minimum(g, b - g) / w) ** 2))


def tl(f, lo, hi, h, mat, col=None):
    return solid(f, lo, hi, h, IDENT, mat=mat, col=col)


def varia(a=0.5, b=0.5, f=1.3):
    def c(P, N, C):
        C[:, 2] = np.clip(a + b * noise(P, f, 2, seed=8), 0, 1)
        C[:, 1] = 0.85 * st(0.55, 0.9, N[:, 1])

    return c
