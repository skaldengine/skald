"""Lage von Fluss, Uferweg und Wänden und die Höhe des Geländes an jeder Stelle"""

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from orte import ROOT
from terrain import fbm, ss

SPIEL = ROOT + "/games/klamm/"
POOL = (0.0, -36.0, 17.0)
STATUE = (-0.6, -36.0)
FAELLE = [
    dict(name="fall_rechts", x=10.2, z=-50.5, oben=15.2, b=5.4),
    dict(name="fall_links", x=-11.6, z=-46.5, oben=17.8, b=2.4),
]


def fluss_x(z):
    return (5.2 * np.sin((z + 12) * 0.047) + 1.6 * np.sin(z * 0.13 + 1)) * ss(-30, -8, z)


def breite(z):
    return 7.6 + 1.5 * np.sin(z * 0.09 + 2) + 1.1 * np.sin(z * 0.21)


def spiegel(z):
    return (
        -0.62 * ss(-20.5, -16.5, z)
        - 0.5 * ss(3, 7, z)
        - 0.62 * ss(31, 36, z)
        - 0.5 * ss(64, 70, z)
        - 0.006 * np.clip(z + 20, 0, 200)
    )


def pfad_x(z):
    return fluss_x(z) - breite(z) / 2 - 3.6 - 0.9 * np.sin(z * 0.11 + 0.6)


# Vom Ende der Platten am linken Ufer des Kessels entlang, durch den schmalen Fall in die Grotte: x, z, Höhe
UFER = np.array(
    [
        (-8.75, -18, 0.92),
        (-8.95, -21, 1.05),
        (-9.7, -24.5, 0.95),
        (-11.0, -28, 0.78),
        (-12.45, -32, 0.60),
        (-13.1, -36, 0.46),
        (-13.3, -39.6, 0.36),
        (-12.9, -42.6, 0.25),
        (-11.9, -44.8, 0.20),
        (-11.6, -46.6, 0.22),
        (-11.6, -49, 0.30),
        (-11.9, -52, 0.42),
        (-13.2, -55.6, 0.60),
        (-16.2, -58.6, 0.80),
        (-20.5, -60.2, 1.0),
        (-25.0, -60.4, 1.1),
    ]
)
_l = np.r_[0, np.cumsum(np.hypot(*np.diff(UFER[:, :2], axis=0).T))]


def _glatt(n=0.1):
    s = np.arange(0, _l[-1], n)
    return s, np.stack([gaussian_filter(np.interp(s, _l, UFER[:, a]), 9, mode="nearest") for a in range(3)], 1)


UFER_S, UFER_P = _glatt()
UFER_N = np.gradient(UFER_P[:, :2], axis=0)
UFER_N /= np.linalg.norm(UFER_N, axis=1, keepdims=True)
UFER_BAUM = cKDTree(UFER_P[:, :2])
MUND = -45.75


def ufer(x, z):
    """Abstand zum Uferweg und seine Höhe dort"""
    d, i = UFER_BAUM.query(np.stack([np.ravel(x), np.ravel(z)], 1), distance_upper_bound=6)
    ok = np.isfinite(d)
    i = np.where(ok, i, 0)
    return np.where(ok, d, 9.0).reshape(np.shape(x)), UFER_P[i, 2].reshape(np.shape(x))


# Karstnadeln: x, z, Radius, Höhe über dem Hochwald
TUERME = [
    (-66, -205, 24, 92),
    (30, -262, 28, 150),
    (4, -372, 36, 215),
    (104, -214, 22, 88),
    (-150, -262, 32, 130),
    (150, -345, 38, 175),
    (78, -430, 40, 215),
    (-120, -440, 42, 205),
    (-215, -120, 30, 100),
    (215, -140, 32, 118),
    (240, -300, 40, 160),
    (-255, -290, 40, 170),
    (-230, 60, 34, 110),
    (235, 60, 30, 105),
    (46, 250, 28, 128),
    (-38, 330, 36, 176),
    (112, 380, 36, 165),
    (-120, 270, 30, 120),
]


def abstand(x, z):
    """Entfernung zur Wand (negativ = im Tal) und zum Fluss"""
    d = x - fluss_x(z)
    w = np.where(d < 0, 13.5 + 2.5 * np.sin(z * 0.07 + 1), 9.5 + 2.0 * np.sin(z * 0.083 + 3))
    rand = np.where(z > POOL[1], np.abs(d) - w, 99)
    p = np.hypot(x - POOL[0], (z - POOL[1]) * 1.12) - POOL[2]
    k = 6.0
    h = np.clip(0.5 + 0.5 * (p - rand) / k, 0, 1)
    return p * (1 - h) + rand * h - k * h * (1 - h), d


def grob(x, z):
    D, d = abstand(x, z)
    D = D + 2.6 * fbm(x * 0.07, z * 0.07, 4) + 0.7 * fbm(x * 0.3, z * 0.3, 3)
    wy = spiegel(z)
    w = breite(z)
    boden = wy + 0.75 + 1.5 * ss(-9, 2, D) + 0.35 * fbm(x * 0.16, z * 0.16, 4)
    t = ss(-2.0, 1.6, w / 2 - np.abs(d) + 0.5 * fbm(x * 0.5, z * 0.5, 3))
    pool = ss(1.5, -3.5, np.hypot(x - POOL[0], (z - POOL[1]) * 1.12) - POOL[2] + 3 + 0.8 * fbm(x * 0.25, z * 0.25, 4))
    t = np.where(z < POOL[1] + 4, 0, t)
    t = np.maximum(t, pool)
    tief = wy - 1.05 - 0.35 * fbm(x * 0.3, z * 0.3, 4) - 0.5 * pool
    y = boden + (tief - boden) * t
    # Wand in Stufen, oben Hochwald, der nach außen ansteigt
    hoch = 25 + 5 * fbm(x * 0.02, z * 0.02, 4) + ss(18, 90, D) * (16 + 12 * fbm(x * 0.015 + 5, z * 0.015, 4))
    steil = 7 + 6 * ss(-36, -16, z)
    u = np.clip(D / steil, 0, 1)
    st = u + 0.055 * np.sin(u * 19 + 3 * fbm(x * 0.05, z * 0.05, 3))
    y = y + (hoch - y) * ss(0, 1, np.clip(st, 0, 1))
    y = y + ss(1, 6, D) * (1.6 * fbm(x * 0.12, z * 0.12, 5, 0.55, True) + 0.6 * fbm(x * 0.4, z * 0.4, 4))
    # Zulauf der Wasserfälle: Rinnen im Hochland, senkrechte Kante
    for f in FAELLE:
        k = ss(
            f["b"] * 0.5 + 2.2,
            f["b"] * 0.5 - 0.2,
            np.abs(x - f["x"] - 1.6 * np.sin((z - f["z"]) * 0.09) * ss(0, -12, z - f["z"]))
            + 0.5 * fbm(x * 0.4, z * 0.4, 3),
        )
        hin = ss(f["z"] + 1.2, f["z"] - 0.4, z)
        y = y + (f["oben"] - 0.75 - 0.03 * (f["z"] - z) - y) * k * hin * (z < f["z"] + 3)
        vor = k * ss(f["z"] - 0.2, f["z"] + 1.4, z) * ss(f["z"] + 9, f["z"] + 5, z)
        y = y + (np.minimum(y, -1.6) - y) * vor
    return y, D, d, t


def felder(x, z):
    y, D, d, t = grob(x, z)
    px = np.abs(x - pfad_x(z))
    auf = ss(-24, -19, z)
    weg = ss(2.4, 1.1, px + 0.5 * fbm(x * 0.4, z * 0.4, 3)) * auf
    frei = 1 - weg
    y = y + frei * (0.16 * fbm(x * 0.7, z * 0.7, 4) + 0.05 * fbm(x * 2.3, z * 2.3, 4)) + 0.012 * fbm(x * 6, z * 6, 3)
    ud, uy = ufer(x, z)
    uw = ss(1.9, 0.95, ud + 0.35 * fbm(x * 0.5, z * 0.5, 3)) * ss(-18.5, -21, z) * ss(MUND - 0.15, MUND + 0.25, z)
    y = y + (uy + 0.03 * fbm(x * 1.3, z * 1.3, 3) - 0.05 - y) * uw
    weg = np.maximum(weg, uw * 0.8)
    nass = np.abs(d) - breite(z) / 2
    ufer_ = ss(2.6, 0.2, nass + 1.1 * fbm(x * 0.35, z * 0.35, 4)) * (D < 3)
    kies = np.maximum(ufer_, np.maximum(t, 0.75 * ss(0.28, 0.5, fbm(x * 0.21 + 9, z * 0.21, 4)) * (1 - ss(0, 6, D))))
    kies = np.maximum(kies * (1 - 0.6 * weg), 0)
    moos = np.clip(ss(-0.18, 0.35, fbm(x * 0.33 + 30, z * 0.33, 5) + 0.25 * ss(-8, 3, D)) * (1 - t), 0, 1)
    return y, kies, moos
