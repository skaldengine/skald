"""Helm, Gesicht, Augen, Hörner, Eiskrone und das Eis auf den Schultern"""

import numpy as np

from figure import mirror, part, plate, solid
from sdf import F, V, box, cone, crystal, ell, noise, rot, seg, smax, smin, st, uni
from .gestalt import R, W_, dents, frost, wear

HC = V(0, 1.700, -0.004)


@part("f", "f_iron")
def helm():
    def f(p):
        q = mirror(p)
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        ax = q[:, 0]
        s = smin(ell(p, HC, (0.102, 0.128, 0.122)), ell(p, HC + V(0, -0.075, -0.045), (0.078, 0.095, 0.080)), 0.05)
        s = (
            s
            - 0.012 * np.exp(-((ax / 0.010) ** 2)) * (z < 0.02) * st(1.60, 1.66, y)
            - 0.009 * np.exp(-((ax / 0.012) ** 2)) * (z >= 0.02)
        )
        s = s + wear(p) * 0.7 + dents(p)
        s = s - 0.006 * np.exp(-(((y - 1.728 - 0.12 * ax) / 0.009) ** 2)) * st(0.05, -0.02, z)
        n = np.maximum(1.585 - y + 0.35 * np.clip(ax - 0.02, 0, 1) * (z < 0), -99)
        d = plate(s, n, 0.007, 0.005, 0.008)
        eye = box(q - V(0.043, 1.704, -0.10), (0, 0, 0), (0.029, 0.0085, 0.06), 0.006, rot("z", 13))
        d = smax(d, -eye, 0.004)
        d = smax(d, -box(p, (0, 1.625, -0.13), (0.0045, 0.052, 0.05), 0.003), 0.003)
        for i in range(4):
            d = np.maximum(
                d,
                -cone(
                    q,
                    (0.026 + 0.012 * i, 1.655 - 0.013 * i, -0.2),
                    (0.026 + 0.012 * i, 1.655 - 0.013 * i, 0),
                    0.0040,
                    0.0040,
                ),
            )
        for i in range(7):
            t = (i - 3) / 3
            d = np.minimum(
                d,
                ell(
                    p,
                    HC + V(np.sin(t * 1.5) * 0.110, 0.050 + 0.01 * np.cos(t * 2), -np.cos(t * 1.5) * 0.120),
                    (0.007, 0.007, 0.007),
                ),
            )
        return d

    return solid(
        f, (-0.14, 1.55, -0.19), (0.14, 1.86, 0.15), 0.0017, W_(["head"]), col=lambda P, N, C: frost(P, N, C, 0.6)
    )


@part("f", "f_dunkel")
def gesicht():
    return solid(
        lambda p: ell(p, HC + V(0, -0.02, 0.0), (0.085, 0.110, 0.100)),
        (-0.1, 1.55, -0.12),
        (0.1, 1.80, 0.12),
        0.004,
        W_(["head"]),
    )


@part("f", "f_glut")
def augen():
    return solid(
        lambda p: ell(mirror(p), (0.042, 1.704, -0.100), (0.021, 0.0062, 0.010), rot("z", 13)),
        (-0.08, 1.68, -0.13),
        (0.08, 1.73, -0.07),
        0.0008,
        W_(["head"]),
    )


@part("f", "f_horn")
def hoerner():
    t = np.linspace(0, 1, 15)
    a = t * 2.7
    P = np.stack(
        [
            0.085 + 0.235 * np.sin(a * 0.62) + 0.02 * t,
            1.745 + 0.30 * t**1.5 + 0.055 * np.sin(a * 1.7),
            0.015 + 0.17 * np.sin(a * 0.95) - 0.20 * t**2.2,
        ],
        1,
    ).astype(F)
    r = 0.038 * (1 - t) ** 0.75 + 0.0015

    def f(p):
        q = mirror(p)
        d = None
        for i in range(14):
            e, h = seg(q, P[i], P[i + 1])
            u = (i + h) / 14
            k = e - (r[i] + (r[i + 1] - r[i]) * h) * (1 + 0.055 * np.sin(u * 95 + noise(p, 30, 1) * 1.5) * (1 - u))
            d = k if d is None else smin(d, k, 0.006)
        return d + noise(p, V(30, 30, 30), 3) * 0.0012

    return solid(f, (-0.40, 1.66, -0.28), (0.40, 2.14, 0.24), 0.0022, W_(["head"]))


@part("f", "f_ice")
def krone():
    r = np.random.RandomState(12)
    L = [
        (
            HC + V(np.sin(a) * 0.088, 0.070 + 0.022 * np.cos(a), -np.cos(a) * 0.100),
            V(np.sin(a) * 0.42, 1.0, -np.cos(a) * 0.40) + r.normal(0, 0.10, 3),
            0.075 + 0.095 * np.exp(-((a / 0.8) ** 2)) * r.uniform(0.8, 1.2),
            r.uniform(0.010, 0.015),
            r.uniform(0, 6),
        )
        for a in np.linspace(-2.0, 2.0, 15)
    ]
    return solid(
        lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 60, 2) * 0.0008,
        (-0.2, 1.72, -0.26),
        (0.2, 2.0, 0.20),
        0.0014,
        W_(["head"]),
    )


@part("f", "f_ice")
def eis():
    # Eis bricht aus Schulter, Rücken, Unterarm und Knien
    r = np.random.RandomState(5)
    L = []

    def tuft(c, d, n, lo, hi, rad, sp):
        for i in range(n):
            k = r.normal(0, 1, 3) * sp
            L.append(
                (
                    np.asarray(c) + k * 0.10,
                    np.asarray(d) + k * 1.1,
                    r.uniform(lo, hi),
                    r.uniform(0.6, 1.2) * rad,
                    r.uniform(0, 6),
                )
            )

    tuft((-0.335, 1.60, 0.02), (-0.55, 1, 0.05), 13, 0.10, 0.30, 0.026, 0.36)
    tuft((0.300, 1.62, 0.06), (0.35, 1, 0.3), 5, 0.05, 0.13, 0.018, 0.3)
    tuft((-0.06, 1.46, 0.185), (-0.2, 0.75, 1), 10, 0.08, 0.22, 0.024, 0.5)
    tuft(R.E * V(-1, 1, 1) + V(-0.05, -0.02, 0.02), (-1, 0.25, 0.3), 7, 0.06, 0.16, 0.017, 0.32)
    tuft(R.N + V(0.03, -0.02, -0.085), (0.3, 0.4, -1), 4, 0.04, 0.09, 0.013, 0.3)
    tuft((-0.16, 1.02, -0.10), (-0.7, 0.2, -0.6), 4, 0.04, 0.09, 0.014, 0.3)
    f = lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 45, 2) * 0.0012
    return solid(
        f,
        (-0.72, 0.40, -0.26),
        (0.55, 1.98, 0.52),
        0.0026,
        W_(["hips", "spine", "chest", "clav", "arm", "fore", "leg", "shin"], 0.02),
    )
