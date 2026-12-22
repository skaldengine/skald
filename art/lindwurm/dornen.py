"""Hörner, Rückenkamm und Krallen"""

import numpy as np

from .netze import bogen, dorn, kurve
from .rumpf import BR, OB, radius
from .skelett import BAL, ELL, FER, HAND, KNI, V, ZEHEN, einheit, gl


def kopfhoerner(teile):
    """Hörner und Stacheln am Kopf, Zacken an Ellbogen, Knie und Ferse"""
    for x in (-1, 1):
        v = lambda a: V(a[0] * x, a[1], a[2])
        D = lambda a, b, c, r0, n=40, nu=18, ri=0.05, s=0: dorn(
            teile, "l_horn", bogen(v(a), v(b), v(c), n), r0, "head", nu, ri, s
        )
        se = "r" if x > 0 else "l"
        P = kurve(
            [
                v(a)
                for a in (
                    (0.27, 0.36, -0.18),
                    (0.40, 0.62, 0.18),
                    (0.62, 0.80, 0.72),
                    (0.78, 0.72, 1.32),
                    (0.74, 0.86, 1.85),
                )
            ],
            90,
        )[0]
        dorn(teile, "l_horn", P, 0.155, "head", 22, 0.10, 1 + (x > 0))
        D((0.45, 0.30, -0.06), (0.72, 0.38, 0.3), (0.92, 0.30, 0.72), 0.095, s=3)
        D((0.48, 0.02, 0), (0.72, -0.02, 0.25), (0.86, -0.10, 0.58), 0.075, s=4)
        D((0.42, -0.22, 0.02), (0.58, -0.34, 0.22), (0.62, -0.48, 0.48), 0.058, s=5)
        for i, z in enumerate((-1.02, -0.84, -0.64, -0.42)):
            D(
                (0.36 + 0.03 * i, 0.47, z),
                (0.42 + 0.03 * i, 0.60, z + 0.03),
                (0.46 + 0.035 * i, 0.68 + 0.02 * i, z + 0.16),
                0.045,
                14,
                10,
                0,
                i,
            )
        for i, z in enumerate((-0.35, -0.62, -0.92, -1.25)):
            D(
                (0.37 - 0.05 * i, -0.30, z),
                (0.42 - 0.05 * i, -0.40, z + 0.06),
                (0.42 - 0.05 * i, -0.50 + 0.02 * i, z + 0.17),
                0.035,
                12,
                9,
                0,
                i,
            )
        # Zacken an Ellbogen, Knie und Ferse
        for n, b, c, e, r0 in (
            ("fl", 1, ELL + V(-0.02, 0.05, 0.18), V(0.0, 0.12, 0.62), 0.10),
            ("fl", 1, ELL + V(0.35, 0.06, -0.02), V(0.08, 0.22, 0.34), 0.06),
            ("bein", 2, FER + V(0, 0, 0.08), V(0, 0.10, 0.42), 0.06),
            ("bein", 1, KNI + V(0.06, 0.1, -0.18), V(0.05, 0.25, -0.18), 0.07),
        ):
            a = v(c)
            d = v(e)
            dorn(teile, "l_horn", bogen(a, a + d * 0.5 + V(0, 0.05, 0), a + d, 16), r0, f"{n}_{se}_{b}", 12)


def nasenhoecker(teile):
    """Kleine Höcker auf dem Nasenrücken"""
    for i, (z, h) in enumerate(((-1.78, 0.05), (-1.55, 0.06), (-1.32, 0.07), (-1.1, 0.08), (-0.88, 0.07))):
        y = 0.16 + 0.12 * (z + 1.9)
        dorn(
            teile,
            "l_horn",
            bogen((0, y, z), (0, y + 0.06 + h, z), (0, y + 0.08 + h * 1.7, z + 0.12), 12),
            0.035 + h * 0.2,
            "head",
            10,
            0,
            i,
        )


def rueckenkamm(teile, r):
    """Rückenkamm: große Platten auf der Mitte, zwei kleinere Reihen daneben, am Schwanz seitliche Dornen"""
    z = 0.12
    i = 0
    while z < 15.3:
        g = 0.22 + 0.42 * gl(z, 4.6, 1.8) + 0.20 * gl(z, 1.5, 1.2) + 0.30 * gl(z, 14.6, 0.8) + 0.12 * gl(z, 9, 3)
        g *= 0.85 + 0.3 * r.random()
        ab = r.random() < 0.09
        y = float(OB(z)) * 1.04
        dorn(
            teile,
            "l_horn",
            bogen(
                (0, y - 0.06, z), (0, y + g * 0.75, z + g * 0.15), (0, y + g * (0.55 if ab else 1.05), z + g * 0.95), 18
            ),
            g * 0.20,
            None,
            12,
            0,
            i,
            0.55,
        )
        for x in (-1, 1):
            for f, k in ((0.33, 0.42), (0.62, 0.27)):
                if r.random() < 0.12:
                    continue
                zz = z + 0.12 * r.random() + (0.1 if f > 0.5 else 0)
                R = radius(np.array([zz]), np.array([f]))[0]
                o = V(np.sin(f) * x, np.cos(f), 0)
                q = o * R + V(0, 0, zz)
                dorn(
                    teile,
                    "l_horn",
                    bogen(
                        q - o * 0.03,
                        q + o * g * k * 0.7 + V(0, 0, 0.02),
                        q + o * g * k * 0.9 + V(0, 0, g * k * 1.1),
                        10,
                    ),
                    g * k * 0.27,
                    None,
                    9,
                    0,
                    i,
                )
            if z > 9.5:
                R = float(BR(z))
                L = 0.16 + 0.38 * gl(z, 14.8, 0.9)
                dorn(
                    teile,
                    "l_horn",
                    bogen(
                        (x * R * 0.9, 0, z),
                        (x * (R + L * 0.6), 0.02, z + 0.05),
                        (x * (R + L * 0.8), 0, z + L * 0.9),
                        12,
                    ),
                    L * 0.17,
                    None,
                    10,
                    0,
                    i,
                )
        z += 0.17 + 0.30 * g
        i += 1


def hoerner(teile):
    r = np.random.default_rng(9)
    kopfhoerner(teile)
    nasenhoecker(teile)
    rueckenkamm(teile, r)


def krallen(teile):
    for s, x in (("l", -1), ("r", 1)):
        for zx, zz, l in ZEHEN:
            e = (BAL + V(zx, -0.16, zz) * V(l, 1, l)) * V(x, 1, 1)
            d = einheit(V(zx * x * 0.4, 0, zz))
            dorn(
                teile,
                "l_kralle",
                bogen(e - d * 0.05, e + d * 0.22 + V(0, 0.10, 0), e + d * 0.36 + V(0, -0.16, 0), 18),
                0.078,
                f"zeh_{s}_{int(zz > 0)}",
                14,
            )
        a = (HAND + V(-0.05, 0.06, -0.12)) * V(x, 1, 1)
        dorn(
            teile,
            "l_kralle",
            bogen(a, a + V(-0.08 * x, 0.28, -0.34), a + V(-0.12 * x, 0.10, -0.72), 26),
            0.095,
            f"daumen_{s}",
            14,
        )
