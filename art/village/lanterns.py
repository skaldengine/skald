import numpy as np

from sdf import V, box, noise, seg, smax
from .wood import X, down, grain, tl, varia


def glasslantern(o=(0, 0, 0), s=1.0):
    o = V(*o)

    def iron(p):
        q = (p - o) / s
        x, y, z = X(q)
        m = np.maximum(down(x), down(z))
        d = np.maximum(m - 0.092, down(y - 0.02) - 0.018)
        d = np.minimum(
            d, np.maximum(np.maximum(down(down(x) - 0.075), down(down(z) - 0.075)) - 0.0085, down(y - 0.15) - 0.13)
        )
        d = np.minimum(d, np.maximum(m - 0.095 + np.maximum(y - 0.29, 0) * 0.85, np.maximum(0.275 - y, y - 0.385)))
        d = np.minimum(d, np.sqrt((np.hypot(x, y - 0.425) - 0.036) ** 2 + z * z) - 0.006)
        return np.minimum(d, np.maximum(np.maximum(m - 0.079, down(y - 0.15) - 0.004), 0.064 - m)) * s

    def glass(p):
        q = (p - o) / s
        x, y, z = X(q)
        return np.maximum(np.maximum(down(x), down(z)) - 0.066, down(y - 0.155) - 0.118) * s

    def gl(P, N, C):
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = np.clip(1.15 - down((P[:, 1] - o[1]) / s - 0.13) * 4.5, 0.25, 1)

    b = V(0.12, 0.02, 0.12) * s
    return [
        tl(iron, o - b, o + b + V(0, 0.46, 0) * s, 0.0026 * s, "old_iron", varia()),
        tl(glass, o - b, o + b + V(0, 0.28, 0) * s, 0.006 * s, "lanternglass", gl),
    ]


def lantern():
    def f(p):
        x, y, z = X(p)
        d = np.maximum(np.hypot(x + 0.02 * np.sin(y * 2), z) - 0.075 + 0.008 * y, np.maximum(y - 2.75, -0.5 - y))
        d = np.minimum(d, box(p, (0.30, 2.52, 0), (0.42, 0.045, 0.04), 0.012))
        return np.minimum(d, seg(p, (0.0, 2.05, 0), (0.42, 2.50, 0))[0] - 0.032) + grain(p, 1, 3, 0.006)

    cap = lambda p: smax(np.hypot(p[:, 0], p[:, 2]) - 0.10, down(p[:, 1] - 2.80) - 0.06, 0.06) + 0.01 * noise(p, 12, 2)
    k = lambda p: np.minimum.reduce(
        [
            np.sqrt((np.hypot(p[:, 0] - 0.62, p[:, 1] - y0) - 0.020) ** 2 + p[:, 2] ** 2) - 0.005
            for y0 in (2.46, 2.425, 2.39)
        ]
    )
    return [
        tl(f, (-0.15, -0.5, -0.15), (0.8, 2.8, 0.15), 0.0065, "old_wood", varia()),
        tl(cap, (-0.2, 2.68, -0.2), (0.2, 2.95, 0.2), 0.010, "snowcover"),
        tl(k, (0.55, 2.34, -0.05), (0.7, 2.5, 0.05), 0.0028, "old_iron"),
    ] + glasslantern((0.62, 1.93, 0))


def handlantern():
    return glasslantern((0, -0.44, 0), 0.82)
