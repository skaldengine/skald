"""Schal, Kopf, Augen und Kapuze"""

import numpy as np

from figure import mirror, part, plate, solid
from sdf import F, V, ball, box, cone, ell, ln, loc, noise, poly, rot, smax, smin, st, torus
from .gestalt import R, TR, W_


@part("w", "w_scarf")
def schal():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        hd = smin(
            ell(p, (0, 1.640, -0.006), (0.083, 0.108, 0.100)),
            cone(p, (0, 1.690, -0.086), (0, 1.643, -0.106), 0.010, 0.0195),
            0.028,
        )
        w = noise(p, V(9, 30, 9), 2, seed=4) * 0.0045
        wrap_ = plate(
            hd - 0.004 + w,
            smax(y - 1.662 - 0.10 * np.maximum(-z - 0.02, 0) + 0.018 * np.abs(x / 0.08), 1.53 - y, 0.01),
            0.007,
            0.002,
            0.006,
        )
        d = wrap_
        for i, (yy, r, t, rx, rz) in enumerate(
            ((1.478, 0.150, 0.027, 12, 4), (1.512, 0.126, 0.027, 4, -7), (1.545, 0.106, 0.022, 8, 9))
        ):
            M = rot("x", rx) @ rot("z", rz)
            q = loc(p, (0, yy, 0.004), M)
            a = np.arctan2(q[:, 2], q[:, 0])
            tw = np.sin(a * 3 + q[:, 1] * 160 + i * 2 + noise(p, 20, 2, seed=i) * 3) * 0.0032
            d = smin(d, torus(q, (0, 0, 0), r, t, None, (1.0, 0.92)) + tw + noise(p, 45, 2) * 0.0012, 0.010)
        e = poly(
            p,
            [(-0.045, 1.490, -0.150), (-0.075, 1.43, -0.186), (-0.082, 1.33, -0.180), (-0.090, 1.225, -0.166)],
            [0.020, 0.024, 0.026, 0.030],
        )
        L = p - V(-0.08, 0, -0.172)
        k = np.maximum(e, np.abs(L[:, 2] + 0.03 * (1.3 - y) + 0.006 * np.sin(L[:, 0] * 170)) - 0.0075)
        return smin(d, k, 0.012)

    return solid(
        f,
        (-0.20, 1.19, -0.22),
        (0.20, 1.72, 0.19),
        0.0016,
        W_(["chest", "neck", "head"], 0.07),
        env=lambda p: ell(p, (0, 1.64, 0), (0.08, 0.1, 0.09)),
    )


@part("w", "w_skin")
def kopf():
    def f(p):
        q = mirror(p)
        d = smin(
            ell(p, (0, 1.690, 0.008), (0.074, 0.088, 0.092)), ell(p, (0, 1.640, -0.030), (0.056, 0.078, 0.062)), 0.05
        )
        d = smin(d, ell(q, (0.034, 1.648, -0.066), (0.024, 0.018, 0.018)), 0.02)
        d = smin(d, box(p, (0, 1.692, -0.084), (0.042, 0.006, 0.006), 0.005), 0.018)
        d = smax(d, -ell(q, (0.031, 1.674, -0.096), (0.018, 0.012, 0.016)), 0.010)
        d = smin(d, cone(p, (0, 1.684, -0.088), (0, 1.645, -0.108), 0.0065, 0.0115), 0.012)
        d = smin(d, ell(q, (0.031, 1.6735, -0.0800), (0.0145, 0.0125, 0.0125)), 0.003)
        E = q - V(0.031, 1.6738, -0.0835)
        slit = ell(E, (0, -0.0008, -0.010), (0.0116, 0.0040, 0.014), rot("z", 7))
        lid = smax(np.abs(ball(E, (0, 0, 0), 0.0119)) - 0.0011, -slit, 0.0008)
        d = smin(d, smax(lid, E[:, 2], 0.001), 0.0025)
        d = smin(
            d,
            poly(
                q,
                [(0.010, 1.6850, -0.0965), (0.028, 1.6905, -0.0950), (0.047, 1.6900, -0.0820)],
                [0.0040, 0.0046, 0.0024],
            ),
            0.006,
        )
        return d + noise(p, 120, 2) * 0.00035

    return solid(f, (-0.09, 1.55, -0.13), (0.09, 1.79, 0.11), 0.0012, W_(["neck", "head"], 0.05))


@part("w", "w_eye")
def augen():
    def col(P, N, C):
        C[:, 3] = st(0.0072, 0.0046, ln((mirror(P) - V(0.031, 1.6734, -0.0943)) * V(1, 1, 0.2)))

    return solid(
        lambda p: ball(mirror(p), (0.031, 1.6738, -0.0835), 0.0108),
        (-0.05, 1.655, -0.10),
        (0.05, 1.69, -0.07),
        0.0005,
        W_(["head"]),
        col=col,
    )


def hood_d(p, off=0.0):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    h = ell(p, (0, 1.688, 0.002), (0.104 + off, 0.124 + off, 0.146 + off))
    h = smin(h, ell(p, (0, 1.735, 0.095), (0.060 + off, 0.070 + off, 0.085 + off)), 0.06)
    n = cone(p, (0, 1.63, 0.025), (0, 1.47, 0.025), 0.098 + off, 0.110 + off)
    h = smin(h, n, 0.05)
    q = mirror(p)
    s = smin(TR(p, 0.036 + off), ball(q, R.A + V(-0.02, 0.005, 0), 0.092 + off), 0.05)
    return smin(h, s, 0.055)


@part("w", "w_cloak")
def kapuze():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        th = np.arctan2(x, z)
        w = (
            noise(p, V(7, 15, 7), 2, seed=21) * 0.007
            + np.sin(th * 11 + noise(p, 6, 2, seed=3) * 4) * 0.0045 * st(1.58, 1.42, y)
            + np.sin((y - z * 0.5) * 95 + noise(p, 9, 2) * 5) * 0.0028 * st(1.66, 1.56, y) * st(1.46, 1.54, y)
            + noise(p, 60, 2) * 0.0008
        )
        d = hood_d(p) + w
        face = ell(p, (0, 1.632, -0.15), (0.074, 0.092, 0.135))
        hem = (
            1.392
            + 0.022 * np.cos(th * 2)
            + noise(np.stack([th * 4, 0 * th, 0 * th], 1), 1, 3, seed=7) * 0.012
            + 0.05 * st(0.0, -0.12, z)
            - y
        )
        reg = smax(
            smax(hem, -face, 0.015),
            np.where((z < 0) & (y < 1.60), 0.007 + 0.05 * np.clip(1.47 - y, 0, 1) - np.abs(x), -1.0),
            0.006,
        )
        return plate(d, reg, 0.0040, 0.0028, 0.005)

    def col(P, N, C):
        C[:, 1] = st(0.55, 0.95, N[:, 1] + noise(P, 18, 3, seed=5) * 0.5) * 0.55

    def wt(P):
        # Kapuze folgt dem Kopf weich: Drehung verteilt sich über den ganzen Hals
        n = len(P)
        one = lambda b: (
            np.tile(np.array([R.i[b], 0, 0, 0], np.uint8), (n, 1)),
            np.tile(np.array([1, 0, 0, 0], F), (n, 1)),
        )
        y = P[:, 1] - 0.25 * np.maximum(P[:, 2], 0)
        return R.blend(
            R.blend(R.weights(P, ["chest", "clav", "arm"], 0.075), one("neck"), st(1.47, 1.58, y)),
            one("head"),
            st(1.53, 1.66, y),
        )

    return solid(
        f,
        (-0.31, 1.30, -0.17),
        (0.31, 1.86, 0.24),
        0.0020,
        wt,
        env=lambda p: np.minimum(hood_d(p) + 0.02, TR(p, 0.02)),
        col=col,
    )
