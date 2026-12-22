"""Schultern, Arme und Fäuste"""

import numpy as np

from figure import hand, mirror, part, plate, solid
from sdf import V, box, cone, ell, limb, look, noise, smax, smin, torus
from .gestalt import R, TR, W_, dents, frost, wear


@part("f", "f_iron")
def schultern():
    def f(p):
        q = mirror(p)
        big = np.where(p[:, 0] > 0, 1.0, 0.93)[:]
        q2 = (q - R.A) / big[:, None] + R.A
        h = (q2 - R.A) @ R.d
        d = None
        up = V(0.8, 0.6, 0)
        for i in range(5):
            c = R.A + R.d * (-0.012 + 0.046 * i) + V(0.010, 0, 0)
            r = 0.158 - 0.012 * i
            s = ell(q2, c, (r, r * 0.94, r * 1.02), None) + wear(p) + dents(p)
            reg = smax(
                smax(
                    -(h + 0.115 - 0.050 * i) if i else -(h + 0.17),
                    h - 0.022 - 0.050 * i - 0.012 * np.cos(np.arctan2(q2[:, 2], (q2 - R.A) @ up) * 2),
                    0.006,
                ),
                R.A[0] - 0.090 - q2[:, 0],
                0.012,
            )
            k = plate(s, reg, 0.0055, 0.0055, 0.008)
            d = k if d is None else np.minimum(d, k)
        # Wulst und Dornen
        a = np.arctan2(q2[:, 2], (q2 - R.A) @ up)
        d = smin(
            d, torus(q2, R.A + V(-0.035, 0.055, 0), 0.150, 0.010, look((0.55, 0.83, 0))) + 0.004 * np.cos(a * 30), 0.006
        )
        for zz, L in ((-0.075, 0.085), (0, 0.12), (0.075, 0.085)):
            c = R.A + V(0.075, 0.125 - abs(zz) * 0.25, zz)
            d = smin(d, cone(q2, c, c + V(0.62, 0.78, zz * 4) * L, 0.020, 0.0015), 0.012)
        return d * big

    return solid(
        f,
        (-0.62, 1.20, -0.20),
        (0.62, 1.80, 0.24),
        0.0025,
        W_(["clav", "arm"], 0.05),
        env=lambda p: TR(p, 0.03),
        col=lambda P, N, C: frost(P, N, C, 0.7),
    )


@part("f", "f_iron")
def arme():
    a, b = R.E + R.d * 0.035, R.W + R.d * 0.012
    L = np.linalg.norm(b - a)

    def f(p):
        q = mirror(p)
        h = (q - a) @ R.d
        o = -((q - a) @ R.inw)
        th = np.arctan2(q[:, 2], o)
        s = limb(q, a, b, [(0, 0.082), (0.35, 0.080), (0.8, 0.062), (1, 0.074)]) + wear(p) + dents(p)
        s = s - 0.0028 * np.exp(-((np.abs(np.abs(th) - 0.75) / 0.10) ** 2))
        d = plate(s, smax(-h, h - L, 0.01), 0.0055, 0.0055, 0.008)
        for t in (0.08, 0.72):
            d = np.minimum(d, plate(s - 0.004, np.abs(h - L * t) - 0.011, 0.004, 0.002, 0.004))
        # Ellbogen: Kachel mit Fächer
        e = q - R.E
        k = ell(q, R.E - R.inw * 0.004, (0.086, 0.080, 0.090), None) + wear(p)
        d = np.minimum(d, plate(k, smax(np.abs(e @ R.d) - 0.052, (e @ R.inw) - 0.030, 0.01), 0.0055, 0.005, 0.007))
        d = np.minimum(
            d,
            box(e, -R.inw * 0.060 + V(0, 0, 0), (0.060, 0.010, 0.062), 0.008, np.stack([R.d, -R.inw, V(0, 0, 1)], 1))
            + 0.004 * np.cos(np.arctan2(e[:, 2], e @ R.d) * 9) * 0,
        )
        d = smin(d, cone(q, R.E - R.inw * 0.070, R.E - R.inw * 0.135 + R.d * -0.02, 0.020, 0.0015), 0.012)
        # Oberarm
        u = (q - R.A) @ R.d
        d = np.minimum(
            d,
            plate(
                limb(q, R.A, R.E, [(0, 0.100), (1, 0.082)]) + wear(p),
                smax(0.155 - u, u - 0.268, 0.006),
                0.005,
                0.0045,
                0.006,
            ),
        )
        return d

    return solid(
        f,
        (-0.74, 0.88, -0.12),
        (0.74, 1.42, 0.15),
        0.0022,
        W_(["arm", "fore", "hand"], 0.035),
        col=lambda P, N, C: frost(P, N, C, 0.55),
    )


@part("f", "f_iron")
def faeuste():
    def f(p):
        q = mirror(p)
        q = R.W + (q - R.W) / 1.22
        return hand(R, q, 1.12, True) * 1.22 + noise(p, 50, 2) * 0.0008

    return solid(
        f,
        (-0.80, 0.74, -0.12),
        (0.80, 1.02, 0.13),
        0.0017,
        W_(["hand", "fingers"], 0.03),
        col=lambda P, N, C: frost(P, N, C, 0.3),
    )
