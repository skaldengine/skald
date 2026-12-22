"""Oberfläche von Fels und Mauerwerk: Verwitterung, Fugen, Bruchkanten, Schnee"""

import numpy as np

from figure import solid
from ruine import IDENT
from sdf import F, V, noise, smin, st


def hsh(*a):
    x = sum(np.asarray(b, np.float64) * k for b, k in zip(a, (12.9898, 78.233, 37.719, 9.151)))
    return np.modf(np.abs(np.sin(x) * 43758.5453))[0].astype(F)


# ---------------------------------------------------------------- Naturstein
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


def schnee(lo=0.45, hi=0.85, s=0.9):
    return lambda P, N, C: C.__setitem__((slice(None), 1), st(lo, hi, N[:, 1] + noise(P, 5, 3, seed=9) * 0.35) * s)


def stein(f, lo, hi, h, mat="granit", col=None):
    return solid(f, lo, hi, h, IDENT, col=col or schnee(), mat=mat)


# ---------------------------------------------------------------- Mauerwerk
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


def bruch(p, s, a=0.10):
    return a * (noise(p, 2.2, 4, 0.6, seed=s) + 0.5 * np.abs(noise(p, 6, 2, seed=s + 1)))
