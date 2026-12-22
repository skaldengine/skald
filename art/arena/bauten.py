"""Steinkreis, Mauern, Tor, Säulen, Altar und Trümmer"""

import numpy as np

from sdf import V, box, ell, plane, rot, smax, smin, st, torus, uni
from .gestein import bruch, hsh, quader, rau
from .runen import rune


def monolith(s, H, w, t, lean):
    r = np.random.RandomState(s)
    cuts = [(V(r.uniform(-1, 1), 0, r.uniform(-1, 1)), r.uniform(-0.25, 0.35)) for _ in range(7)]

    def body(p):
        q = p @ rot("z", lean).T
        y = q[:, 1]
        k = np.clip(y / H, -0.2, 1.1)
        f = 1.06 - 0.30 * np.maximum(k, 0) ** 1.6 + 0.05 * np.sin(k * 5 + s)
        x, z = q[:, 0] / f, q[:, 2] / f
        d = (((np.abs(x) / w) ** 3.2 + (np.abs(z) / t) ** 3.2 + 1e-9) ** (1 / 3.2) - 1) * t * 0.9
        for c, h in cuts:
            n = V(c[0], h, c[2])
            n = n / np.linalg.norm(n)
            e = np.abs(n[0]) * w + np.abs(n[2]) * t
            d = smax(d, (x * n[0] + (y - H * 0.5) * n[1] * 0.4 + z * n[2]) - e * 0.80, 0.05)
        top = y - H * (0.95 + 0.05 * np.sin(x * 3 + s)) + 0.28 * np.sin(s * 1.7) * x + 0.3 * (x / w) ** 2 * 0.5
        return smax(smax(d, top * 0.8, 0.10), -0.5 - y, 0.05), q

    def zeichen(q):
        """Ring mit Bindezeichen, darunter und darüber eine Runenzeile"""
        u, y = q[:, 0], q[:, 1]
        c = H * 0.60
        R = w * 0.50
        e = np.abs(np.sqrt(u**2 + (y - c) ** 2) - R)
        e = np.minimum(e, np.abs(np.sqrt(u**2 + (y - c) ** 2) - R * 1.22))
        e = np.minimum(e, rune(u, y - c, s, R * 0.62, R * 0.70))
        for i in range(4):
            e = np.minimum(e, rune(u, y - (c - R * 1.22 - 0.24 - 0.30 * i), s * 3 + i * 7 + 1, 0.085, 0.105))
        for i in (-1, 0, 1):
            e = np.minimum(e, rune(u - i * 0.21, y - (c + R * 1.22 + 0.22), s + i * 3 + 20, 0.062, 0.085))
        return np.where(q[:, 2] > 0, e, 9.0)

    def f(p):
        d, q = body(p)
        d = rau(d, p, s, 0.060)
        e = zeichen(q)
        return d + 0.026 * st(0.021, 0.010, e)

    def g(p):
        d, q = body(p)
        return np.maximum(rau(d, p, s, 0.060) + 0.014, zeichen(q) - 0.0135)

    return f, g


def mauer(s, L, H):
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        d = np.maximum(np.maximum(np.abs(x) - L / 2, np.abs(z) - 0.34), np.abs(y - H / 2) - H / 2 - 0.3)
        a = np.where(np.abs(z) > 0.30, x, z * 3 + 7)
        d, k = quader(d, a, y, s)
        # Abbruchkante folgt den Steinen: Stufen statt glatter Schnitt
        j = np.floor(y / 0.36)
        i = np.floor(x / 0.62 + 0.5 * (j % 2) + 0.23 * np.sin(j * 7.3 + s))
        t = H * (0.62 + 0.38 * np.sin(i * 0.62 * 0.9 + s * 2.1) * 0.8) * (
            1 - 0.55 * st(0.55, 1.0, np.abs(i * 0.62) / (L / 2))
        ) + 0.35 * (hsh(i, s) - 0.5)
        d = smax(d, (y - t) * 0.6 + bruch(p, s, 0.05), 0.03)
        return rau(d, p, s + 30, 0.016)

    return f, (-L / 2 - 0.1, -0.35, -0.5), (L / 2 + 0.1, H + 0.3, 0.5)


def tor(p):
    """Eingangstor: zwei Pfeiler, links steht noch der halbe Bogen"""
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    ds = []
    for sx, H in ((-1, 3.6), (1, 3.05)):
        q = x - sx * 2.35
        d = np.maximum(np.maximum(np.abs(q) - 0.46, np.abs(z) - 0.42), np.abs(y - H / 2) - H / 2 - 0.2)
        d, _ = quader(d, np.where(np.abs(z) > 0.38, q + sx, z + 9), y, 50 + sx, 0.56, 0.40)
        d = smin(d, box(p, (sx * 2.35, 0.10, 0), (0.62, 0.30, 0.58), 0.03), 0.02)
        if sx < 0:
            d = np.minimum(d, box(p, (sx * 2.35, H + 0.06, 0), (0.60, 0.13, 0.56), 0.025))
        else:
            d = smax(d, plane(p, (2.35, H * 0.86, 0), (0.55, 1, 0.2)) + bruch(p, 5, 0.16), 0.03)
        ds.append(d)
    q = np.stack([x, y - 3.72], 1)
    r = np.sqrt((q**2).sum(1))
    a = np.degrees(np.arctan2(q[:, 1], -q[:, 0]))
    d = np.maximum(np.abs(r - 2.33) - 0.36, np.abs(z) - 0.36)
    k = a / 12.5
    i = np.floor(k)
    fr = np.minimum(k - i, 1 - k + i) * 0.51
    d = d + 0.030 * np.exp(-((fr / 0.013) ** 2)) + 0.012 * np.exp(-((fr / 0.05) ** 2)) + (hsh(i, 3) - 0.5) * 0.045
    d = np.maximum(d, -(y - 3.70))
    d = smax(d, ((a - 78) * 0.040 + 0.0) * 0.7 + bruch(p, 8, 0.12), 0.03)
    ds.append(d)
    return rau(uni(*ds), p, 77, 0.018)


def saeule(H, s, cut):
    """Kannelierte Säule aus Trommeln auf Sockel; cut: Höhe der Bruchkante oder None"""

    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        j = np.floor(y / 0.92)
        jx, jz = (hsh(j, s) - 0.5) * 0.035, (hsh(j, s + 5) - 0.5) * 0.035
        r = np.sqrt((x - jx) ** 2 + (z - jz) ** 2)
        a = np.arctan2(z - jz, x - jx) + hsh(j, s + 9) * 0.05
        R = 0.47 - 0.055 * (y / H) + 0.02 * np.sin(np.clip(y / H, 0, 1) * np.pi)
        d = r - R + 0.030 * np.abs(np.cos(a * 9)) ** 1.5
        d = np.maximum(d, np.abs(y - H / 2) - H / 2)
        e = np.abs(y / 0.92 - j)
        e = np.minimum(e, 1 - e) * 0.92
        d = d + 0.028 * np.exp(-((e / 0.012) ** 2)) + 0.012 * np.exp(-((e / 0.05) ** 2))
        d = np.minimum(d, box(p, (0, 0.08, 0), (0.74, 0.26, 0.74), 0.03))
        d = smin(d, torus(p, (0, 0.40, 0), 0.50, 0.085), 0.02)
        d = smin(d, torus(p, (0, 0.55, 0), 0.47, 0.05), 0.02)
        if cut:
            d = smax(
                d, (plane(p, (0, cut, 0), (0.45 * np.cos(s), 1, 0.45 * np.sin(s))) + bruch(p, s, 0.22)) * 0.8, 0.02
            )
        else:
            d = smin(d, torus(p, (0, H - 0.10, 0), 0.43, 0.06), 0.02)
            k = np.clip((y - H) / 0.5, 0, 1)
            cap = np.maximum(np.maximum(np.abs(x), np.abs(z)) - (0.44 + 0.30 * k**1.5), np.abs(y - H - 0.25) - 0.25)
            cap = cap + 0.022 * np.abs(np.sin((x + z) * 11)) * st(0.05, 0.35, y - H) * st(0.5, 0.42, y - H)
            d = np.minimum(d, cap)
            d = np.minimum(d, box(p, (0, H + 0.60, 0), (0.80, 0.10, 0.80), 0.025))
        return rau(d, p, s, 0.015) - 0.0

    return f, (-1, -0.2, -1), (1, (cut or H + 0.7) + 0.4, 1)


def trommel(s):
    def f(p):
        q = p @ rot("z", 90 + 4 * np.sin(s)).T
        y = q[:, 1]
        r = np.sqrt(q[:, 0] ** 2 + q[:, 2] ** 2)
        a = np.arctan2(q[:, 2], q[:, 0])
        d = np.maximum(r - 0.46 + 0.030 * np.abs(np.cos(a * 9)) ** 1.5, np.abs(y) - 0.48)
        d = smax(
            d, (plane(q, (0, 0.34, 0), (0.4 * np.cos(s * 2), 1, 0.5 * np.sin(s * 3))) + bruch(p, s, 0.2)) * 0.8, 0.02
        )
        return rau(d, p, s, 0.018)

    return f, (-0.75, -0.7, -0.7), (0.75, 0.7, 0.7)


def altar(p):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    o = lambda r: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x) + np.abs(z)) * 0.7071) - r
    r = np.sqrt(x * x + z * z)
    a = np.arctan2(z, x)
    d = np.maximum(o(1.22), np.abs(y) - 0.15)
    d = np.minimum(d, np.maximum(o(0.90), np.abs(y - 0.10) - 0.22))
    d = d + 0.020 * np.exp(-(((((a * 4 / np.pi + 0.5) % 1 - 0.5) * r * 0.8) / 0.010) ** 2)) * (y < 0.33)
    sch = np.maximum(o(0.40 + 0.13 * np.abs((y - 0.64) / 0.33) ** 2.2), np.abs(y - 0.64) - 0.34)
    u = ((a * 4 / np.pi + 0.5) % 1 - 0.5) * 0.36
    nis = np.maximum(np.abs(u) - 0.105, np.abs(y - 0.64) - 0.18)
    sch = sch + 0.030 * st(0.012, -0.006, nis)
    sch = sch - 0.016 * st(0.014, 0.006, rune(u, y - 0.64, 3, 0.055, 0.12)) * (nis < 0)
    d = np.minimum(d, sch)
    pl = np.maximum(o(0.62), np.abs(y - 1.02) - 0.095)
    pl = smax(pl, -(torus(p, (0, 1.02, 0), 0.672, 0.030)), 0.01)
    d = np.minimum(d, pl)
    top = st(1.05, 1.09, y)
    d = d + 0.018 * st(0.012, 0.006, np.abs(r - 0.53)) * top + 0.018 * st(0.012, 0.006, np.abs(r - 0.35)) * top
    i = np.floor(a * 8 / np.pi)
    uu = (a * 8 / np.pi - i - 0.5) * np.pi / 8 * 0.44
    vv = r - 0.44
    e = np.minimum.reduce([np.where(i % 10 == k, rune(uu, vv, k, 0.042, 0.058), 9.0) for k in range(10)])
    d = d + 0.018 * st(0.012, 0.006, e) * top
    d = smax(d, -box(p, (0, 1.10, 0), (0.014, 0.30, 0.075), 0.004), 0.004)
    return rau(d, p, 60, 0.013)


def fels(s):
    r = np.random.RandomState(s)
    C = [(r.normal(0, 1, 3) * V(1, 0.55, 1), r.uniform(0.62, 0.95)) for _ in range(16)]

    def f(p):
        d = ell(p, (0, 0.15, 0), (1.0, 0.72, 0.86))
        for n, e in C:
            n = n / np.linalg.norm(n)
            d = smax(d, plane(p, n * e * V(1, 0.72, 0.86), n), 0.05)
        return rau(d, p * 1.6, s, 0.055) * 0.9

    return f, (-1.15, -0.75, -1.05), (1.15, 1.05, 1.05)
