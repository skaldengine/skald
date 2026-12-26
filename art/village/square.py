import numpy as np
from sdf import V, box, cone, elbow, noise, rot, seg, smax, smin, st
from stuffs import hsh, cuboid, rough, snow

from .wood import X, down, grain, tl, varia


def well():
    def st1(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        d = np.maximum(down(r - 0.86) - 0.17, np.maximum(y - 0.82, -0.4 - y))
        d, _ = cuboid(d, np.arctan2(z, x) * 0.85, y + 0.02, 3, 0.42, 0.27, 0.03)
        return rough(np.minimum(d, np.maximum(down(r - 0.86) - 0.215, down(y - 0.87) - 0.06)), p, 3, 0.014)

    def h(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        d = np.minimum.reduce([box(p, (s * 0.98, 1.25, 0), (0.075, 1.35, 0.075), 0.012) for s in (-1, 1)])
        d = np.minimum(d, np.maximum(np.hypot(y - 1.85, z) - 0.075, down(x) - 1.18))
        d = np.minimum(d, seg(p, (1.18, 1.85, 0), (1.30, 1.55, 0.12))[0] - 0.022)
        d = np.minimum(d, box(p, (0, 2.95, 0), (1.35, 0.05, 0.05), 0.01))
        d = np.minimum(
            d,
            np.maximum(
                np.hypot(down(z) * 0.62 + (y - 2.97) * 0.785, np.mod(x, 0.30) - 0.15) - 0.03,
                np.maximum(down(x) - 1.3, down(z) - 0.95),
            ),
        )
        d = np.minimum(d, np.maximum(np.hypot(y - 1.85, z) - 0.10 + 0.012 * down(np.sin(x * 95)), down(x) - 0.28))
        k = 0.05 * (y - 1.0)
        d = np.minimum(
            d, np.maximum(np.maximum(r - 0.14 - k, down(y - 1.14) - 0.15), -np.maximum(r - 0.12 - k, 1.03 - y))
        )
        return np.minimum(d, np.maximum(r - 0.013, down(y - 1.55) - 0.28)) + grain(p, 1, 6, 0.003)

    a = lambda p: (down(p[:, 2]) * 0.62 + (p[:, 1] - 3.02) * 0.785, down(p[:, 2]) * 0.785 - (p[:, 1] - 3.02) * 0.62)

    def d_(p):
        x = p[:, 0]
        n, t = a(p)
        j = np.floor(t / 0.20)
        u = x / 0.14 + 0.5 * (j % 2)
        i = np.floor(u)
        ho = (
            0.02
            + 0.025 * (t / 0.20 - j)
            + 0.012 * hsh(i, j)
            - 0.02 * np.exp(-((np.minimum(u - i, 1 - u + i) * 0.14 / 0.006) ** 2))
        )
        return np.maximum(np.maximum(n - ho, -n - 0.02) * 0.8, np.maximum(down(x) - 1.42, t - 1.28))

    def s(p):
        x = p[:, 0]
        n, t = a(p)
        return (
            np.maximum(
                smax(n - 0.17 - 0.07 * noise(p, 1.1, 3, seed=4), smax(down(x) - 1.46, t - 1.33, 0.12), 0.14), 0.03 - n
            )
            * 0.85
        )

    return [
        tl(st1, (-1.15, -0.4, -1.15), (1.15, 1.0, 1.15), 0.0095, "ruin", snow()),
        tl(h, (-1.45, -0.1, -1.0), (1.45, 3.1, 1.0), 0.0075, "beam", varia()),
        tl(d_, (-1.5, 2.0, -1.25), (1.5, 3.15, 1.25), 0.0085, "shingle", varia()),
        tl(s, (-1.7, 2.0, -1.4), (1.7, 3.4, 1.4), 0.0170, "snowcover"),
    ]


def seatlog():
    f = lambda p: np.minimum.reduce(
        [np.maximum(np.hypot(p[:, 1] - 0.36, p[:, 2]) - 0.19, down(p[:, 0]) - 0.95)]
        + [np.maximum(np.hypot(p[:, 0] - c, p[:, 2]) - 0.14, down(p[:, 1] - 0.08) - 0.16) for c in (-0.6, 0.6)]
    )
    g = lambda p: smax(f(p), p[:, 1] - 0.43, 0.015) + 0.008 * noise(p, V(2, 25, 25), 3)
    s = lambda p: smax(
        smax(down(p[:, 0]) - 0.9, down(p[:, 2]) - 0.15, 0.05),
        down(p[:, 1] - 0.45) - 0.035 - 0.03 * noise(p, 2.5, 2),
        0.05,
    )
    return [
        tl(g, (-1.05, -0.1, -0.25), (1.05, 0.6, 0.25), 0.0070, "blockwood", varia()),
        tl(s, (-1, 0.36, -0.2), (1, 0.55, 0.2), 0.010, "snowcover"),
    ]


def raven():
    def f(p):
        x, y, z = X(p)
        d = smin(elbow(p, (0, 0, 0), (0.055, 0.052, 0.17)), elbow(p, (0, 0.022, -0.165), (0.036, 0.036, 0.048)), 0.05)
        d = smin(d, cone(p, (0, 0.018, -0.20), (0, 0.008, -0.255), 0.014, 0.002), 0.01)
        d = smin(
            d,
            np.maximum(
                np.maximum(down(y - 0.004) - 0.006, down(x) - 0.02 - 0.22 * (z - 0.13)),
                np.maximum(0.10 - z, z - 0.29 + 0.3 * down(x)),
            ),
            0.02,
        )
        q = down(x)
        hy = 0.018 + 0.10 * st(0.0, 0.30, q) - 0.07 * st(0.3, 0.62, q)
        before = -0.075 - 0.05 * np.sin(np.clip(q / 0.3, 0, 1) * np.pi) + 0.24 * st(0.28, 0.66, q)
        toward = 0.105 - 0.02 * q - 0.030 * down(np.sin(q * 46)) * st(0.18, 0.5, q)
        w = np.maximum(
            down(y - hy) - 0.0065 * (1 - q * 0.9),
            np.maximum(q - 0.64, np.maximum(before - z, z - toward - 0.10 * st(0.3, 0.6, q))),
        )
        return smin(d, w * 0.7, 0.02)

    return [tl(f, (-0.7, -0.12, -0.3), (0.7, 0.2, 0.34), 0.0042, "raven")]


def bundle():
    r = np.random.RandomState(2)
    K = [
        (
            V(r.uniform(-0.04, 0.04), r.uniform(-0.13, 0.13), 0.20 + r.uniform(-0.09, 0.09)),
            r.uniform(0.018, 0.034),
            r.uniform(0.30, 0.40),
            rot("z", r.uniform(-4, 4)),
        )
        for _ in range(26)
    ]

    def f(p):
        Q = [((p - c) @ M, a, l) for c, a, l, M in K]
        return np.minimum.reduce(
            [np.maximum(np.hypot(q[:, 1], q[:, 2]) - a, down(q[:, 0]) - l) for q, a, l in Q]
        ) + 0.004 * noise(p, V(4, 40, 40), 2)

    s = lambda p: np.minimum.reduce(
        [
            np.maximum(
                down(np.sqrt((p[:, 1] / 1.25) ** 2 + (p[:, 2] - 0.20) ** 2) - 0.135) - 0.008, down(p[:, 0] - x) - 0.014
            )
            for x in (-0.2, 0.2)
        ]
    )
    return [
        tl(f, (-0.5, -0.22, 0), (0.5, 0.22, 0.4), 0.0045, "beam"),
        tl(s, (-0.25, -0.22, 0), (0.25, 0.22, 0.4), 0.0045, "grip"),
    ]


def stab():
    return [
        tl(
            lambda p: (
                smin(
                    np.maximum(
                        np.hypot(p[:, 0] + 0.012 * np.sin(p[:, 1] * 5), p[:, 2] + 0.01 * np.cos(p[:, 1] * 4)) - 0.017,
                        np.maximum(-1.15 - p[:, 1], p[:, 1] - 0.62),
                    ),
                    elbow(p, (0, 0.63, 0), (0.032, 0.05, 0.032)),
                    0.02,
                )
                + grain(p, 1, 2, 0.003)
            ),
            (-0.08, -1.2, -0.08),
            (0.08, 0.72, 0.08),
            0.0040,
            "beam",
        )
    ]
