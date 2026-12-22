"""Maße des Wanderers, Knochen von Umhang und Rock, Gewichte"""

import numpy as np

from figure import Rig, mirror, trunk
from sdf import F, cone, limb, noise, smin, st, uni

R = Rig()
TR = trunk(
    [
        (0.80, 0.150, 0.112, 0.0),
        (0.90, 0.163, 0.118, 0.0),
        (0.96, 0.160, 0.115, 0.0),
        (1.05, 0.142, 0.101, 0.004),
        (1.12, 0.136, 0.098, 0.008),
        (1.24, 0.154, 0.112, 0.014),
        (1.34, 0.170, 0.118, 0.018),
        (1.41, 0.168, 0.108, 0.020),
        (1.46, 0.120, 0.088, 0.022),
        (1.50, 0.070, 0.066, 0.022),
        (1.56, 0.056, 0.058, 0.014),
    ]
)
TOP = ["hips", "spine", "chest", "neck", "clav", "arm"]


# Umhang: Winkel um den Körper, hinten = 0
def cape_pos(u, v, folds=True):
    a = (u - 0.5) * 2
    th = a * (1.92 - 0.62 * st(0, 0.5, v))
    w = st(0, 0.30, v)
    r = 0.188 + 0.215 * w + 0.095 * v
    y = 1.462 - 0.055 * np.abs(a) ** 2 * (1 - w) - 1.13 * v
    x = np.sin(th) * r * (1.12 - 0.10 * w)
    z = np.cos(th) * r * (0.88 + 0.05 * w) + 0.030 + 0.055 * v
    if folds:
        s = noise(np.stack([u * 3, v * 1.2, 0 * u], 1), 1, 2, seed=5)
        k = st(0.02, 0.5, v) * (0.014 + 0.020 * v)
        f = np.cos(u * 2 * np.pi * 8.5 + s * 3.2 + v * 1.3) + 0.35 * np.cos(u * 2 * np.pi * 19 + s * 6)
        e = (
            noise(np.stack([u * 22, v * 26, 0 * u], 1), 1, 3, seed=6) * 0.0035
            + noise(np.stack([u * 60, v * 70, 0 * u], 1), 1, 2, seed=8) * 0.0012
        )
        x = x + np.sin(th) * (f * k + e)
        z = z + np.cos(th) * (f * k + e)
    return np.stack([x, y, z], 1).astype(F)


CC, CR = 7, 6
g = cape_pos(np.repeat(np.linspace(0, 1, CC), CR + 1), np.tile(np.linspace(0, 1, CR + 1), CC), False).reshape(
    CC, CR + 1, 3
)
R.sheet("cape", "chest", g)
SC, SR = 10, 3


def skirt_ring(th, v):
    r = 0.172 + 0.085 * v
    return np.stack([np.sin(th) * r * 1.02, 1.0 - 0.44 * v, -np.cos(th) * r * 0.84], 1).astype(F)


g = skirt_ring(np.repeat(np.arange(SC) / SC * 2 * np.pi, SR + 1), np.tile(np.linspace(0, 1, SR + 1), SC)).reshape(
    SC, SR + 1, 3
)
R.sheet("skirt", "hips", g)


def arm_d(p, prof):
    return limb(p, R.A - R.d * 0.02, R.W + R.d * 0.0, prof)


def folds(p, c, ax, f, amp, k=0.09):
    """Stoffstauchung um ein Gelenk"""
    q = p - c
    h = q @ ax
    return amp * np.exp(-((h / k) ** 2)) * np.sin(h * f + noise(p, 14, 2, seed=2) * 5)


def body(p):
    q = mirror(p)
    return smin(TR(p, 0.006), arm_d(q, [(0, 0.066), (0.35, 0.056), (0.55, 0.050), (1, 0.036)]), 0.06)


def all_(p):
    q = mirror(p)
    return uni(body(p), cone(q, R.H, R.N, 0.09, 0.062), cone(q, R.N, R.F, 0.062, 0.05))


W_ = lambda names, k=0.07: lambda P: R.weights(P, names, k)
