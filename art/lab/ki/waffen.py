"""Was die Wachen tragen. Griff im Ursprung, Klinge entlang +x, wie beim Schwert des Wanderers"""

import numpy as np
from sdf import V, ball, box, cone, cyl, ell, noise, rot, smin, torus
from werkstoff import ab, bx, maser, tl, varia


def X(p):
    return p[:, 0], p[:, 1], p[:, 2]


def speer():
    def h(p):
        return cyl(p, (-0.85, 0, 0), (1.10, 0, 0), 0.0165, 0.004) + maser(p, 0, 2, 0.0012)

    def e(p):
        x, y, z = X(p)
        t = np.clip((x - 1.22) / 0.30, 0, 1)
        b = np.interp(x, [1.16, 1.24, 1.52], [0.012, 0.036, 0.0])
        d = np.maximum((ab(z) * 0.32 + ab(y) - 0.011 * (1 - 0.5 * t)) * 0.9, ab(z) - b)
        d = np.maximum(d, np.maximum(1.15 - x, x - 1.53))
        d = np.minimum(d, cone(p, (1.02, 0, 0), (1.18, 0, 0), 0.024, 0.014))
        return np.minimum(d, cone(p, (-0.90, 0, 0), (-0.84, 0, 0), 0.006, 0.019))

    return [
        tl(h, (-0.87, -0.03, -0.03), (1.12, 0.03, 0.03), 0.0030, "ki_holz", varia()),
        tl(e, (-0.92, -0.04, -0.05), (1.54, 0.04, 0.05), 0.0022, "ki_stahl"),
    ]


def schwert():
    def k(p):
        x, y, z = X(p)
        b = np.interp(x, [0.08, 0.70, 0.86], [0.026, 0.020, 0.0])
        d = (ab(z) * 0.16 + ab(y) - 0.0045) * 0.97 + 0.0016 * np.exp(-((z / 0.006) ** 2)) * (x < 0.6)
        return np.maximum(np.maximum(d, ab(z) - b), np.maximum(0.07 - x, x - 0.87))

    def g(p):
        x, y, z = X(p)
        d = box(p, (0.085, 0, 0), (0.010, 0.010, 0.105), 0.006)
        return np.minimum(d, ell(p, (-0.115, 0, 0), (0.026, 0.014, 0.030)))

    def l(p):
        return cyl(p, (-0.095, 0, 0), (0.078, 0, 0), 0.0135, 0.003) + 0.0012 * np.sin(p[:, 0] * 420)

    return [
        tl(k, (0.05, -0.012, -0.03), (0.88, 0.012, 0.03), 0.0018, "ki_stahl"),
        tl(g, (-0.15, -0.03, -0.12), (0.11, 0.03, 0.12), 0.0022, "ki_eisen"),
        tl(l, (-0.10, -0.02, -0.02), (0.08, 0.02, 0.02), 0.0018, "ki_leder"),
    ]


def bogen():
    """Bogen in der Hand, Arme entlang y, Sehne bei +z (zum Schützen)"""

    def h(p):
        x, y, z = X(p)
        t = np.clip(ab(y) / 0.72, 0, 1)
        m = 0.20 * t**1.7 - 0.08 * np.clip((t - 0.8) / 0.2, 0, 1) ** 2
        r = np.hypot(x, (z - m) * 0.9) - (0.0150 - 0.007 * t)
        return np.maximum(r * 0.75, ab(y) - 0.74)

    def l(p):
        return cyl(p, (0, -0.06, 0), (0, 0.06, 0), 0.019, 0.004) + 0.001 * np.sin(p[:, 1] * 500)

    return [
        tl(h, (-0.03, -0.76, -0.03), (0.03, 0.76, 0.22), 0.0030, "ki_holz", varia()),
        tl(l, (-0.03, -0.07, -0.03), (0.03, 0.07, 0.03), 0.0025, "ki_leder"),
        tl(lambda p: cyl(p, (0, -0.72, 0.125), (0, 0.72, 0.125), 0.0022), (-0.01, -0.73, 0.11), (0.01, 0.73, 0.14),
           0.0014, "ki_sehne"),
    ]


def pfeil():
    """Pfeil, Spitze nach -z (vorn), Mitte im Ursprung"""

    def h(p):
        return cyl(p, (0, 0, -0.36), (0, 0, 0.38), 0.0045)

    def s(p):
        return cone(p, (0, 0, -0.43), (0, 0, -0.35), 0.0008, 0.0075)

    def f(p):
        x, y, z = X(p)
        d = np.full(len(p), 9.0)
        for w in (0, 120, 240):
            q = p @ rot("z", w)
            b = np.interp(q[:, 2], [0.22, 0.30, 0.36], [0.004, 0.022, 0.018])
            platte = np.maximum(ab(q[:, 0]) - 0.0012, ab(q[:, 1] - b / 2) - b / 2)
            d = np.minimum(d, np.maximum(platte, ab(z - 0.29) - 0.07))
        return d

    return [
        tl(h, (-0.01, -0.01, -0.37), (0.01, 0.01, 0.39), 0.0022, "ki_holz"),
        tl(s, (-0.01, -0.01, -0.44), (0.01, 0.01, -0.34), 0.0016, "ki_stahl"),
        tl(f, (-0.03, -0.03, 0.2), (0.03, 0.03, 0.38), 0.0014, "ki_feder"),
    ]


def helm():
    """Eisenhut, sitzt auf der Kapuze. Ursprung = Kopfknochen"""

    def f(p):
        q = p - V(0, 0.135, 0.005)
        x, y, z = X(q)
        r = np.hypot(x * 1.06, z)
        kopf = ell(q, (0, 0, 0), (0.128, 0.150, 0.138))
        haube = np.maximum(ab(kopf) - 0.0035, -0.005 - y)
        grat = np.maximum(np.maximum(ab(x) - 0.006, kopf - 0.012), -0.0 - y)
        rand = np.maximum(ab(r - 0.165) - 0.040, ab(y + 0.012 + (r - 0.13) * 0.42) - 0.0035)
        d = smin(np.minimum(haube, grat), rand, 0.012)
        for k in range(10):
            w = k * np.pi / 5
            d = np.minimum(d, ball(q, (0.133 * np.sin(w), 0.012, 0.139 * np.cos(w)), 0.0065))
        return d + 0.0012 * noise(p, 22, 3, seed=2)

    return [tl(f, (-0.23, 0.05, -0.23), (0.23, 0.32, 0.23), 0.0028, "ki_stahl")]


def koecher():
    def f(p):
        return np.maximum(ab(cone(p, (0, -0.28, 0), (0, 0.22, 0), 0.040, 0.052)) - 0.004, p[:, 1] - 0.2)

    def s(p):
        d = np.full(len(p), 9.0)
        for i, (a, b) in enumerate(((0, 0), (0.022, 0.012), (-0.02, 0.016), (0.008, -0.024), (-0.018, -0.014))):
            d = np.minimum(d, cyl(p, (a, 0, b), (a * 1.3, 0.34 + 0.02 * (i % 3), b * 1.3), 0.0045))
            d = np.minimum(d, box(p, (a * 1.3, 0.33, b * 1.3), (0.002, 0.045, 0.016), 0.001, rot("y", i * 50)))
        return d

    return [
        tl(f, (-0.07, -0.34, -0.07), (0.07, 0.24, 0.07), 0.0030, "ki_leder"),
        tl(s, (-0.06, 0, -0.06), (0.06, 0.40, 0.06), 0.0022, "ki_feder"),
    ]
