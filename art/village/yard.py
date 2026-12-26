import numpy as np

from sdf import F, V, box, noise, poly, rot, seg, smax, st
from .wood import X, down, bx, joint, grain, tl, varia


def fence(s):
    r = np.random.RandomState(s)
    A = [(r.uniform(-0.03, 0.03), r.uniform(1.0, 1.25), r.uniform(-4, 4)) for _ in range(4)]
    B = [
        [
            (-1.62, y + r.uniform(-0.06, 0.06), r.uniform(-0.03, 0.03)),
            (0, y + r.uniform(-0.04, 0.04), 0.05 * r.choice([-1, 1])),
            (1.62, y + r.uniform(-0.06, 0.06), r.uniform(-0.03, 0.03)),
        ]
        for y in (0.30, 0.60, 0.90)
    ]

    def f(p):
        d = np.full(len(p), 9.0, F)
        for i, (z, h, n) in enumerate(A):
            x, y, zz = X((p - V(-1.5 + i, 0, z)) @ rot("z", n))
            d = np.minimum(d, np.maximum(np.hypot(x, zz) - 0.062, np.maximum(-0.5 - y, y - h + 0.6 * down(x))))
        d = d + grain(p, 1, s, 0.005)
        for L in B:
            d = np.minimum(d, poly(p, L, [0.047, 0.042, 0.036]) + grain(p, 0, s + 2, 0.005))
        return d

    def weiss(p):
        d = np.minimum.reduce([poly(p - V(0, 0.040, 0), L, [0.040, 0.036, 0.030]) for L in B])
        return d + 0.05 * st(0.0, 0.45, noise(p, 3.1, 3, seed=s)) + 0.004 * noise(p, 20, 2)

    return [
        tl(f, (-1.75, -0.5, -0.2), (1.75, 1.35, 0.2), 0.0070, "old_wood", varia()),
        tl(weiss, (-1.7, 0.2, -0.15), (1.7, 1.15, 0.15), 0.0085, "snowcover"),
    ]


def barrel():
    R = lambda y: 0.27 + 0.065 * (1 - ((y - 0.42) / 0.42) ** 2)

    def f(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        a = np.arctan2(z, x)
        d = np.maximum(r - R(y), down(y - 0.42) - 0.42) + 0.008 * joint(a * 0.3, np.pi / 30, 0.004)
        return np.maximum(d, -np.maximum(r - R(y) + 0.03, 0.80 - y)) + grain(p, 1, 2, 0.003)

    e = lambda p: np.minimum.reduce(
        [
            np.maximum(down(np.hypot(p[:, 0], p[:, 2]) - 0.006 - R(y0)) - 0.006, down(p[:, 1] - y0) - 0.022)
            for y0 in (0.07, 0.24, 0.60, 0.77)
        ]
    )
    s = lambda p: smax(np.hypot(p[:, 0], p[:, 2]) - 0.27, down(p[:, 1] - 0.86) - 0.05, 0.07) + 0.012 * noise(p, 7, 2)
    return [
        tl(f, (-0.4, -0.02, -0.4), (0.4, 0.9, 0.4), 0.0056, "old_wood", varia()),
        tl(e, (-0.4, 0, -0.4), (0.4, 0.85, 0.4), 0.0045, "old_iron"),
        tl(s, (-0.32, 0.75, -0.32), (0.32, 0.95, 0.32), 0.009, "snowcover"),
    ]


def crate():
    def f(p):
        x, y, z = X(p)
        b = np.maximum(np.maximum(down(x) - 0.42, down(z) - 0.30), down(y - 0.27) - 0.27)
        d = b + 0.014 + 0.012 * joint(y, 0.135, 0.004)
        n = (down(x) > 0.345).astype(int) + (down(z) > 0.225) + (down(y - 0.27) > 0.205)
        return np.where(n >= 2, np.minimum(d, b), d) + grain(p, 0, 5, 0.003)

    s = lambda p: (
        smax(np.maximum(down(p[:, 0]) - 0.42, down(p[:, 2]) - 0.30), down(p[:, 1] - 0.57) - 0.05, 0.07)
        + 0.014 * noise(p, 5, 2)
    )
    return [
        tl(f, (-0.5, -0.02, -0.4), (0.5, 0.62, 0.4), 0.0058, "old_wood", varia()),
        tl(s, (-0.5, 0.48, -0.38), (0.5, 0.66, 0.38), 0.010, "snowcover"),
    ]


def cart():
    def wheel(p, z0):
        x, y, z = p[:, 0], p[:, 1] - 0.62, p[:, 2] - z0
        r = np.hypot(x, y)
        g = np.mod(np.arctan2(y, x), np.pi / 5) - np.pi / 10
        d = np.minimum(
            np.maximum(down(r - 0.56) - 0.048, down(z) - 0.040), np.maximum(np.hypot(g * r, z) - 0.026, r - 0.55)
        )
        return np.minimum(d, np.maximum(r - 0.11, down(z) - 0.12))

    def f(p):
        x, y, z = X(p)
        d = np.minimum(wheel(p, 0.78), wheel(p, -0.78))
        d = np.minimum(d, np.maximum(np.hypot(x, y - 0.62) - 0.05, down(z) - 0.9))
        d = np.minimum(d, bx(p, (-1.25, 0.72, -0.62), (1.25, 0.78, 0.62)) + 0.010 * joint(z, 0.155, 0.004))
        for sz in (-1, 1):
            for yy in (0.92, 1.14):
                d = np.minimum(d, box(p, (0, yy, sz * 0.64), (1.27, 0.085, 0.018), 0.005))
            for xx in (-1.1, 0, 1.1):
                d = np.minimum(d, box(p, (xx, 1.0, sz * 0.675), (0.035, 0.30, 0.028), 0.006))
            d = np.minimum(d, seg(p, (-1.2, 0.70, sz * 0.45), (3.0, 0.42, sz * 0.34))[0] - 0.038)
        for sx in (-1, 1):
            d = np.minimum(d, box(p, (sx * 1.25, 1.0, 0), (0.018, 0.21, 0.62), 0.005))
        return d + grain(p, 0, 7, 0.003)

    e = lambda p: np.minimum(
        *[
            np.maximum(down(np.hypot(p[:, 0], p[:, 1] - 0.62) - 0.611) - 0.007, down(p[:, 2] - s * 0.78) - 0.043)
            for s in (-1, 1)
        ]
    )
    r = np.random.RandomState(5)
    K = [
        (
            V(
                r.uniform(-0.1, 0.1),
                0.88 + 0.17 * (i // 5) + r.uniform(0, 0.03),
                -0.46 + 0.23 * (i % 5) + 0.1 * ((i // 5) % 2),
            ),
            r.uniform(0.07, 0.105),
            r.uniform(0.8, 1.1),
        )
        for i in range(14)
    ]
    wood = lambda p: (
        np.minimum.reduce(
            [np.maximum(np.hypot(p[:, 1] - c[1], p[:, 2] - c[2]) - q, down(p[:, 0] - c[0]) - l) for c, q, l in K]
        )
        + 0.010 * noise(p, V(3, 22, 22), 3)
    )
    s = lambda p: smax(
        np.maximum(down(p[:, 0]) - 1.0, down(p[:, 2]) - 0.50),
        down(p[:, 1] - 1.30 - 0.10 * np.cos(p[:, 2] * 2.6)) - 0.07 - 0.05 * noise(p, 1.4, 3),
        0.10,
    )
    return [
        tl(f, (-1.4, -0.02, -1.0), (3.1, 1.4, 1.0), 0.0082, "old_wood", varia()),
        tl(e, (-0.7, -0.05, -0.9), (0.7, 1.3, 0.9), 0.0060, "old_iron"),
        tl(wood, (-1.3, 0.75, -0.7), (1.3, 1.45, 0.7), 0.0085, "blockwood", varia()),
        tl(s, (-1.15, 1.1, -0.7), (1.15, 1.6, 0.7), 0.014, "snowcover"),
    ]
