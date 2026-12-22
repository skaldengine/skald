"""Hose und Stiefel"""

import numpy as np

from figure import mirror, part, plate, solid
from sdf import V, ell, limb, noise, smax, smin, st
from .gestalt import R, TR, W_, folds


@part("w", "w_pants")
def hose():
    def f(p):
        q = mirror(p)
        d = smin(
            limb(q, R.H + V(-0.005, 0.02, 0), R.N, [(0, 0.098), (0.35, 0.088), (0.8, 0.066), (1, 0.064)]),
            limb(q, R.N, R.F, [(0, 0.064), (0.3, 0.060), (1, 0.045)]),
            0.03,
        )
        d = smin(d, TR(p, 0.002), 0.03)
        d = np.maximum(d, p[:, 1] - 1.0)
        return (
            d
            + folds(q, R.N, V(0, 1, 0), 85, 0.0045, 0.10)
            + folds(q, R.H - V(0, 0.06, 0), V(0.1, 1, 0), 60, 0.004, 0.08)
            + noise(p, V(20, 9, 20), 2, seed=6) * 0.003
            + noise(p, 60, 2) * 0.0008
        )

    return solid(f, (-0.23, 0.22, -0.15), (0.23, 1.0, 0.15), 0.0024, W_(["hips", "leg", "shin"], 0.08))


@part("w", "w_boot")
def stiefel():
    def f(p):
        q = mirror(p)
        x, y, z = q[:, 0], q[:, 1], q[:, 2]
        s = (
            limb(q, V(R.N[0], 0.40, 0), R.F, [(0, 0.070), (0.35, 0.066), (0.8, 0.052), (1, 0.053)])
            + noise(p, V(10, 24, 10), 2, seed=3) * 0.0035
            + folds(q, R.F + V(0, 0.035, 0), V(0, 1, 0), 150, 0.003, 0.04)
        )
        fx = x - R.F[0] + (z + 0.02) * 0.10
        Q = np.stack([fx, y, z], 1)
        ft = smin(
            ell(Q, (0, 0.060, 0.035), (0.044, 0.055, 0.055)),
            smin(
                ell(Q, (0, 0.045, -0.075), (0.047, 0.043, 0.085)),
                ell(Q, (0.004, 0.032, -0.135), (0.043, 0.030, 0.052)),
                0.04,
            ),
            0.04,
        )
        d = smin(smax(s, y - 0.41, 0.01), ft, 0.03)
        d = smax(d, 0.013 - y, 0.008)
        r = np.where(z < -0.02, 0.049 - 0.12 * np.clip(-z - 0.13, 0, 1), 0.043)
        sole = np.maximum(
            smax(
                np.sqrt((fx * 1.0) ** 2 + np.maximum(np.abs(z + 0.057) - 0.100, 0) ** 2) - r,
                np.abs(y - 0.009) - 0.0095,
                0.004,
            ),
            -99,
        )
        d = smin(d, sole, 0.002)
        for yy, w in ((0.13, 0.011), (0.335, 0.012)):
            d = np.minimum(d, plate(s - 0.003, np.abs(y - yy - 0.03 * z) - w, 0.0045, 0.0015, 0.003))
        d = np.minimum(d, plate(ft - 0.003, np.abs(z + 0.045 + 0.25 * (y - 0.05)) - 0.012, 0.004, 0.0015, 0.003))
        return d

    def col(P, N, C):
        C[:, 1] = st(0.10, 0.0, P[:, 1] + noise(P, 30, 3, seed=2) * 0.05) * 0.9

    return solid(f, (-0.19, -0.004, -0.21), (0.19, 0.43, 0.11), 0.0017, W_(["shin", "foot", "toe"], 0.05), col=col)
