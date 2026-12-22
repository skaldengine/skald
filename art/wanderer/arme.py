"""Armschienen, Schnallen und Hände"""

import numpy as np

from figure import hand, mirror, part, plate, solid
from sdf import V, ball, box, cone, ell, limb, loc, noise, smax, smin
from .gestalt import R, W_, folds


@part("w", "w_leather")
def armschienen():
    a, b = R.E + R.d * 0.045, R.W - R.d * 0.012
    L = np.linalg.norm(b - a)

    def f(p):
        q = mirror(p)
        h = (q - a) @ R.d
        d = limb(q, a, b, [(0, 0.057), (0.4, 0.053), (1, 0.042)])
        d = d + noise(p, 40, 2) * 0.0008
        o = -((q - a) @ R.inw)
        s = plate(d, smax(-h, h - L, 0.01), 0.0045, 0.0035, 0.005)
        sp = np.abs(q[:, 2]) - 0.026 + 0.010 * np.abs(h / L - 0.5)
        s = np.minimum(
            s,
            plate(
                d - 0.005,
                smax(smax(-h + 0.012, h - L + 0.012, 0.01), np.where(o > 0, sp, 1), 0.01),
                0.0045,
                0.003,
                0.004,
            ),
        )
        for t in (0.16, 0.5, 0.84):
            s = np.minimum(s, plate(d - 0.0035, np.abs(h - L * t) - 0.0085, 0.003, 0.001, 0.003))
        return s

    return solid(f, (-0.60, 0.96, -0.09), (0.60, 1.22, 0.13), 0.0016, W_(["arm", "fore", "hand"], 0.04))


@part("w", "w_iron")
def schnallen():
    a, b = R.E + R.d * 0.045, R.W - R.d * 0.012
    L = np.linalg.norm(b - a)
    M = np.stack([V(0, 0, 1), R.d, -R.inw], 1)

    def f(p):
        q = mirror(p)
        d = None
        for t, r in ((0.16, 0.063), (0.5, 0.058), (0.84, 0.051)):
            c = a + R.d * L * t + V(0, 0, -r * 0.98)
            q2 = loc(q, c, np.stack([-R.inw, R.d, V(0, 0, -1)], 1))
            e = smax(
                box(q2, (0, 0, 0), (0.0105, 0.0115, 0.0022), 0.003),
                -box(q2, (0, 0, 0), (0.0065, 0.0075, 0.01), 0.002),
                0.0015,
            )
            e = np.minimum(e, cone(q2, (-0.009, 0, 0.001), (0.009, 0, 0.002), 0.0013, 0.0011))
            d = e if d is None else np.minimum(d, e)
        h = (q - a) @ R.d
        o = limb(q, a, b, [(0, 0.069), (0.4, 0.065), (1, 0.054)])
        s = -((q - a) @ R.inw)
        for t in (0.16, 0.5, 0.84):
            for z in (-0.018, 0.018):
                d = np.minimum(d, ball(q, a + R.d * L * t - R.inw * (0.0655 - 0.012 * t) + V(0, 0, z), 0.0042))
        # Schulterstück links aus drei Lamellen
        l = -p[:, 0]
        pl = p * V(-1, 1, 1)
        for i in range(3):
            c = R.A + R.d * (0.004 + 0.034 * i)
            k = ell(pl, c, (0.086 - 0.007 * i, 0.082 - 0.006 * i, 0.088 - 0.006 * i))
            hh = (pl - R.A) @ R.d
            d = np.minimum(
                d,
                plate(
                    k + noise(p, 26, 2) * 0.0008,
                    smax(
                        smax(-(hh + 0.045 - 0.036 * i), hh - 0.018 - 0.036 * i, 0.004), R.A[0] - 0.030 - pl[:, 0], 0.01
                    ),
                    0.0032,
                    0.0028,
                    0.004,
                ),
            )
        return d

    return solid(f, (-0.60, 0.96, -0.11), (0.60, 1.56, 0.13), 0.0013, W_(["clav", "arm", "fore", "hand"], 0.035))


@part("w", "w_glove")
def haende():
    def f(p):
        q = mirror(p)
        d = hand(R, q, 1.05)
        h = (q - R.W) @ R.d
        d = smin(d, limb(q, R.W - R.d * 0.035, R.W + R.d * 0.01, [(0, 0.034), (1, 0.031)]), 0.012)
        return d + noise(p, 70, 2) * 0.0006 + folds(q, R.W, R.d, 330, 0.0010, 0.018)

    return solid(f, (-0.66, 0.82, -0.08), (0.66, 1.06, 0.09), 0.0012, W_(["fore", "hand", "fingers"], 0.028))
