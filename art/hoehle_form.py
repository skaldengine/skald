"""Form der Höhle: Verlauf des Stollens, Boden, Hohlraum als Abstandsfunktion. Alles andere (Netze, Szene, Höhenkarte)
fragt hier nach.
Achsen wie in der Engine: y oben, der Spieler geht nach −z. Arena: Mitte (0,0), Höhe 0, Radius 20 eben."""

import numpy as np
from scipy.interpolate import PchipInterpolator, CubicSpline
from sdf import noise, smin, smax, ln, st, F

# Stollen: z, x, y Boden, halbe Breite, Höhe
WEG = np.array(
    [
        (110, -7, 1.5, 4.0, 6.5),
        (97, -6.5, 1.5, 3.4, 5.6),
        (91, -6, 1.45, 2.7, 4.6),
        (84, -9.5, 1.0, 2.3, 4.2),
        (77, -7, 0.2, 2.4, 4.0),
        (71, 0, -0.5, 3.6, 5.2),
        (65, 6, -0.7, 5.6, 8.2),
        (58, 9.5, 0.1, 3.0, 5.0),
        (51, 6, 1.4, 2.3, 4.2),
        (45, -2, 2.3, 2.5, 4.4),
        (39, -7, 2.8, 3.0, 5.2),
        (34, -4.5, 3.0, 3.6, 6.6),
        (30, -0.4, 3.0, 4.0, 8.0),
        (27, 0, 3.0, 4.2, 8.8),
        (20, 0, 3.0, 4.2, 9.0),
    ],
    float,
)[::-1]
_x, _w, _h = (
    CubicSpline(WEG[:, 0], WEG[:, i], bc_type="natural") if i == 1 else PchipInterpolator(WEG[:, 0], WEG[:, i])
    for i in (1, 3, 4)
)
_y = PchipInterpolator(WEG[:, 0], WEG[:, 2])
Z0, Z1 = 20.0, 110.0


def weg_x(z):
    return _x(np.clip(z, Z0, Z1))


def weg_y(z):
    return _y(np.clip(z, Z0, Z1))


def weg_w(z):
    return _w(np.clip(z, Z0, Z1))


def weg_h(z):
    return _h(np.clip(z, Z0, Z1))


WASSER = -0.55
TREPPE = (25.6, 20.9)  # oben 3 m, unten 0
STUFEN = 15
OEFFNUNG = 7.8
HOCH = 51.0
_a, _e = np.radians(-32), np.radians(60)
SONNE = np.array([np.cos(_a) * np.cos(_e), np.sin(_e), np.sin(_a) * np.cos(_e)], F)
SAEULEN = [(-24.5, -25, 3.3), (25, -24, 3.6), (-33, 12, 2.7), (32, 14, 2.9)]
STUFE = [
    (0, 6.5),
    (8.0, 3.2),
    (17.0, 1.2),
    (27.0, 0),
]  # Ränge: ab dieser Höhe springt die Wand auf diesen Vorsprung zurück


def rn(x, z, f, o=4, s=0):
    return noise(np.stack([x, 0 * x + s, z], -1).reshape(-1, 3).astype(F), f, o).reshape(np.shape(x))


def ufer(x, z):
    """Außenrand des Wasserrings"""
    a = np.arctan2(z, x)
    return (
        30.5
        + 2.6 * rn(np.cos(a) * 9, np.sin(a) * 9, 0.35, 3, 5)
        - 2.5 * np.exp(-(((np.abs(np.degrees(a) + 90)) / 26) ** 2))
    )


def boden(x, z):
    """Höhe des Grunds in der Halle und im Stollen, ohne feine Unruhe"""
    x, z = np.asarray(x, float), np.asarray(z, float)
    r = np.hypot(x, z)
    u = ufer(x, z)
    rand = 0.5 + 1.1 * st(0, 9, r - u) + 0.7 * rn(x, z, 0.22, 4, 9) * st(0, 3, r - u)
    y = np.where(r < 20.95, -0.02, np.where(r < 23, -2.4 + 1.2 * st(23, 20.95, r), -2.4))
    y = y + (rand - y) * st(-1.6, 0.8, r - u) * (r > 23)
    # Thronpodest hinten: flacher Fels, darauf steht der Bau
    t = st(1.5, -1.5, np.maximum(np.abs(x) - 9.5, np.maximum(z + 27.5, -z - 46)))
    y = y + (1.0 - y) * t
    # Brücke von der Arena zum Thron: zuletzt fünf Stufen hinauf
    y = np.where((np.abs(x) < 3.3) & (z < -20.0) & (z > -29.5), np.maximum(y, np.clip((-z - 26.4) / 1.6, 0, 1)), y)
    # Rampe unter der Treppe und Stollenboden
    tr = 3 * st(TREPPE[1], TREPPE[0], z) * 0 + 3 * np.clip((z - TREPPE[1]) / (TREPPE[0] - TREPPE[1]), 0, 1)
    k = st(5.4, 4.4, np.abs(x)) * st(20.2, 21.2, z) * (z < 29)
    y = np.where(z > 20.2, y + (np.minimum(tr, 3) - y) * k, y)
    q = st(0.9, 0, (np.abs(x - weg_x(z)) - weg_w(z) - 1.5)) * (z > 26.5)
    return y + (weg_y(z) - y) * np.where(z > 29, 1, q)


def rau(p):
    """Karst: große Buchten, Absätze, senkrechte Sinterfahnen, feine Zacken"""
    n = 2.1 * noise(p, 0.085, 3) + 0.75 * noise(p, 0.30, 4, 0.5, 3)
    fahne = np.abs(noise(p, (0.55, 0.045, 0.55), 3, 0.5, 7))
    schicht = np.abs(np.sin(p[:, 1] * 1.15 + 3.5 * noise(p, 0.09, 3, 0.5, 4))) ** 6 * st(
        -0.1, 0.35, noise(p, 0.16, 3, 0.5, 14)
    )
    return n, -0.95 * fahne + 0.35, 0.34 * schicht


def halle(p):
    x, y, z = p.T
    q = p - np.array([0, 9, -7], F)
    r = np.array([42, 43, 41], F)
    unten = np.array([1, 1, 1], F)
    k0 = ln(q / r)
    k1 = ln(q / (r * r))
    d = k0 * (k0 - 1) / np.maximum(k1, 1e-6)
    # Unterhalb der Mitte bleiben die Wände senkrecht
    d2 = (np.sqrt((x / 42) ** 2 + ((z + 7) / 41) ** 2) - 1) * 41
    d = np.where(y < 9, d2, d)
    for c, a in (
        ((-31, 13, -22), (15, 20, 13)),
        ((33, 12, -14), (14, 22, 14)),
        ((0, 17, -44), (19, 24, 13)),
        ((-32, 10, 10), (13, 17, 12)),
        ((19, 33, -13), (17, 14, 16)),
    ):
        e = np.abs(p - np.array(c, F)) if c[1] == 0 else p - np.array(c, F)
        a = np.array(a, F)
        k0 = ln(e / a)
        k1 = ln(e / (a * a))
        e2 = np.where(
            e[:, 1] < 0,
            (np.sqrt((e[:, 0] / a[0]) ** 2 + (e[:, 2] / a[2]) ** 2) - 1) * min(a[0], a[2]),
            k0 * (k0 - 1) / np.maximum(k1, 1e-6),
        )
        d = smin(d, e2, 5)
    # Ränge an den Seiten
    s = np.clip(st(14, 24, np.abs(x)), 0, 1) * st(-44, -34, z) * st(33, 24, z)
    v = np.zeros(len(p), F)
    for i, (h, e) in enumerate(STUFE):
        hn = STUFE[i + 1][0] if i + 1 < len(STUFE) else 1e9
        h1 = h + (0.6 * noise(np.stack([x, 0 * x, z], 1).astype(F), 0.12, 2, 0.5, 3) if i else -99)
        hn1 = hn + 0.6 * noise(np.stack([x, 0 * x, z], 1).astype(F), 0.12, 2, 0.5, 3)
        v = np.where((y >= h1) & (y < hn1), e, v)
    return d + v * s


def hohl(p, fein=True):
    """< 0 = Luft"""
    x, y, z = p.T
    n, fahne, schicht = rau(p) if fein else (0, 0, 0)
    H = halle(p) + n * np.where(y > 3, 1, 0.6) + fahne * 1.1 + schicht
    # Vorbau um das Tor
    q = np.abs(p - np.array([0, 5, 34.2], F)) - np.array([8.5, 11.5, 6.0], F)
    vor = ln(np.maximum(q, 0)) + np.minimum(q.max(1), 0) - 1.5 + 0.5 * n + 0.6 * fahne
    H = smax(H, -vor, 2.0)
    # Säulen
    for cx, cz, r in SAEULEN:
        d = np.hypot(x - cx - 0.9 * np.sin(y * 0.11 + cx), z - cz - 0.8 * np.cos(y * 0.09))
        R = r * (1 + 0.18 * np.sin(y * 0.21 + cx) + 1.5 * st(30, 52, y) ** 2 + 0.55 * st(11, 0, y))
        a = np.arctan2(z - cz, x - cx)
        H = smax(
            H,
            -(
                d
                - R
                + 0.28 * np.sin(a * 9 + 1.5 * np.sin(y * 0.13)) * (0.6 + 0.4 * np.sin(a * 4 + cx))
                + 0.45 * n
                + 0.8 * fahne
            ),
            2.2,
        )
    # Öffnung: schräger Schacht in Richtung Sonne
    t = p @ SONNE
    e = p - t[:, None] * SONNE
    R = OEFFNUNG + st(56, 72, y) * 7 - 0.0 * y
    S = np.maximum(ln(e * np.array([1, 1, 1], F)) - R + 0.75 * n * 1.2 + 0.5 * fahne, 30 - y)
    H = smin(H, S, 3.0)
    # Nebenspalt links oben: schmaler zweiter Lichtstreif
    e2 = p - np.array([-19, 0, -4], F)
    t2 = e2 @ SONNE
    e2 = e2 - t2[:, None] * SONNE
    w = np.array([0.94, 0, 0.34], F)
    u = e2 @ w
    v = ln(e2 - u[:, None] * w)
    H = smin(H, np.maximum(np.maximum(np.abs(u) - 3.4 + 0.8 * n, v - 0.62 + 0.35 * n), 34 - y), 1.2)
    # Stollen
    zz = np.clip(z, Z0, Z1)
    dx = _x(zz, 1)
    c = 1 / np.sqrt(1 + dx * dx)
    W, Hh = weg_w(zz), weg_h(zz)
    a = (x - weg_x(zz)) * c / W
    b = (y - weg_y(zz) - Hh * 0.42) / (Hh * 0.58)
    T = (np.sqrt(np.abs(a) ** 2.4 + np.abs(b) ** 2.4 + 1e-9) ** (2 / 2.4) - 1) * np.minimum(W, Hh * 0.58) * 0.75
    u3 = 0.20 * noise(p, 0.42, 3, 0.5, 11) + 0.15 * np.abs(noise(p, (0.9, 0.25, 0.9), 4, 0.5, 5))
    T = T + u3 * 2.1 + schicht * 0.22 if fein else T
    T = np.maximum(T, np.maximum(26.0 - z, z - 108))
    H = smin(H, T, 0.5)
    g = boden(x, z) + (0.10 * noise(p, 0.8, 3) if fein else 0)
    g = np.where((np.abs(x - weg_x(z)) < weg_w(z) + 2.5) & (z > 26.5), g - 0.18, g)
    g = np.where((np.abs(x) < 5.5) & (z > 20) & (z < 27.2), g - 0.35, g)
    g = np.where(
        (np.abs(x) < 3.7) & (z < -20.4) & (z > -28.4), g - 0.25, g
    )  # unter Treppe und Brücke liegt der Fels tiefer
    return smax(H, (g - y) * 0.9, 0.9)
