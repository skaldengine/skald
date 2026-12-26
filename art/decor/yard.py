import numpy as np
import skraw
from village import N9, X, down, grain, tl, varia
from sdf import F, V, ball, cone, elbow, noise, poly, rot, smax, smin, st
from stuffs import hsh, snow, tube


def lights(s, L=11.0, n=9):
    r = np.random.RandomState(s)
    sag = 0.75
    Y = lambda x: -sag * (1 - (2 * x / L) ** 2)
    T_ = [((i + 0.5) / n - 0.5) * L for i in range(n)]
    Rr = [r.uniform(0.105, 0.15) for _ in T_]
    x = np.linspace(-L / 2, L / 2, 160)
    q, m, T, uv = tube(np.stack([x, Y(x), 0 * x], 1).astype(F), np.full(160, 0.011), 8)
    P = [skraw.Part("grip", q, m, T, uv, np.tile(V(1, 0, 0.5, 0), (len(q), 1)))]

    def paper(p):
        d = N9(p)
        for c, R_ in zip(T_, Rr):
            q = p - V(c, Y(c) - 0.12 - R_ * 0.95, 0)
            d = np.minimum(d, elbow(q, (0, 0, 0), (R_, R_ * 0.92, R_)) - 0.0045 * down(np.sin(q[:, 1] / R_ * 13)))
        return np.maximum(d, -0.012 - d)

    def cap(p):
        d = N9(p)
        for c, R_ in zip(T_, Rr):
            q = p - V(c, Y(c) - 0.12 - R_ * 0.95, 0)
            rr = np.hypot(q[:, 0], q[:, 2])
            for yy in (0.88, -0.90):
                d = np.minimum(d, np.maximum(rr - R_ * 0.42, down(q[:, 1] - yy * R_) - 0.012))
            d = np.minimum(d, np.maximum(rr - 0.005, np.maximum(R_ * 0.9 - q[:, 1], q[:, 1] - R_ * 0.95 - 0.12)))
            d = np.minimum(
                d, np.maximum(rr - 0.016 + 0.004 * np.sin(q[:, 1] * 300), down(q[:, 1] + R_ * 1.35) - R_ * 0.45)
            )
        return d

    lo, hi = (-L / 2, -1.5, -0.2), (L / 2, 0.1, 0.2)

    def gl(P_, N, C):
        c = np.array(T_)[np.argmin(down(P_[:, 0:1] - np.array(T_)[None]), 1)]
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = np.clip(0.95 - 0.35 * down(P_[:, 1] - Y(c) + 0.24) / 0.13 + 0.10 * hsh(c), 0.3, 1)

    return P + [tl(paper, lo, hi, 0.0075, "paperlantern", gl), tl(cap, lo, hi, 0.0070, "old_wood")]


def stump():
    f = lambda p: (
        smax(
            np.hypot(p[:, 0], p[:, 2])
            - 0.27
            - 0.03 * np.sin(np.arctan2(p[:, 2], p[:, 0]) * 7)
            - 0.10 * st(0.18, -0.1, p[:, 1]),
            np.maximum(p[:, 1] - 0.46 - 0.03 * p[:, 0], -0.3 - p[:, 1]),
            0.02,
        )
        + 0.010 * noise(p, V(24, 3, 24), 3)
    )
    stalk = lambda p: (
        poly(p, [(0.02, 0.56, 0), (-0.25, 0.78, 0.03), (-0.55, 0.93, 0.05)], [0.017, 0.015, 0.020])
        + grain(p, 0, 2, 0.002)
    )

    def head(p):
        q = (p - V(0.06, 0.54, 0)) @ rot("z", 38)
        x, y, z = X(q)
        return np.maximum(
            np.maximum(down(y + 0.03) - 0.06 - 0.55 * np.maximum(x - 0.0, 0) * 0.4, down(x - 0.03) - 0.11),
            (down(z) - 0.024 + 0.20 * np.maximum(x, 0)) * 0.9,
        )

    r = np.random.RandomState(4)
    K = [
        (V(np.cos(a) * q, 0.06 + 0.02 * (i % 3), np.sin(a) * q), rot("y", r.uniform(0, 180)), r.uniform(0.05, 0.085))
        for i, (a, q) in enumerate(zip(r.uniform(0, 6.28, 11), r.uniform(0.45, 1.0, 11)))
    ]

    def firelog(p):
        d = N9(p)
        for c, M, w in K:
            q = (p - c) @ M
            x, y, z = X(q)
            d = np.minimum(d, np.maximum(np.maximum(np.hypot(y, z) - w, (y * 0.8 + z * 0.6) - w * 0.3), down(x) - 0.22))
        return d + grain(p, 0, 3, 0.005)

    return [
        tl(f, (-0.5, -0.3, -0.5), (0.5, 0.55, 0.5), 0.0075, "blockwood", snow()),
        tl(stalk, (-0.65, 0.45, -0.1), (0.1, 1.0, 0.12), 0.0040, "old_wood"),
        tl(head, (-0.15, 0.35, -0.05), (0.25, 0.7, 0.05), 0.0035, "old_iron"),
        tl(firelog, (-1.3, -0.05, -1.3), (1.3, 0.25, 1.3), 0.0070, "beam", varia()),
    ]


def sheep(s):
    r = np.random.RandomState(s)
    eats = s % 2
    ko = V(0, 0.34, 0.60) if eats else V(0, 0.92, 0.52)
    core = lambda q: smin(
        elbow(q, (0, 0.63, -0.05), (0.29, 0.30, 0.47)), elbow(q, (0, 0.70, 0.28), (0.17, 0.19, 0.22)), 0.12
    )

    def wool(p):
        q = np.stack([p[:, 0], p[:, 1], p[:, 2]], 1)
        d = smin(core(q), cone(q, (0, 0.78, 0.30), tuple(ko + V(0, 0.03, -0.13)), 0.15, 0.10), 0.08)
        d = smin(d, elbow(q, tuple(ko + V(0, 0.09, -0.06)), (0.075, 0.06, 0.08)), 0.05)
        d = smin(d, elbow(q, (0, 0.60, -0.50), (0.05, 0.12, 0.05)), 0.05)
        return (
            d
            - 0.022
            * down(
                np.sin(p[:, 0] * 46 + 3 * noise(p, 9, 2, seed=s))
                * np.sin(p[:, 1] * 46 + 3 * noise(p, 9, 2, seed=s + 1))
                * np.sin(p[:, 2] * 46 + 3 * noise(p, 9, 2, seed=s + 2))
            )
            ** 0.6
            - 0.012 * noise(p, 14, 3, seed=s)
        )

    M = rot("x", 48 if eats else 14)

    def skin(p):
        q = np.stack([down(p[:, 0]), p[:, 1], p[:, 2]], 1)
        k = (q - ko) @ M
        d = smin(elbow(k, (0, 0, 0.02), (0.068, 0.078, 0.12)), elbow(k, (0, -0.022, 0.13), (0.045, 0.046, 0.075)), 0.04)
        d = smin(d, elbow(k, (0.105, 0.035, -0.04), (0.062, 0.018, 0.030)), 0.02)
        d = np.maximum(d, -elbow(k, (0.018, -0.012, 0.20), (0.008, 0.006, 0.015)))
        for z0, b in ((0.26, 0), (-0.34, -0.04)):
            d = np.minimum(
                d, poly(q, [(0.13, 0.50, z0), (0.13, 0.28, z0 + b), (0.13, 0.06, z0 + 0.01)], [0.052, 0.026, 0.022])
            )
            d = np.minimum(d, elbow(q, (0.13, 0.03, z0 + 0.025), (0.032, 0.035, 0.045)))
        return d + 0.0015 * noise(p, 40, 2)

    eye = lambda p: ball((np.stack([down(p[:, 0]), p[:, 1], p[:, 2]], 1) - ko) @ M, (0.058, 0.022, 0.062), 0.013)
    return [
        tl(wool, (-0.42, 0.2, -0.7), (0.42, 1.15, 0.75), 0.0085, "wool", snow(0.55, 0.95, 0.45)),
        tl(skin, (-0.25, -0.02, -0.5), (0.25, 1.15, 0.95), 0.0050, "sheepskin"),
        tl(eye, (-0.1, 0.2, 0.4), (0.1, 1.1, 0.8), 0.0040, "sheepeye"),
    ]
