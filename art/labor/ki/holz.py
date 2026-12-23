"""Zimmerwerk der Festung: Brücke, Torflügel, Dach über den Bastionen, Pult für das Siegel"""

import numpy as np

from arena import hsh
from dorf import ab, bx, fuge, maser, tl, varia
from sdf import V, ball, box, cone, cyl, noise, rot, torus


def X(p):
    return p[:, 0], p[:, 1], p[:, 2]


def steg():
    """Brücke entlang z, 12 m lang, 3,2 m breit, Bohlen auf Höhe 0"""

    def f(p):
        x, y, z = X(p)
        i = np.floor(z / 0.30)
        g = np.minimum(z / 0.30 - i, 1 - z / 0.30 + i) * 0.30
        lang = 1.62 + 0.10 * (hsh(i, 1) - 0.5)
        d = np.maximum(np.maximum(ab(x) - lang, 0.010 - g), ab(y + 0.045 - 0.012 * hsh(i, 2)) - 0.045)
        d = np.maximum(d, ab(z) - 6.0)
        for a in (-1.2, 0, 1.2):
            d = np.minimum(d, np.maximum(np.maximum(ab(x - a) - 0.12, ab(y + 0.22) - 0.13), ab(z) - 6.1))
        for zz in (-3.0, 0.2, 3.2):
            d = np.minimum(d, np.maximum(np.maximum(ab(z - zz) - 0.13, ab(y + 0.45) - 0.13), ab(x) - 1.75))
            for a in (-1, 1):
                d = np.minimum(d, cone(p, (a * 1.62, -4.0, zz), (a * 1.38, -0.4, zz), 0.15, 0.13))
                d = np.minimum(d, box(p, (0, -1.9, zz + 0.12), (0.07, 2.0, 0.04), 0.01, rot("z", a * 48)))
        for a in (-1, 1):
            for zz in (-5.6, -2.8, 0.2, 3.0, 5.7):
                d = np.minimum(d, bx(p, (a * 1.56 - 0.08, -0.5, zz - 0.08), (a * 1.56 + 0.08, 1.05, zz + 0.08), 0.015))
            d = np.minimum(d, bx(p, (a * 1.56 - 0.055, 0.88, -6.0), (a * 1.56 + 0.055, 1.0, 6.0), 0.02))
            d = np.minimum(d, bx(p, (a * 1.56 - 0.035, 0.45, -6.0), (a * 1.56 + 0.035, 0.55, 6.0), 0.01))
        return d + maser(p, 2, 3, 0.004) + 0.012 * noise(p, 1.7, 2, seed=4)

    return [tl(f, (-2.1, -4.0, -6.2), (2.1, 1.2, 6.2), 0.0130, "ki_holz", varia())]


def fluegel():
    """Torflügel: Angel bei x = 0, reicht bis x = 1,6, 3,05 m hoch"""

    def f(p):
        x, y, z = X(p)
        d = bx(p, (0.0, 0.03, -0.045), (1.6, 3.05, 0.045), 0.008) + 0.012 * fuge(x, 0.2, 0.006)
        for yy in (0.45, 1.55, 2.65):
            d = np.minimum(d, bx(p, (0.05, yy - 0.10, -0.10), (1.55, yy + 0.10, -0.03), 0.01))
        strebe = box(p, (0.8, 1.55, -0.07), (0.07, 1.25, 0.03), 0.01, rot("z", -34))
        return np.minimum(d, strebe) + maser(p, 1, 5, 0.003)

    def e(p):
        x, y, z = X(p)
        d = np.full(len(p), 9.0)
        for yy in (0.45, 1.55, 2.65):
            d = np.minimum(d, bx(p, (-0.04, yy - 0.045, 0.04), (1.42 - 0.2 * ab(yy - 1.55), yy + 0.045, 0.062), 0.006))
            for k in range(6):
                d = np.minimum(d, ball(p, (0.12 + k * 0.23, yy, 0.062), 0.022))
            d = np.minimum(d, cyl(p, (0, yy - 0.10, 0.03), (0, yy + 0.10, 0.03), 0.032, 0.004))
        return np.minimum(d, torus(p, (1.42, 1.15, 0.075), 0.085, 0.012, rot("x", 90))) + 0.0015 * noise(p, 30, 2)

    return [
        tl(f, (-0.02, 0, -0.12), (1.62, 3.08, 0.07), 0.0080, "ki_holz", varia()),
        tl(e, (-0.1, 0.2, 0), (1.62, 2.9, 0.12), 0.0050, "ki_eisen"),
    ]


def dach():
    """Offenes Dach über einer Bastion: vier Pfosten auf 3,6 m, Schindeln"""

    def f(p):
        d = np.full(len(p), 9.0)
        for a in (-1, 1):
            for b in (-1, 1):
                d = np.minimum(d, box(p, (a * 2.0, 5.0, b * 2.0), (0.11, 1.45, 0.11), 0.015))
                d = np.minimum(d, box(p, (a * 1.62, 6.0, b * 2.0), (0.06, 0.52, 0.06), 0.01, rot("z", a * 45)))
            d = np.minimum(d, bx(p, (-2.35, 6.36, a * 2.0 - 0.1), (2.35, 6.56, a * 2.0 + 0.1), 0.015))
            d = np.minimum(d, bx(p, (a * 2.0 - 0.1, 6.50, -2.35), (a * 2.0 + 0.1, 6.70, 2.35), 0.015))
        return d + maser(p, 1, 7, 0.004)

    def s(p):
        x, y, z = X(p)
        q = np.maximum(ab(x), ab(z))
        laengs = np.where(ab(x) > ab(z), z, x)
        h = (y - 6.62) / 1.9
        t = h * 1.9 / 0.17
        j = np.floor(t)
        i = np.floor(laengs / 0.19 + 0.5 * (j % 2))
        g = laengs / 0.19 + 0.5 * (j % 2) - i
        g = np.minimum(g, 1 - g) * 0.19
        r = 2.95 * (1 - h)
        d = (q - r) * 0.54 - 0.030 * (1 - t + j) - 0.022 * (hsh(i, j) - 0.5) + 0.018 * np.exp(-((g / 0.012) ** 2))
        return np.maximum(np.maximum(d, -0.17 - d), 6.62 - y) + 0.03 * noise(p, 0.8, 2, seed=2)

    return [
        tl(f, (-2.5, 3.5, -2.5), (2.5, 6.8, 2.5), 0.0130, "ki_holz", varia()),
        tl(s, (-3.2, 6.5, -3.2), (3.2, 8.7, 3.2), 0.0160, "ki_schindel", varia()),
    ]


def pult():
    """Steinsockel für den Siegelstein"""

    def f(p):
        x, y, z = X(p)
        q = np.maximum(ab(x), ab(z))
        d = np.maximum(q - 0.42 + 0.09 * np.clip(y / 0.9, 0, 1), ab(y - 0.4) - 0.5)
        d = np.minimum(d, np.maximum(q - 0.46, ab(y - 0.94) - 0.06))
        d = np.minimum(d, np.maximum(q - 0.52, ab(y) - 0.12))
        return d + 0.012 * noise(p, 6, 3, seed=2) + 0.02 * noise(p, 2, 2, seed=5)

    return [tl(f, (-0.6, -0.2, -0.6), (0.6, 1.05, 0.6), 0.0080, "ki_stein")]


def siegelstein():
    """Was alle bewachen. Mitte im Ursprung"""

    def g(p):
        q = p @ rot("y", 30)
        x, y, z = X(q)
        d = np.maximum(ab(x) * 0.86 + ab(y) * 0.5, ab(y)) - 0.17
        return np.maximum(d, ab(z) - 0.05) + 0.006 * noise(p, 14, 2)

    return [tl(g, (-0.3, -0.3, -0.3), (0.3, 0.3, 0.3), 0.0040, "ki_siegel")]
