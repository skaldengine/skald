import numpy as np
from village import N9, X, down, joint, grain, tl, varia
from sdf import V, box, cone, noise, poly, rot, seg, smax, smin, st
from stuffs import snow


def boot():
    def hull(p, thick=0.0):
        x, y, z = X(p)
        t = np.clip(x / 2.3, -1, 1)
        w = 0.74 * np.sqrt(np.maximum(1 - down(t) ** 2.6, 1e-4))
        keel = -0.28 + 0.30 * down(t) ** 3
        h = 0.42 + 0.26 * down(t) ** 2.4
        v = np.clip((y - keel) / (h - keel), 0, 1)
        return np.maximum(np.maximum((down(z) - w * v**0.42) * 0.75, keel - y), down(x) - 2.3) - thick, h, v

    def f(p):
        x, y, z = X(p)
        d, h, v = hull(p)
        i, _, _ = hull(p - V(0, 0.05, 0))
        j = v * 6
        g = d - 0.016 * (1 - (j - np.floor(j)))
        g = np.maximum(np.maximum(g, -(i + 0.055)), y - h)
        g = np.minimum(g, np.maximum(np.maximum(down(d + 0.02) - 0.05, down(y - h) - 0.035), down(x) - 2.33))
        s = np.mod(x + 0.25, 0.5) - 0.25
        g = np.minimum(g, np.maximum(np.maximum(down(d + 0.075) - 0.03, down(s) - 0.03), y - h + 0.05))
        for xx in (-1.2, 0.1, 1.25):
            g = np.minimum(g, np.maximum(np.maximum(down(x - xx) - 0.14, down(y - 0.24) - 0.025), d + 0.03))
        g = np.minimum(
            g, np.maximum(np.maximum(down(z) - 0.045, down(x - 2.32) - 0.07), np.maximum(-0.2 - y, y - 1.02))
        )
        g = np.minimum(g, seg(p, (-1.4, 0.52, 0.30), (1.7, 0.60, -0.35))[0] - 0.026)
        g = np.minimum(
            g,
            np.maximum(
                np.maximum(down((p - V(1.7, 0.60, -0.35)) @ V(-0.2, 0, 0.98)) - 0.09, down(y - 0.61) - 0.012),
                down(x - 1.95) - 0.35,
            ),
        )
        return g + grain(p, 0, 8, 0.004)

    def sn(p):
        d, h, v = hull(p)
        return smax(d + 0.09, p[:, 1] - 0.12 - 0.12 * noise(p, 1.6, 3) - 0.16 * down(p[:, 0] / 2.3) ** 2, 0.06)

    return [
        tl(f, (-2.5, -0.4, -0.95), (2.6, 1.1, 0.95), 0.0085, "old_wood", varia()),
        tl(sn, (-2.2, -0.3, -0.8), (2.2, 0.6, 0.8), 0.020, "snowcover"),
    ]


def sled():
    r = np.random.RandomState(3)

    def f(p):
        x, y, z = X(p)
        d = N9(p)
        q = np.stack([x, y, down(z)], 1)
        d = np.minimum(
            d,
            poly(
                q,
                [(-1.1, 0.04, 0.38), (0.9, 0.04, 0.38), (1.25, 0.16, 0.38), (1.38, 0.38, 0.36), (1.28, 0.50, 0.34)],
                0.030,
            ),
        )
        for xx in (-0.85, -0.1, 0.65):
            d = np.minimum(d, cone(q, (xx, 0.05, 0.38), (xx, 0.34, 0.33), 0.026, 0.026))
            d = np.minimum(d, box(p, (xx, 0.33, 0), (0.035, 0.028, 0.42), 0.008))
        d = np.minimum(
            d,
            np.maximum(np.maximum(down(y - 0.375) - 0.016, down(z) - 0.40), down(x + 0.10) - 1.0)
            + 0.010 * joint(z, 0.135, 0.005),
        )
        d = np.minimum(d, seg(p, (1.28, 0.50, -0.34), (1.28, 0.50, 0.34))[0] - 0.022)
        return d + grain(p, 0, 5, 0.003)

    S = [
        ((-0.62, 0.60, -0.10), (0.34, 0.25, 0.30), 8),
        ((0.02, 0.58, 0.10), (0.33, 0.23, 0.27), -14),
        ((-0.30, 0.88, 0.02), (0.32, 0.22, 0.28), 24),
        ((0.52, 0.55, -0.05), (0.20, 0.19, 0.25), 5),
    ]

    def sack(p):
        d = N9(p)
        for c, h, a in S:
            q = (p - V(*c)) @ rot("y", a)
            e = (
                box(q, (0, 0, 0), h, 0.13)
                + 0.022 * noise(q, 4.2, 3, seed=int(a) + 30)
                + 0.010 * down(noise(q, V(3, 11, 11), 2, seed=2))
            )
            d = smin(d, e, 0.02)
        return d

    rope = lambda p: np.maximum(
        down(sack(p) - 0.006) - 0.011,
        np.minimum(down(np.mod(p[:, 0] + 0.21, 0.42) - 0.21), down(p[:, 2] - 0.05 - 0.3 * p[:, 0])) - 0.012,
    )
    train = [(1.33, 0.42, -0.3), (1.9, 0.22, -0.1), (2.5, 0.03, 0.12), (3.1, 0.015, 0.4)]
    return [
        tl(f, (-1.2, 0, -0.5), (1.5, 0.6, 0.5), 0.0070, "old_wood", varia()),
        tl(sack, (-1.1, 0.3, -0.55), (0.85, 1.25, 0.55), 0.0085, "sack", snow(0.5, 0.85, 0.8)),
        tl(lambda p: np.minimum(rope(p), poly(p, train, 0.012)), (-1.1, 0, -0.6), (3.2, 1.3, 0.6), 0.0062, "grip"),
    ]


def fishrack():
    r = np.random.RandomState(9)
    K = [
        (-1.55 + 3.1 * i / 16 + r.uniform(-0.03, 0.03), zz, yy, r.uniform(0.17, 0.25), r.uniform(-14, 14))
        for zz, yy in ((-0.28, 1.78), (0.28, 1.78), (0, 2.16))
        for i in range(17)
    ]

    def wood(p):
        q = np.stack([down(p[:, 0]), p[:, 1], down(p[:, 2])], 1)
        d = cone(q, (1.78, -0.3, 0.72), (1.70, 2.35, -0.12), 0.045, 0.035)
        for zz, yy in ((-0.28, 1.80), (0.28, 1.80), (0, 2.18)):
            d = np.minimum(d, seg(p, (-1.95, yy, zz), (1.95, yy + 0.02, zz))[0] - 0.026)
        d = np.minimum(d, seg(q, (1.74, 1.0, 0), (1.74, 1.0, 0.5))[0] - 0.026)
        return d + grain(p, 0, 7, 0.004)

    def fish(p):
        d = N9(p)
        for x0, zz, yy, l, a in K:
            m = (down(p[:, 0] - x0) < 0.2) & (down(p[:, 2] - zz) < 0.2)
            if not m.any():
                continue
            q = (p[m] - V(x0, yy - 0.10, zz)) @ rot("y", a)
            x, y, z = X(q)
            t = -y / l
            b = np.sqrt(np.maximum(1 - ((t - 0.75) / 0.95) ** 2, 0))
            k = np.maximum(
                np.maximum(np.sqrt((x / (0.055 * b + 0.004)) ** 2 + (z / (0.026 * b + 0.003)) ** 2) - 1, 0) * 0.02
                + np.where(np.sqrt((x / (0.055 * b + 0.004)) ** 2 + (z / (0.026 * b + 0.003)) ** 2) < 1, -0.01, 0),
                np.maximum(-t, t - 1.7) * l,
            )
            fl = np.maximum(
                np.maximum(down(z) - 0.004, down(x) - 0.012 - 0.05 * st(1.55, 2.0, t)), np.maximum(1.5 - t, t - 2.0) * l
            )
            s = np.maximum(np.hypot(x, z) - 0.004, np.maximum(y - 0.10, -y))
            d[m] = np.minimum(d[m], np.minimum.reduce([k, fl, s]))
        return d

    return [
        tl(wood, (-2.0, -0.3, -0.8), (2.0, 2.45, 0.8), 0.0085, "old_wood", varia()),
        tl(fish, (-1.8, 1.0, -0.5), (1.8, 2.25, 0.5), 0.0055, "fish", varia()),
    ]
