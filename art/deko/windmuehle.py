"""Bockmühle und ihre Flügel"""

import numpy as np
import skraw
from dorf import X, ab, fuge, maser, tl, varia
from figure import cloth
from sdf import V, box, noise, rot, smax
from werkstoff import hsh, quader, rau, schnee


def muehle():
    """Bockmühle auf Steinsockel. Achse bei (0, 8.6, 2.35), Flügel sind ein eigenes Modell"""

    def fuss(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        R = 2.75 - 0.16 * y
        d = np.maximum(r - R, np.maximum(y - 3.0, -0.8 - y))
        d, _ = quader(d, np.arctan2(z, x) * 2.6, y, 5, 0.72, 0.40, 0.045)
        d = np.minimum(d, np.maximum(ab(r - 2.42) - 0.24, ab(y - 3.05) - 0.10))
        d = np.maximum(d, -np.maximum(np.maximum(ab(x) - 0.55, y - 2.0), 1.5 - z))
        return rau(d, p, 9, 0.022)

    hw = lambda y: 1.95 - 0.095 * (y - 3)

    def rumpf(p):
        x, y, z = X(p)
        w = hw(y)
        m = np.maximum(ab(x), ab(z))
        u = np.where(ab(x) > ab(z), z, x)
        k = hsh(np.floor(u / 0.21), np.sign(x), np.sign(z))
        d = np.maximum(m - w - 0.022 * k + 0.03 * fuge(u, 0.21, 0.008), np.maximum(3.05 - y, y - 8.0))
        for sx in (-1, 1):
            for sz in (-1, 1):
                d = np.minimum(
                    d, np.maximum(np.maximum(ab(x - sx * w), ab(z - sz * w)) - 0.11, np.maximum(3.0 - y, y - 8.05))
                )
        for yy in (3.15, 5.5, 7.95):
            d = np.minimum(d, np.maximum(ab(m - w - 0.02) - 0.09, ab(y - yy) - 0.10))
        for fx, fy in ((0, 4.6), (-0.75, 6.6), (0.75, 6.6)):
            q = np.maximum(ab(x - fx) - 0.34, ab(y - fy) - 0.42)
            d = np.maximum(d, -np.maximum(q, ab(z - w) - 0.16))
            d = np.minimum(
                d, np.maximum(np.maximum(np.maximum(ab(x - fx) - 0.44, ab(y - fy) - 0.52), -q), ab(z - w) - 0.13)
            )
            d = np.minimum(
                d, np.maximum(np.maximum(np.minimum(ab(x - fx), ab(y - fy)) - 0.02, q), ab(z - w + 0.05) - 0.02)
            )
        d = np.minimum(d, np.maximum(np.hypot(x, y - 8.6) - 0.19, ab(z - 1.1) - 1.3))
        d = np.minimum(
            d,
            np.maximum(np.maximum(ab(x) - 0.58, ab(y - 1.0) - 1.02), ab(z - 2.42) - 0.05) + 0.02 * fuge(x + 0.07, 0.19),
        )
        return d + maser(p, 1, 4, 0.007)

    n = lambda p: (ab(p[:, 0]) * 0.80 + (p[:, 1] - 10.55) * 0.60, ab(p[:, 0]) * 0.60 - (p[:, 1] - 10.55) * 0.80)

    def dach(p):
        z = p[:, 2]
        a, t = n(p)
        j = np.floor(t / 0.24)
        u = z / 0.17 + 0.5 * (j % 2)
        i = np.floor(u)
        return np.maximum(
            np.maximum(
                a
                - 0.04
                - 0.03 * (t / 0.24 - j)
                - 0.014 * hsh(i, j)
                + 0.022 * np.exp(-((np.minimum(u - i, 1 - u + i) * 0.17 / 0.007) ** 2)),
                -a - 0.05,
            )
            * 0.8,
            np.maximum(ab(z) - 2.35 - 0.04 * hsh(j, 3), t - 3.05),
        )

    def giebel(p):
        x, y, z = X(p)
        a, t = n(p)
        return np.maximum(np.maximum(ab(ab(z) - 1.62) - 0.05 + 0.02 * fuge(x, 0.2), a + 0.02), 7.9 - y) + maser(p, 1, 6)

    def schn(p):
        z = p[:, 2]
        a, t = n(p)
        return (
            np.maximum(
                smax(a - 0.24 - 0.10 * noise(p, 0.8, 4, seed=2), smax(ab(z) - 2.45, t - 3.12, 0.2), 0.2), 0.05 - a
            )
            * 0.8
        )

    glas = lambda p: np.minimum.reduce(
        [box(p, (fx, fy, hw(fy) - 0.08), (0.36, 0.44, 0.030)) for fx, fy in ((0, 4.6), (-0.75, 6.6), (0.75, 6.6))]
    )
    return [
        tl(fuss, (-3.1, -0.8, -3.1), (3.1, 3.3, 3.1), 0.022, "burgstein", schnee()),
        tl(rumpf, (-2.3, -0.1, -2.3), (2.3, 9, 2.7), 0.016, "balken", varia()),
        tl(giebel, (-2.4, 7.8, -1.8), (2.4, 10.7, 1.8), 0.016, "balken", varia()),
        tl(dach, (-2.7, 7.9, -2.6), (2.7, 10.8, 2.6), 0.017, "schindel", varia()),
        tl(schn, (-2.9, 7.9, -2.8), (2.9, 11.2, 2.8), 0.035, "schneedecke"),
        tl(glas, (-1.3, 4, 1.2), (1.3, 7.2, 2.2), 0.018, "fenster"),
    ]


def fluegel():
    """Vier Flügel mit halb gerefftem Tuch, Achse z, Mitte (0,0,0)"""
    A = [rot("z", 90 * i + 8) for i in range(4)]

    def holz(p):
        d = np.maximum(np.hypot(p[:, 0], p[:, 1]) - 0.30, ab(p[:, 2]) - 0.24)
        for M in A:
            q = p @ M
            x, y, z = X(q)
            d = np.minimum(d, np.maximum(np.maximum(ab(x), ab(z)) - 0.105 + 0.010 * y, np.maximum(-y, y - 5.9)))
            s = np.maximum(0.95 - y, y - 5.75)
            for xx in (0.52, 1.05):
                d = np.minimum(d, np.maximum(np.maximum(ab(x - xx) - 0.026, ab(z - 0.10 * xx) - 0.022), s))
            d = np.minimum(
                d,
                np.maximum(
                    np.maximum(ab(np.mod(y, 0.40) - 0.20) - 0.024, ab(z - 0.10 * x) - 0.02),
                    np.maximum(s, np.maximum(-0.06 - x, x - 1.09)),
                ),
            )
        return d + maser(p, 1, 3, 0.005)

    P = [tl(holz, (-6.1, -6.1, -0.3), (6.1, 6.1, 0.3), 0.017, "altes_holz", varia())]
    for i, M in enumerate(A):
        r = np.random.RandomState(i)
        a = r.uniform(0, 9, 3)
        b = r.uniform(0.62, 0.95)

        def pos(u, v):
            y = 1.05 + 4.6 * v * b
            return (
                np.stack(
                    [
                        0.06 + 1.02 * u,
                        y,
                        0.045
                        + 0.10 * u
                        + 0.10 * np.sin(u * np.pi) * (0.4 + np.sin(v * 7 + a[0]) ** 2)
                        + 0.02 * np.sin(u * 19 + a[1]),
                    ],
                    1,
                )
                @ M.T
            )

        Q, N, T, uv, u, v = cloth(pos, 120, 420, 0.006, (1.0, 4.6), i, lambda u: 0.93 + 0.05 * np.sin(u * 17 + a[2]))
        C = np.tile(V(1, 0, 0.5, 0), (len(Q), 1))
        C[:, 2] = 0.5 + 0.4 * noise(Q, 1.5, 3)
        P.append(skraw.Part("segel", Q, N, T, uv, C))
    return P
