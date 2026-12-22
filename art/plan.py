"""Lageplan von Weltenflug: Fluss, Straße, Häuser, Tempel, Burg. Gelände, Szene und Figurenwege lesen dieselben
Zahlen."""

import numpy as np

fluss_x = lambda z: 24 + 9 * np.sin(np.asarray(z) * 0.028 + 0.6)
FLUSS_B, EIS_Y = 6.2, -1.45  # halbe Breite, Eishöhe
BRUECKE = (31.7, 55.0, 9.5)  # x, z, halbe Länge (liegt entlang x)
WEG = [
    (66, 196),
    (62, 150),
    (60, 110),
    (57, 78),
    (48, 58.5),
    (41, 55),
    (31.7, 55),
    (22, 55),
    (12, 50),
    (3, 39),
    (-3, 24),
    (-3.5, 6),
    (-2, -16),
    (3, -40),
    (3, -62),
    (0, -84),
]
GASSE = [(-3.4, 9), (-12, 10.5), (-22, 8), (-33, 11), (-40, 20)]  # Seitenweg nach Westen
STEG = [(-3, 2), (4, -1), (11, -3), (16.5, -4)]  # zum Flussufer
PLATZ = (-4.0, 8.0, 7.5)  # Dorfplatz
TEMPEL = (0.0, -100.0, 7.0)  # x, z, Höhe
BURG = (-20.0, -170.0, 41.0, 25.0)  # x, z, Höhe, Radius der Kuppe
TURM = (-46.0, 44.0, 13.0, 8.0)
# Modell, x, z, Drehung (Tür zeigt bei 0 nach +z)
HAEUSER = [
    ("haus0", -14, 20.5, 172),
    ("haus1", 8.5, 25, -62),
    ("haus2", -17.5, -3.5, 40),
    ("haus1", 7.5, 11.5, -86),
    ("haus0", 9.5, -13, -78),
    ("haus1", -13.0, -19, 82),
    ("haus0", -28, 18.5, 176),
    ("haus1", -27.5, -1.5, 12),
    ("haus2", -39, 4, 38),
    ("haus1", 13.5, -31, -70),
    ("haus0", -11, -36, 96),
    ("haus1", -9, 37.5, 128),
    ("haus1", -24.5, 33, 160),
]


def spline(P, d=0.5):
    """Catmull-Rom durch die Punkte, gleichmäßig alle d Meter"""
    P = np.asarray(P, float)
    Q = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    o = []
    for i in range(1, len(Q) - 2):
        a, b, c, e = Q[i - 1 : i + 3]
        t = np.linspace(0, 1, 60, endpoint=False)[:, None]
        o.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - e) * t * t + (3 * b - a - 3 * c + e) * t**3))
    o = np.vstack(o + [P[-1:]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(o, axis=0), axis=1))]
    u = np.linspace(0, s[-1], max(2, int(s[-1] / d)))
    return np.stack([np.interp(u, s, o[:, k]) for k in range(o.shape[1])], 1)


def pfade():
    """Trampelpfade: von jeder Haustür zum nächsten Weg, dazu ein paar Abkürzungen"""
    T = {"haus0": (-1.3, 2.9), "haus1": (1.1, 2.4), "haus2": (0.0, 4.4)}
    W = np.vstack([spline(p, 1.0) for p in (WEG, GASSE, STEG)])
    o = []
    for m, x, z, a in HAEUSER:
        a = np.radians(a)
        lx, lz = T[m]
        f = lambda u, v: np.array([x + u * np.cos(a) + v * np.sin(a), z - u * np.sin(a) + v * np.cos(a)])
        p, q = f(lx, lz), f(lx, lz + 2.6)
        w = W[np.argmin(np.hypot(*(W - q).T))]
        o.append([p, q, (q + w) / 2 + 0.12 * np.array([w[1] - q[1], q[0] - w[0]]), w])
    return o + [
        [(-9.5, 1.5), (-13, 8), (-16.5, 14)],
        [(-22, 8), (-22, 0), (-27, -9), (-20, -13), (-8, -14)],
        [(4, 40), (10, 33), (15, 27), (17.5, 20)],
        [(-3, -30), (-16, -29), (-22, -40), (-30, -52)],
        [(-39, 19), (-44, 30), (-45, 37)],
        [(3, -62), (-10, -66), (-24, -64)],
    ]


def bruecke_y(x):
    return -0.10 + 1.15 * np.clip(1 - ((np.asarray(x) - BRUECKE[0]) / (BRUECKE[2] + 1.0)) ** 2, 0, 1) ** 1.15
