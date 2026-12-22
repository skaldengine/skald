"""Maße des Frostwächters, Knochen von Umhang, Rock und Schurz, Gewichte, Dellen und Reif"""

import numpy as np

from figure import Rig, trunk
from sdf import F, V, limb, noise, st

R = Rig(sh=(0.262, 1.500, 0.02), arm=(0.315, 0.290), hip=0.125, head=1.600, chest=1.27, neck=1.53)
TR = trunk(
    [
        (0.80, 0.180, 0.130, 0.0),
        (0.92, 0.192, 0.135, 0.0),
        (1.02, 0.172, 0.122, 0.004),
        (1.12, 0.168, 0.120, 0.010),
        (1.26, 0.208, 0.146, 0.018),
        (1.38, 0.236, 0.156, 0.022),
        (1.47, 0.222, 0.138, 0.024),
        (1.52, 0.150, 0.105, 0.022),
        (1.56, 0.085, 0.078, 0.016),
        (1.62, 0.068, 0.068, 0.01),
    ]
)
TOP = ["hips", "spine", "chest", "neck", "clav", "arm"]
W_ = lambda names, k=0.06: lambda P: R.weights(P, names, k)


def sheet_uv(c, r):
    return np.repeat(np.linspace(0, 1, c), r + 1), np.tile(np.linspace(0, 1, r + 1), c)


def cape_pos(u, v, folds=True):
    a = (u - 0.5) * 2
    th = a * (1.60 - 0.40 * st(0, 0.5, v))
    w = st(0, 0.35, v)
    r = 0.235 + 0.17 * w + 0.10 * v
    y = 1.505 - 0.05 * a**2 * (1 - w) - 1.20 * v
    x = np.sin(th) * r * 1.12
    z = np.cos(th) * r * 0.86 + 0.035 + 0.05 * v
    if folds:
        s = noise(np.stack([u * 3, v * 1.2, 0 * u], 1), 1, 2, seed=15)
        k = st(0.02, 0.5, v) * (0.016 + 0.022 * v)
        f = np.cos(u * 2 * np.pi * 7 + s * 3.5 + v) + 0.35 * np.cos(u * 2 * np.pi * 17 + s * 6)
        e = (
            noise(np.stack([u * 22, v * 26, 0 * u], 1), 1, 3, seed=16) * 0.004
            + noise(np.stack([u * 60, v * 70, 0 * u], 1), 1, 2, seed=8) * 0.0013
        )
        x = x + np.sin(th) * (f * k + e)
        z = z + np.cos(th) * (f * k + e)
    return np.stack([x, y, z], 1).astype(F)


CC, CR = 7, 6
R.sheet("cape", "chest", cape_pos(*sheet_uv(CC, CR), False).reshape(CC, CR + 1, 3))
SC, SR = 12, 3


def ring(th, v):
    r = 0.205 + 0.075 * v
    return np.stack([np.sin(th) * r * 1.02, 1.0 - 0.40 * v, -np.cos(th) * r * 0.80], 1).astype(F)


R.sheet(
    "skirt",
    "hips",
    ring(np.repeat(np.arange(SC) / SC * 2 * np.pi, SR + 1), np.tile(np.linspace(0, 1, SR + 1), SC)).reshape(
        SC, SR + 1, 3
    ),
)


def tab_pos(u, v, folds=True):
    x = (u - 0.5) * (0.215 + 0.05 * v)
    y = 1.005 - 0.62 * v
    z = -(0.176 + 0.055 * st(0, 0.6, v) + 0.02 * v) + x * x * 1.1
    if folds:
        z = (
            z
            + np.cos(u * 2 * np.pi * 3.2 + noise(np.stack([u * 2, v * 2, 0 * u], 1), 1, 2) * 2)
            * 0.010
            * st(0.05, 0.5, v)
            + noise(np.stack([u * 20, v * 50, 0 * u], 1), 1, 3, seed=4) * 0.0025
        )
    return np.stack([x, y, z], 1).astype(F)


R.sheet("tab", "hips", tab_pos(*sheet_uv(3, 4), False).reshape(3, 5, 3))


def arm(p, prof):
    return limb(p, R.A - R.d * 0.02, R.W, prof)


def wear(p):
    return noise(p, 13, 3, seed=31) * 0.0022 + noise(p, 55, 2, seed=32) * 0.0007


def dents(p):
    return 0.004 * np.clip(noise(p, 21, 1, seed=33) - 0.45, 0, 1) + 0.0016 * st(
        0.965, 1, 1 - np.abs(noise(p, V(9, 38, 11), 1, seed=34))
    )


def frost(P, N, C, a=0.5):
    C[:, 3] = a * st(0.52, 0.80, noise(P, 8, 4, 0.6, seed=40) * 0.5 + 0.5 + 0.18 * N[:, 1])
