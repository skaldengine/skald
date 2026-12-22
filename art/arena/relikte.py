"""Feuerschale, alte Schwerter, Schilde, Banner und Eiszapfen"""

import numpy as np

import skraw
from figure import cloth, solid
from ruine import IDENT, tube
from sdf import F, V, ball, box, cone, cyl, ell, ln, noise, plane, poly, rot, smax, smin, st, torus
from .gestein import schnee


# ---------------------------------------------------------------- Feuerschale
def schale():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        r = np.sqrt(x * x + z * z)
        a = np.arctan2(z, x)
        q = np.stack([x, (y - 1.16) * 1.25, z], 1)
        b = np.abs(ln(q) - 0.44) - 0.012
        b = np.maximum(b, y - 1.16) * 0.8
        d = smin(b, torus(p, (0, 1.16, 0), 0.44, 0.026), 0.02)
        d = np.minimum(d, torus(p, (0, 1.02, 0), 0.415, 0.015))
        d = smin(d, ball(p, (0, 0.80, 0), 0.055), 0.03)
        for k in range(8):
            t = np.pi / 4 * k
            c, s = np.cos(t), np.sin(t)
            d = smin(d, cone(p, (c * 0.44, 1.15, s * 0.44), (c * 0.52, 1.33, s * 0.52), 0.020, 0.003), 0.02)
            d = np.minimum(d, ball(p, (c * 0.424, 1.02, s * 0.424), 0.024))
        for k in range(3):
            t = 2 * np.pi * k / 3 + 0.3
            c, s = np.cos(t), np.sin(t)
            L = [(0.36, 1.0), (0.47, 0.84), (0.40, 0.60), (0.26, 0.42), (0.30, 0.20), (0.46, 0.02), (0.55, -0.10)]
            d = smin(
                d, poly(p, [(c * u, v, s * u) for u, v in L], [0.022, 0.027, 0.024, 0.021, 0.023, 0.028, 0.016]), 0.015
            )
        d = np.minimum(d, torus(p, (0, 0.42, 0), 0.255, 0.014))
        g = noise(p, 26, 2) * 0.0022 + noise(p, 90, 2) * 0.0008
        return d + g

    r = np.random.RandomState(4)
    K = [
        (
            V(np.cos(a) * q, 1.13 + 0.10 * (1 - (q / 0.40) ** 2) + r.uniform(-0.02, 0.02), np.sin(a) * q),
            r.uniform(0.045, 0.085),
            rot("y", r.uniform(0, 360)) @ rot("x", r.uniform(0, 360)),
        )
        for a, q in zip(r.uniform(0, 6.28, 60), 0.40 * np.sqrt(r.rand(60)))
    ]

    def k(p):
        d = np.minimum.reduce([box(p, c, V(1, 0.72, 0.85) * s, s * 0.32, R) for c, s, R in K])
        return d + 0.010 * noise(p, 24, 3)

    iron = solid(
        f,
        (-0.62, -0.14, -0.62),
        (0.62, 1.38, 0.62),
        0.0062,
        IDENT,
        mat="schmiede",
        col=lambda P, N, C: C.__setitem__((slice(None), 1), 0.8 * st(0.5, 0.9, N[:, 1]) * st(0.9, 0.5, P[:, 1])),
    )
    coal = solid(k, (-0.48, 0.98, -0.48), (0.48, 1.36, 0.48), 0.0062, IDENT, mat="kohle")
    r_ = np.sqrt(coal.pos[:, 0] ** 2 + coal.pos[:, 2] ** 2)
    coal.col[:, 2] = np.clip(1.25 - coal.col[:, 0] * 0.9 - r_ * 0.6, 0, 1)
    return [iron, coal]


# ---------------------------------------------------------------- Relikte: was von früheren Kriegern blieb
def altes_schwert(s):
    r = np.random.RandomState(s)
    L, w = r.uniform(0.85, 1.15), r.uniform(0.026, 0.034)
    N = [(r.uniform(0.2, L), r.choice([-1, 1]), r.uniform(0.006, 0.016)) for _ in range(9)]

    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        W = w * (1 - 0.35 * (y / L).clip(0, 1))
        k = np.abs(x) / W
        d = np.maximum(np.abs(z) - 0.0055 * np.clip(1.15 - k**2, 0.05, 1), np.abs(x) - W)
        d = np.maximum(d, y - L)
        d = np.maximum(d, -y - 0.04)
        for a, q, b in N:
            d = smax(d, -(np.sqrt((x - q * W) ** 2 + (y - a) ** 2) - b), 0.003)
        d = d + 0.0025 * np.exp(-((x / 0.008) ** 2)) * st(L * 0.8, L * 0.7, y)
        d = smin(d, box(p, (0, -0.05, 0), (0.095, 0.014, 0.015), 0.006, rot("z", r.uniform(-0.1, 0.1))), 0.006)
        d = smin(d, ell(p, (0, -0.285, 0), (0.030, 0.026, 0.020)), 0.006)
        return d + noise(p, 60, 3) * 0.0012 + noise(p, 18, 2) * 0.001

    g = lambda p: (
        cyl(p, (0, -0.265, 0), (0, -0.06, 0), 0.0145)
        - 0.0018 * np.abs(np.sin(p[:, 1] * 190 + np.arctan2(p[:, 2], p[:, 0])))
    )
    M = rot("x", 180)
    a = solid(f, (-0.13, -0.33, -0.05), (0.13, L + 0.02, 0.05), 0.0030, IDENT, mat="altes_eisen")
    b = solid(g, (-0.03, -0.28, -0.03), (0.03, -0.04, 0.03), 0.0025, IDENT, mat="f_leder")
    for x in (a, b):
        x.pos = (x.pos @ M.T + V(0, L * 0.72, 0)).astype(F)
        x.nrm = (x.nrm @ M.T).astype(F)
        x.col[:, 1] = 0.85 * st(0.45, 0.8, x.nrm[:, 1])
    return [a, b]


def schild(s):
    r = np.random.RandomState(s)
    Z = noise

    def holz(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        q = np.sqrt(x * x + z * z)
        d = np.maximum(np.abs(y - 0.05 * (1 - (q / 0.44) ** 2)) - 0.010, q - 0.43)
        g = (x / 0.098) % 1
        d = d + 0.006 * np.exp(-((np.minimum(g, 1 - g) * 0.098 / 0.004) ** 2)) + 0.0015 * Z(p, V(60, 60, 4), 3)
        d = smax(d, -(plane(p, (0.20, 0, 0.18), (1, 0, 0.7)) + 0.09 * Z(p, 9, 3, seed=s)) * -1, 0.004) if s % 2 else d
        return d

    def eisen(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        q = np.sqrt(x * x + z * z)
        d = np.abs(ln(p - V(0, 0.035, 0)) - 0.085) - 0.004
        d = np.maximum(d, -(y - 0.045))
        d = np.minimum(d, np.maximum(np.abs(q - 0.10) - 0.03, np.abs(y - 0.063) - 0.004))
        rim = np.maximum(np.abs(q - 0.43) - 0.014, np.abs(y) - 0.017) - 0.003
        d = np.minimum(d, rim)
        for k in range(12):
            t = k * np.pi / 6
            d = np.minimum(d, ball(p, (np.cos(t) * 0.40, 0.017, np.sin(t) * 0.40), 0.010))
        if s % 2:
            d = smax(d, (plane(p, (0.20, 0, 0.18), (1, 0, 0.7)) + 0.05 * Z(p, 9, 3, seed=s)), 0.004)
        return d + Z(p, 50, 3) * 0.0012

    c = schnee(0.6, 0.9, 0.8)
    return [
        solid(holz, (-0.46, -0.06, -0.46), (0.46, 0.10, 0.46), 0.0046, IDENT, mat="altes_holz", col=c),
        solid(eisen, (-0.46, -0.06, -0.46), (0.46, 0.14, 0.46), 0.0040, IDENT, mat="altes_eisen", col=c),
    ]


def banner(s):
    r = np.random.RandomState(s)
    H = 3.5
    y = np.linspace(-0.4, H, 90)
    P = np.stack([0.03 * np.sin(y * 1.3 + s), y, 0.02 * np.cos(y * 1.7)], 1).astype(F)
    q, m, T, uv = tube(P, np.full(90, 0.030) * (1 + 0.15 * np.sin(y * 9)), 20)
    pole = skraw.Part("altes_holz", q, m, T, uv, np.tile(V(1, 0, 0.5, 0), (len(q), 1)))
    pole.col[:, 1] = 0.6 * st(0.2, 0.8, m[:, 2])
    x = np.linspace(-0.52, 0.52, 30)
    Q = np.stack([x, H - 0.22 + 0.02 * np.sin(x * 7), 0 * x + 0.02], 1).astype(F)
    q, m, T, uv = tube(Q, np.full(30, 0.020), 14)
    quer = skraw.Part("altes_holz", q, m, T, uv, np.tile(V(1, 0.4, 0.5, 0), (len(q), 1)))
    a = r.uniform(0, 9, 4)
    hem = lambda u: (
        0.70
        + 0.16 * np.sin(u * 9 + a[0]) * np.sin(u * 23 + a[1])
        + 0.12 * np.sin(u * 61 + a[2]) * np.sin(u * 17)
        - 0.18 * np.exp(-(((u - 0.68) / 0.05) ** 2))
    )

    def pos(u, v):
        w = 0.05 + 0.10 * v
        return np.stack(
            [
                (u - 0.5) * 0.92 * (1 - 0.10 * v) + 0.015 * np.sin(v * 9 + u * 4),
                H - 0.24 - 1.75 * v,
                0.045 + w * np.sin(u * 13 + 2 * v + a[3]) * 0.55 + 0.10 * v * v * np.sin(u * 4 + 1),
            ],
            1,
        )

    P, N, T, uv, u, v = cloth(pos, 260, 460, 0.004, (0.92, 1.75), s, hem)
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    C[:, 0] = 0.75 + 0.25 * np.sin(u * 13 + 2 * v + a[3])
    C[:, 1] = 0.5 * st(0.55, 0.9, noise(P, 7, 4, seed=s) * 0.6 + 0.5 + 0.3 * (1 - v))
    C[:, 3] = 0.22 * v * v
    # Löcher: ganze Dreiecke fallen weg, wo das Gewebe durchgescheuert ist
    c = P[T].mean(1)
    loch = noise(c, 5.5, 4, 0.6, seed=s + 3) - 0.30 * (1 - v[T[:, 0]]) > 0.30
    T = T[~loch]
    return [pole, quer, skraw.Part("fahne", P, N, T, uv, C)]


def zapfen(s):
    r = np.random.RandomState(s)
    L = [
        (
            r.uniform(-0.75, 0.75),
            r.uniform(-0.09, 0.09),
            r.uniform(0.12, 0.75) * r.uniform(0.4, 1),
            r.uniform(0.014, 0.034),
        )
        for _ in range(34)
    ]

    def f(p):
        d = np.minimum.reduce([cone(p, (x, 0.03, z), (x + 0.01, -l, z), a, 0.002) for x, z, l, a in L])
        d = smin(d, box(p, (0, 0.035, 0), (0.78, 0.030, 0.12), 0.028), 0.07)
        return d + 0.0035 * np.sin(p[:, 1] * 70 + noise(p, 6) * 3) * st(0, -0.1, p[:, 1]) + 0.0015 * noise(p, 40, 2)

    return [
        solid(
            f,
            (-0.86, -0.80, -0.18),
            (0.86, 0.10, 0.18),
            0.0050,
            IDENT,
            mat="ice",
            col=lambda P, N, C: C.__setitem__((slice(None), 1), 0.8 * st(0.5, 0.9, N[:, 1])),
        )
    ]
