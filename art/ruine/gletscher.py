"""Großschwert "Gletscher" des Frostwächters: Klinge entlang +x, flach nach oben"""

import numpy as np

from figure import part, solid
from sdf import V, box, crystal, cyl, noise, poly, rot, smax, smin, st, uni
from .gestein import IDENT


class NoRig:
    @staticmethod
    def bones():
        return []


def one(fig, mat):
    return part(fig, mat)


def blade_w(x):
    return 0.062 + 0.018 * np.sin(x * 5.1) + 0.012 * st(1.0, 1.35, x) - 0.074 * st(1.38, 1.62, x)


@one("k", "f_iron")
def klinge():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        w = blade_w(x) * (1 + 0.05 * noise(np.stack([x * 9, 0 * x, np.sign(z) * 3], 1), 1, 3))
        t = 0.0165 - 0.006 * x / 1.6
        k = np.abs(z) / np.maximum(w, 0.004)
        d = np.maximum(np.abs(y) - t * np.clip(1.25 - k**2 * 1.25, 0, 1), (np.abs(z) - w) * 0.8)
        d = smax(d, smax(0.05 - x, x - 1.62, 0.01), 0.006)
        g = np.exp(-((z / 0.013) ** 2)) * st(0.10, 0.16, x) * st(1.30, 1.18, x)
        d = d + 0.005 * g
        r = (np.abs(((x * 13) % 1) - 0.5) < 0.16) | (np.abs(((x * 13 + z * 22) % 1) - 0.5) < 0.10)
        d = d + 0.0025 * r * g
        d = d + noise(p, 22, 3) * 0.0022 * (1 - g) - 0.004 * np.clip(noise(p, V(30, 8, 30), 1, seed=3) - 0.5, 0, 1)
        # Parierstange aus Stahlhaken
        for s in (-1, 1):
            d = smin(
                d,
                poly(
                    p * V(1, 1, s),
                    [(0.035, 0, 0), (0.030, 0, 0.10), (0.075, 0, 0.175), (0.150, 0, 0.195)],
                    [0.026, 0.021, 0.015, 0.002],
                ),
                0.012,
            )
        d = smin(d, box(p, (0.035, 0, 0), (0.034, 0.026, 0.050), 0.010), 0.01)
        return smin(d, box(p, (-0.44, 0, 0), (0.028, 0.026, 0.028), 0.010, rot("x", 45)), 0.006)

    return solid(
        f,
        (-0.49, -0.05, -0.22),
        (1.66, 0.05, 0.22),
        0.0019,
        IDENT,
        col=lambda P, N, C: C.__setitem__(
            (slice(None), 3),
            0.75 * st(0.45, 0.8, noise(P, 9, 4, 0.6, seed=4) * 0.5 + 0.5 + 0.3 * st(0.6, 1.6, P[:, 0])),
        ),
    )


@one("k", "f_leder")
def griff():
    return solid(
        lambda p: (
            cyl(p, (-0.425, 0, 0), (0.012, 0, 0), 0.0175)
            - 0.0022 * np.abs(np.sin(p[:, 0] * 150 + np.arctan2(p[:, 2], p[:, 1])))
            + noise(p, 60, 2) * 0.0008
        ),
        (-0.45, -0.03, -0.03),
        (0.03, 0.03, 0.03),
        0.0011,
        IDENT,
    )


@one("k", "f_ice")
def eisschneide():
    r = np.random.RandomState(3)
    L = []
    for s in (-1, 1):
        for x in np.arange(0.16, 1.50, 0.035):
            L.append(
                (
                    V(x, r.uniform(-0.006, 0.006), s * (blade_w(np.array([x]))[0] - 0.012)),
                    V(r.uniform(0.5, 1.5), r.normal(0, 0.12), s * 1.0),
                    r.uniform(0.022, 0.060) * (1 + 0.5 * (x > 1.0)),
                    r.uniform(0.007, 0.013),
                    r.uniform(0, 6),
                )
            )
    for k in range(5):
        L.append(
            (
                V(1.46 + 0.03 * k, 0, r.uniform(-0.02, 0.02)),
                V(1, r.normal(0, 0.1), r.normal(0, 0.15)),
                r.uniform(0.10, 0.20),
                0.014,
                k,
            )
        )
    return solid(
        lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 50, 2) * 0.0008,
        (0.10, -0.05, -0.20),
        (1.85, 0.05, 0.20),
        0.0017,
        IDENT,
    )


@one("k", "f_glut")
def runen():
    return solid(
        lambda p: np.maximum(
            np.maximum(np.abs(p[:, 1]) - 0.0085, np.abs(p[:, 2]) - 0.0095), np.abs(p[:, 0] - 0.67) - 0.52
        ),
        (0.14, -0.02, -0.02),
        (1.2, 0.02, 0.02),
        0.0022,
        IDENT,
    )
