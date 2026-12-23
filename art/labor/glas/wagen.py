"""Fahrt durch die Stadt bei Regen: Führerhaus eines Autos, Heck des Vordermanns, Häuser mit Fenstern, Laternen."""

import numpy as np
from formen import bewegt, bogen, drehen, drehung, kanten, quader, schreiben
from haus import stab

rng = np.random.default_rng(47)
UNTEN, OBEN = (0.90, -1.02, 0.74), (1.37, -0.30, 0.60)  # y, z, halbe Breite der Frontscheibe


def gitter(mat, P, winkel=40.0, uv=None):
    """Fläche aus Punkten (Reihe, Spalte). Vorn ist, von wo aus Reihe × Spalte zeigt"""
    P = np.asarray(P, float)
    n, m = P.shape[:2]
    i, j = np.meshgrid(np.arange(n - 1), np.arange(m - 1), indexing="ij")
    a = (i * m + j).ravel()
    t = np.r_[np.stack([a, a + m, a + 1], 1), np.stack([a + 1, a + m, a + m + 1], 1)]
    if uv is None:
        u = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P[n // 2], axis=0), axis=1))]
        v = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P[:, m // 2], axis=0), axis=1))]
        uv = np.stack(np.meshgrid(u, v), -1)
    return kanten(mat, P.reshape(-1, 3), t, winkel, np.asarray(uv).reshape(-1, 2))


def rohr(mat, weg, breit, hoch, n=12, eckig=3.0, oben=(0, 1, 0), zu=False):
    """Runder oder kantiger Querschnitt entlang eines Wegs"""
    w = np.asarray(weg, float)
    z = np.roll(w, -1, 0) - np.roll(w, 1, 0) if zu else np.gradient(w, axis=0)
    z /= np.linalg.norm(z, axis=1)[:, None]
    x = np.cross(np.broadcast_to(np.asarray(oben, float), z.shape), z)
    x /= np.linalg.norm(x, axis=1)[:, None]
    y = np.cross(z, x)
    a = np.linspace(0, 2 * np.pi, n + 1)
    c, s = np.cos(a), np.sin(a)
    q = np.stack([np.sign(c) * np.abs(c) ** (2 / eckig), np.sign(s) * np.abs(s) ** (2 / eckig)], 1)
    b, h = np.broadcast_to(breit, len(w)) / 2, np.broadcast_to(hoch, len(w)) / 2
    P = w[:, None] + x[:, None] * (q[:, 0] * b[:, None])[..., None] + y[:, None] * (q[:, 1] * h[:, None])[..., None]
    if zu:
        P = np.concatenate([P, P[:1]])
    return gitter(mat, P[:, ::-1], 50)


def front(u, v, tief=0.0):
    """Punkt auf der Frontscheibe: u von links nach rechts −1 bis 1, v von unten nach oben 0 bis 1"""
    u, v = np.broadcast_arrays(np.asarray(u, float), np.asarray(v, float))
    y = UNTEN[0] + (OBEN[0] - UNTEN[0]) * v + 0.006 * np.sin(np.pi * v)
    z = UNTEN[1] + (OBEN[1] - UNTEN[1]) * v + 0.05 * np.abs(u) ** 3
    x = u * (UNTEN[2] + (OBEN[2] - UNTEN[2]) * v)
    return np.stack([x, y - tief * 0.8, z + tief * 0.55], -1)


def scheibe():
    u, v = np.meshgrid(np.linspace(-1, 1, 41), np.linspace(0, 1, 21))
    schreiben("frontscheibe", [gitter("glas_wagen", front(u, v))])


def seite(s):
    """Tür mit Seitenscheibe und hinterem Rand. s: −1 links, 1 rechts"""
    t = []
    v, w = np.meshgrid(np.linspace(0, 1, 9), np.linspace(0, 1, 19))
    z0 = -0.86 + 0.58 * v
    P = np.stack([s * (0.775 - 0.145 * v**1.4), 0.93 + 0.42 * v, z0 + (0.62 - z0) * w], -1)
    t.append(gitter("glas_wagen", P if s < 0 else P[::-1]))
    t.append(rohr("glas_gummi", [(s * 0.78, 0.925, z) for z in np.linspace(-0.9, 0.7, 12)], 0.05, 0.03))
    k = [(0.80, 0.10), (0.79, 0.55), (0.735, 0.62), (0.70, 0.66), (0.72, 0.74), (0.745, 0.88), (0.775, 0.93)]
    k = bogen(k, 5)
    Q = np.stack([np.stack([s * k[:, 0], k[:, 1], np.full(len(k), z)], 1) for z in np.linspace(-0.95, 0.75, 24)])
    t.append(gitter("glas_polster", Q if s < 0 else Q[::-1]))
    t.append(
        rohr(
            "glas_gummi",
            [(s * 0.635, 1.36, 0.62), (s * 0.70, 1.2, 0.66), (s * 0.77, 0.93, 0.70)],
            0.09,
            0.05,
            oben=(1, 0, 0),
        )
    )
    griff = [(s * 0.70, 0.70, z) for z in np.linspace(-0.25, 0.10, 14)]
    t.append(rohr("glas_chrom", griff, 0.018, 0.012))
    return t


def kabine():
    t = seite(-1) + seite(1)
    v = np.linspace(-0.04, 1.03, 22)
    for s in (-1, 1):
        w = front(s * 1.015, v, 0.012)
        t.append(rohr("glas_gummi", w, 0.085, 0.045, 16, 3, oben=(0, 0.6, -0.8)))
    u = np.linspace(-1.02, 1.02, 40)
    t.append(rohr("glas_gummi", front(u, 1.02, 0.01), 0.05, 0.09, 16, 3))
    # Himmel und Sonnenblenden
    x, z = np.meshgrid(np.linspace(-1, 1, 21), np.linspace(-0.29, 0.95, 14))
    y = 1.385 + 0.045 * (1 - x**2) + 0.03 * np.sin((z + 0.29) * 2.0)
    zz = z + 0.10 * np.abs(x) ** 2.4 * (z < -0.2)
    t.append(gitter("glas_himmel", np.stack([x * 0.64, y, zz], -1)[::-1]))
    for s in (-1, 1):
        b = quader("glas_himmel", (0, 0, 0), (0.185, 0.008, 0.075), 0.006)
        t.append(bewegt(b, (s * 0.31, 1.385, -0.19), drehung(x=14, z=-s * 3)))
    # Armaturenbrett: Profil, am Lenker wölbt sich die Haube über den Uhren
    p = [(-1.03, 0.885), (-0.90, 0.915), (-0.70, 0.925), (-0.52, 0.922), (-0.44, 0.905), (-0.425, 0.86)]
    p += [(-0.455, 0.80), (-0.455, 0.70), (-0.40, 0.62), (-0.46, 0.42)]
    p = bogen(p, 6)
    x = np.linspace(-0.80, 0.80, 97)
    haube = np.exp(-(((x + 0.36) / 0.165) ** 6))
    P = []
    for i, (z, y) in enumerate(p):
        k = np.exp(-(((z + 0.50) / 0.16) ** 4)) * (y > 0.85)
        yy = y + 0.055 * haube * k - 0.02 * np.abs(x) ** 3
        zz = z + (0.05 * haube if y > 0.84 and z > -0.6 else 0) + 0.10 * np.abs(x / 0.8) ** 3
        P.append(np.stack([x, yy, zz], 1))
    t.append(gitter("glas_polster", np.array(P)))
    t.append(
        rohr(
            "glas_chrom",
            [(q, 0.775 - 0.02 * abs(q) ** 3, -0.448 + 0.10 * abs(q / 0.8) ** 3) for q in np.linspace(-0.1, 0.72, 30)],
            0.006,
            0.012,
        )
    )
    for q in (0.02, 0.62):
        d = drehen("glas_chrom", bogen([(0.045, 0, 1), (0.045, 0.012), (0.038, 0.014), (0.036, 0.002, 1)], 3), 40)
        t.append(bewegt(d, (q, 0.845, -0.446), drehung(x=90)))
        for i in range(5):
            b = quader("glas_gummi", (0, 0, 0), (0.036, 0.002, 0.006), 0.001)
            t.append(bewegt(b, (q, 0.845 + (i - 2) * 0.014, -0.444), drehung(x=25)))
    t += uhren() + spiegel()
    # Motorhaube
    x, w = np.meshgrid(np.linspace(-1, 1, 33), np.linspace(0, 1, 20))
    y = 0.875 - 0.03 * w - 0.16 * w**3 - 0.05 * np.abs(x) ** 4 + 0.018 * np.exp(-(((np.abs(x) - 0.5) / 0.12) ** 2))
    H = np.stack([x * (0.76 - 0.06 * w**2), y, -1.0 - 0.95 * w + 0.12 * np.abs(x) ** 3], -1)
    t.append(gitter("glas_blech", H))
    schreiben("kabine", t)


def uhren():
    t = []
    kipp = drehung(x=90 - 18)
    for x, r, zeiger in ((-0.445, 0.058, -38), (-0.285, 0.058, 25), (-0.365, 0.026, -10)):
        m = np.array([x, 0.868 if r > 0.03 else 0.835, -0.352])
        ring = bogen([(r, -0.004, 1), (r + 0.004, 0.004), (r, 0.010), (r - 0.004, 0.004), (r - 0.004, -0.004, 1)], 3)
        s = [drehen("glas_chrom", ring, 48), drehen("glas_gummi", [(r, 0.0), (0, 0.0)], 40)]
        n = 25 if r > 0.03 else 9
        for i, a in enumerate(np.radians(np.linspace(-130, 130, n))):
            lang = 0.0065 if i % 3 == 0 else 0.0035
            b = quader("glas_leucht", (0, 0.0012, -(r - 0.007 - lang)), (0.0007, 0.0004, lang))
            s.append(bewegt(b, dreh=drehung(y=-np.degrees(a))))
        z = quader("glas_zeiger", (0, 0.003, -r * 0.36), (0.0011, 0.0005, r * 0.40))
        s.append(bewegt(z, dreh=drehung(y=-zeiger)))
        s.append(drehen("glas_gummi", bogen([(0.006, 0, 1), (0.006, 0.005), (0, 0.006)], 3), 20))
        s.append(drehen("glas_uhrglas", [(r - 0.003, 0.008), (0, 0.0095)], 40))
        t += [bewegt(q, m, kipp) for q in s]
    return t


def spiegel():
    k = quader("glas_gummi", (0, 0, 0), (0.115, 0.032, 0.012), 0.009)
    f = quader("glas_spiegel", (0, 0, 0.0125), (0.107, 0.026, 0.001))
    d, m = drehung(x=3.5, y=-14), (0.0, 1.30, -0.36)
    return [bewegt(k, m, d), bewegt(f, m, d), stab("glas_gummi", (0, 1.30, -0.37), (0, 1.385, -0.33), 0.014, 0.014)]


def lenkrad():
    """Dreht sich um z, blickt nach +z"""
    a = np.linspace(0, 2 * np.pi, 72, endpoint=False)
    kranz = np.stack([0.185 * np.cos(a), 0.185 * np.sin(a), 0 * a], 1)
    t = [rohr("glas_griff", kranz, 0.027, 0.030, 14, 2.2, oben=(0, 0, 1), zu=True)]
    nabe = bogen([(0.050, -0.055, 1), (0.056, -0.03), (0.050, -0.012), (0.03, -0.004), (0, -0.002)], 6)
    t.append(bewegt(drehen("glas_gummi", nabe, 40), dreh=drehung(x=90)))
    for w in (90, 210, 330):
        c, s = np.cos(np.radians(w)), np.sin(np.radians(w))
        g = [(c * r, s * r, -0.03 * (1 - (r - 0.04) / 0.14)) for r in np.linspace(0.035, 0.183, 9)]
        t.append(rohr("glas_chrom", g, np.linspace(0.030, 0.016, 9), 0.006, 12, 4, oben=(0, 0, 1)))
    schreiben("lenkrad", t)


def wischer():
    """Arm und Blatt, liegt entlang +x, dreht sich um den Ursprung, Glas unter ihm bei −z"""
    t = [bewegt(drehen("glas_lack", bogen([(0.016, 0, 1), (0.016, 0.012), (0, 0.016)], 4), 24), dreh=drehung(x=90))]
    t.append(
        rohr(
            "glas_lack",
            [(0, 0, 0.014), (0.12, 0, 0.022), (0.30, 0, 0.014)],
            np.array([0.016, 0.011, 0.007]),
            0.006,
            10,
            4,
        )
    )
    t.append(quader("glas_gummi", (0.33, 0, 0.007), (0.235, 0.004, 0.006), 0.002))
    t.append(quader("glas_lack", (0.33, 0, 0.0145), (0.21, 0.0055, 0.002), 0.001))
    schreiben("wischer", t)


def heck():
    """Der Vordermann, nur von hinten zu sehen. Rückleuchten: Birne hinter rotem Glas"""
    z = np.linspace(0, 1, 26)
    a = np.linspace(-0.5 * np.pi, 1.5 * np.pi, 65)
    P = []
    for q in z:
        halb = 0.86 - 0.05 * q**4 - 0.10 * (1 - q) ** 2
        ho = (
            1.42
            - 0.50 * np.clip((q - 0.42) / 0.30, 0, 1) ** 1.6 * (3 - 2 * np.clip((q - 0.42) / 0.30, 0, 1) ** 1.6) / 1
        )
        ho = max(ho, 0.94 - 0.06 * max(q - 0.72, 0) / 0.28)
        c, s = np.cos(a), np.sin(a)
        e = 2 / 4.5
        x = np.sign(c) * np.abs(c) ** e * halb
        y = 0.24 + (ho - 0.24) * (0.5 + 0.5 * np.sign(s) * np.abs(s) ** e)
        x = x * np.where(y > 0.9, 1 - 0.26 * np.clip((y - 0.9) / 0.5, 0, 1), 1)
        P.append(np.stack([x, y, np.full_like(x, -2.1 + 2.1 * q)], 1))
    t = [gitter("glas_blech", np.array(P)[:, ::-1], 35)]
    r = P[-1]
    m = r.mean(0)
    ring = np.array([m + (r - m) * k + [0, 0, 0.03 * (1 - k)] for k in np.linspace(1, 0, 6)])
    t.append(gitter("glas_blech", ring[:, ::-1], 35))
    t.append(quader("glas_gummi", (0, 0.36, 0.02), (0.84, 0.075, 0.07), 0.03))
    t.append(quader("glas_nummer", (0, 0.56, 0.035), (0.26, 0.055, 0.004), 0.002))
    for s in (-1, 1):
        for x, mat, d in ((0.66, "glas_rueck", 0.085), (0.46, "glas_rueck", 0.085), (0.0, None, 0)):
            if mat is None:
                continue
            o = np.array([s * x, 0.70, 0.03])
            schale = bogen(
                [(d + 0.006, 0.0, 1), (d + 0.008, 0.018), (d + 0.001, 0.020, 1), (d * 0.9, 0.0), (0.012, -0.03)], 4
            )
            dreh = drehung(x=90)
            t.append(bewegt(drehen("glas_chrom", schale, 48), o, dreh))
            glas = [(0, 0.012, 1), (d - 0.002, 0.012, 1), (d - 0.002, 0.020), (d * 0.8, 0.030), (0, 0.034)]
            t.append(bewegt(drehen(mat, bogen(glas, 5), 48), o, dreh))
            b = bogen([(0.010, -0.026, 1), (0.013, -0.006), (0, 0.006)], 4)
            t.append(bewegt(drehen("glas_bremslicht", b, 16), o, dreh))
        t.append(
            bewegt(
                drehen(
                    "glas_gummi",
                    bogen([(0.30, -0.1, 1), (0.31, -0.08), (0.31, 0.08), (0.30, 0.1, 1), (0.18, 0.1, 1)], 4),
                    48,
                ),
                (s * 0.70, 0.31, -0.42),
                drehung(z=90),
            )
        )
    schreiben("heck", t)
