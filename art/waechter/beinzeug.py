"""Beinschienen, Knie und Stiefel"""

import numpy as np

from figure import mirror, part, plate, solid
from sdf import V, box, cone, ell, limb, noise, smax, smin, st
from .gestalt import R, TR, W_, dents, frost, wear


@part("f", "f_iron")
def beine():
    def f(p):
        q = mirror(p)
        x, y, z = q[:, 0], q[:, 1], q[:, 2]
        w = wear(p) + dents(p)
        s = limb(q, R.H, R.N, [(0, 0.128), (0.4, 0.118), (1, 0.090)]) + w
        s = s - 0.004 * np.exp(-(((x - R.H[0]) / 0.016) ** 2)) * (z < 0)
        reg = smax(smax(y - 0.855 + 0.9 * np.clip(R.H[0] - x, 0, 1), 0.560 - y, 0.01), z - 0.060, 0.01)
        d = plate(s, reg, 0.0055, 0.005, 0.007)
        k = ell(q, R.N + V(0, 0.01, -0.012), (0.086, 0.086, 0.098)) + w
        d = np.minimum(d, plate(k, smax(np.abs(y - R.N[1] - 0.01) - 0.058, z - 0.035, 0.01), 0.006, 0.0055, 0.008))
        d = smin(d, cone(q, R.N + V(0, 0.015, -0.105), R.N + V(0, 0.040, -0.165), 0.022, 0.0015), 0.014)
        fan = box(q, R.N + V(0.088, 0.01, 0.01), (0.008, 0.052, 0.050), 0.007)
        d = np.minimum(d, fan)
        g = limb(q, V(R.N[0], 0.44, 0), R.F, [(0, 0.090), (0.35, 0.090), (0.85, 0.066), (1, 0.074)]) + w
        g = g - 0.006 * np.exp(-(((x - R.F[0]) / 0.012) ** 2)) * (z < 0)
        d = np.minimum(d, plate(g, smax(0.105 - y, y - 0.445, 0.01), 0.0055, 0.0055, 0.008))
        for yy in (0.16, 0.40):
            d = np.minimum(d, plate(g - 0.004, np.abs(y - yy) - 0.011, 0.004, 0.002, 0.004))
        # Hüftplatten
        t = TR(p, 0.062 + 0.22 * np.clip(0.98 - y, 0, 1)) + w
        a = np.arctan2(x, -z)
        for i in range(3):
            d = np.minimum(
                d,
                plate(
                    t - 0.004 * i,
                    smax(
                        smax(np.abs(a - 1.05) - 0.50 + 0.04 * i, y - (0.985 - 0.055 * i), 0.01),
                        (0.905 - 0.060 * i) - y + 0.03 * np.abs(a - 1.05),
                        0.01,
                    ),
                    0.005,
                    0.005,
                    0.007,
                ),
            )
        # Schuhe aus Reifen
        fx = x - R.F[0] + (z + 0.02) * 0.12
        Q = np.stack([fx, y, z], 1)
        ft = smin(
            smin(
                ell(Q, (0, 0.070, 0.035), (0.060, 0.068, 0.070)), ell(Q, (0, 0.052, -0.09), (0.062, 0.052, 0.10)), 0.05
            ),
            cone(Q, (0, 0.035, -0.14), (0.004, 0.026, -0.235), 0.040, 0.010),
            0.035,
        )
        ft = ft + w - 0.003 * np.abs(np.sin(z * 62)) * (z < 0.02)
        return np.minimum(d, smax(ft, 0.004 - y, 0.006))

    def col(P, N, C):
        frost(P, N, C, 0.5)
        C[:, 1] = st(0.12, 0.0, P[:, 1] + noise(P, 25, 3, seed=2) * 0.06)

    return solid(
        f, (-0.34, -0.004, -0.28), (0.34, 1.0, 0.20), 0.0026, W_(["hips", "leg", "shin", "foot", "toe"], 0.035), col=col
    )
