"""Bausteine aus Holz: Quader, Fasern, Fugen, Farbunterschiede, fertige Teile ohne Knochen"""

import numpy as np

from figure import solid
from ruine import IDENT
from sdf import F, V, box, noise, st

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
