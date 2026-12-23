"""Der Fels des Parcours als Abstandsfunktion. Bot und Szene kennen diese Höhen:
T1 2.0, T2 2.0, Kante L1 4.7, T3 und T4 5.9, T5 11.4, T6 7.4, T7 6.6, Becken B 2.6, Wasser -0.6"""

import os, sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
from sdf import F, box, cone, noise, poly, smax, smin, st

WASSER = -0.6
SPALT = 10.8  # x des Spalts, 0.46 m breit
WAND = ((-13.2, -6.2), (5.4, 12.2), (-10.4, -8.2))  # hier wird frei geklettert

_R = np.random.RandomState(29)
_DICK = np.cumsum(0.16 * 9.0 ** _R.uniform(0, 1, 80)) - 12.0
_AUS = _R.uniform(-1, 1, 81)


def kasten(p, x, y, z, r=0.10, w=0.0):
    """Block mit ebener Oberseite auf genauer Höhe. `w` verschiebt nur seine Wände, `r` rundet die Kante"""
    ax = np.abs(p[:, 0] - (x[0] + x[1]) / 2) - abs(x[1] - x[0]) / 2
    az = np.abs(p[:, 2] - (z[0] + z[1]) / 2) - abs(z[1] - z[0]) / 2
    seite = smax(ax, az, 0.7) + w
    oben = np.maximum(p[:, 1] - y[1], y[0] - p[:, 1])
    return smax(seite, oben, r * 2.5)


def _zufall(a, b):
    h = np.sin(a * 127.1 + b * 311.7) * 43758.5453
    return (h - np.floor(h)).astype(F)


def schichten(p):
    """Gesteinslagen, geneigt und verworfen, manche in Blöcke zerfallen: Vorsprung in Metern"""
    y = p[:, 1] + 0.13 * p[:, 0] - 0.07 * p[:, 2] + 1.3 * noise(p, (0.10, 0.05, 0.10), 3, 0.5, 3)
    k = np.clip(np.searchsorted(_DICK, y), 1, 79)
    lo, hi = _DICK[k - 1], _DICK[k]
    fuge = np.minimum(np.clip((y - lo) / 0.10, 0, 1), np.clip((hi - y) / 0.05, 0, 1)).astype(F)
    fuge = 1 - (1 - fuge) * np.clip(0.5 + 1.6 * noise(p, 0.45, 2, 0.5, 12), 0, 1)
    # Senkrechte Klüfte, in jeder Lage woanders und längst nicht überall offen
    breit = (0.9 + 2.6 * _zufall(k, 3) ** 2).astype(F)
    u = (p[:, 0] + p[:, 2] * 0.83 + 0.9 * noise(p, 0.5, 3, 0.55, 6)) / breit + 9.7 * _zufall(k, 1)
    i = np.floor(u)
    v = u - i
    kluft = np.clip(np.minimum(v, 1 - v) * breit / (0.03 + 0.09 * _zufall(i, k)), 0, 1)
    kluft = 1 - (1 - kluft) * np.clip(0.2 + 1.8 * noise(p, 0.6, 2, 0.5, 13), 0, 1)
    b = _zufall(k, i)
    fehlt = 0.16 * (b > 0.86)
    stark = np.clip(0.75 + 1.1 * noise(p, 0.20, 2, 0.5, 5), 0.1, 1.5)
    grat = 0.10 * (0.5 - np.abs(noise(p, (0.9, 0.5, 0.9), 4, 0.55, 14)) * 2)
    return (0.075 * _AUS[k] + 0.09 * (b - 0.5) + fehlt + 0.07 * (1 - np.minimum(fuge, kluft))) * stark - grat


def wellig(p):
    """Verbiegt nur die Wände: Böden bleiben eben und Kanten auf ihrer Höhe"""
    gross = 0.95 * noise(p, (0.15, 0.06, 0.15), 2, 0.5, 1) + 0.22 * noise(p, (0.6, 0.3, 0.6), 3, 0.5, 2)
    return gross + schichten(p)


def _massen(p, w):
    q = p
    d = kasten(q, (-9.5, 6.6), (-6, 2.0), (7.0, 11.0), 0.12, w)  # T1
    d = np.minimum(d, kasten(q, (-10.5, 8.2), (-6, 2.0), (-9.0, 3.8), 0.12, w))  # T2
    d = np.minimum(d, kasten(q, (-6.0, 4.0), (0, 8.6), (-4.6, -2.0), 0.16, w))  # Block mit L1
    d = np.minimum(d, kasten(q, (0.0, 4.0), (0, 5.9), (-9.0, -4.4), 0.12, w))  # T3
    d = np.minimum(d, kasten(q, (-14.5, -7.0), (-3, 5.9), (-9.5, -2.6), 0.14, w))  # T4
    d = np.minimum(d, kasten(q, (-14.5, -6.5), (-3, 11.4), (-15.5, -9.0), 0.14, w))  # T5
    d = np.minimum(d, kasten(q, (-7.0, -2.5), (-3, 7.4), (-15.5, -9.2), 0.12, w))  # T6
    d = np.minimum(d, kasten(q, (6.0, 17.0), (-6, 6.6), (-16.5, -8.0), 0.12, w))  # T7
    d = np.minimum(d, kasten(q, (8.0, 17.0), (-6, 6.9), (-8.5, 3.0), 0.2, w))  # Massiv um das Becken
    d = np.minimum(d, kasten(q, (8.6, 13.4), (-6, 2.6), (2.5, 4.2), 0.12, w))  # Austritt des Spalts
    return d


def _leisten(p, w):
    """Kante L1 um die Ecke herum, und die kleine Stufe unter T3"""
    a = kasten(p, (-5.2, 4.28), (4.32, 4.70), (-2.6, -1.72), 0.03, w * 0.9)
    b = kasten(p, (3.4, 4.28), (4.32, 4.70), (-8.4, -1.72), 0.03, w * 0.9)
    return np.minimum(a, b)


def _hinten(p):
    """Rückwand und Bogen, an dem das Seil hängt"""
    h = 12.5 + 3.2 * noise(p, (0.10, 0, 0.10), 3, 0.5, 9) + 0.10 * p[:, 0]
    d = np.maximum(np.maximum(p[:, 2] + 16.0 + 2.2 * noise(p, (0.12, 0.05, 0), 2, 0.5, 11), p[:, 1] - h), -28 - p[:, 2])
    d = np.maximum(d, np.abs(p[:, 0] - 1) - 23) * 0.8
    b = poly(
        p,
        [(-10.5, 9.0, -16.5), (-6.4, 14.4, -14.2), (-0.2, 16.0, -11.6), (5.6, 14.6, -13.6), (10.5, 8.0, -17.5)],
        [2.0, 1.25, 1.0, 1.2, 2.2],
    )
    return smin(d, b, 1.2)


def _rutsche(p):
    """Glatte Rinne vom Austritt ins Wasser, 50 Grad"""
    x, y, z = p[:, 0] - 11.0, p[:, 1], p[:, 2]
    k = np.float32(np.radians(50))
    lauf = (y - 2.55) * np.cos(k) + (z - 4.2) * np.sin(k)
    lauf = lauf - 0.10 * np.clip(np.abs(x) - 0.5, 0, 1.4) ** 2
    return np.maximum(np.maximum(lauf, np.abs(x) - 2.3), np.maximum(3.6 - z, y - 2.75))


def _riegel(p, w):
    """Felsriegel quer durch das Wasser mit einem Tor unter der Oberfläche"""
    k = 1.7 + 0.8 * noise(p, (0.3, 0, 0.3), 2, 0.5, 21) - 0.10 * np.clip(p[:, 0] - 15, 0, 20)
    d = np.maximum(kasten(p, (7.5, 25.0), (-7, 6), (16.0, 17.9), 0.4, w), p[:, 1] - k)
    tor = box(p, (14.5, -3.2, 17), (1.7, 1.7, 3), 0.9)
    return smax(d, -tor, 0.35)


def _nadel(p):
    """Überhängende Nadel mit dem Haken für das Wurfseil"""
    q = [(6.6, -5, 36.0), (6.9, 3.5, 34.2), (7.3, 8.2, 31.6), (7.4, 10.6, 28.9)]
    return poly(p, q, [2.6, 1.7, 1.15, 0.62])


def _ufer(p, w):
    """Bank zum Hinausklettern und der Absatz für den Wurf"""
    a = kasten(p, (11.0, 18.0), (-6, 0.0), (24.6, 27.2), 0.10, w)
    b = kasten(p, (10.4, 16.0), (-6, 1.0), (26.6, 32.0), 0.12, w)
    c = kasten(p, (10.2, 14.4), (-6, 1.9), (27.7, 31.4), 0.12, w)
    return np.minimum(np.minimum(a, b), c)


def _brocken(p, w):
    """Einzelne Blöcke: die Stufe vor T1 und Sturzblöcke am Fuß der Wände"""
    d = kasten(p, (-1.6, 1.8), (-1, 1.0), (14.6, 16.4), 0.08, w * 0.4)
    for x, y, z, r, k in [
        (-4.4, 0.1, 12.6, 0.8, 3),
        (4.8, 0.1, 12.2, 1.1, 5),
        (6.9, 0.0, 13.4, 0.8, 7),
        (-7.6, 0.2, 12.4, 1.3, 9),
        (-8.6, 2.0, 0.4, 0.8, 11),
        (6.6, 2.0, -5.6, 0.9, 13),
        (-1.8, 2.0, -7.6, 1.0, 15),
        (12.9, 2.6, -2.6, 0.7, 17),
    ]:
        q = p - np.array([x, y, z], F)
        a = np.radians(37 * k)
        q = np.stack([q[:, 0] * np.cos(a) + q[:, 2] * np.sin(a), q[:, 1], q[:, 2] * np.cos(a) - q[:, 0] * np.sin(a)], 1)
        e = box(q, (0, 0, 0), (r, r * 0.7, r * 0.8), r * 0.3) + w * 0.5 + 0.12 * r * noise(p, 1.3 / r, 2, 0.5, k)
        d = np.minimum(d, e)
    return d


def fels(p):
    p = np.asarray(p, F)
    w = wellig(p)
    d = _massen(p, w)
    d = smin(d, _hinten(p) + w * 1.6, 0.8)
    # Risse, die senkrecht durch die Lagen gehen
    r = np.abs(noise(p + 1.5 * noise(p, 0.2, 1, 0.5, 31)[:, None], (0.42, 0.05, 0.42), 2, 0.5, 33))
    d = d + 0.16 * np.exp(-((r / 0.022) ** 2)) * st(0.0, 0.5, noise(p, 0.3, 1, 0.5, 35) + 0.4)
    # Becken und Spalt: innen kaum verbogen, damit die Breite stimmt
    b = kasten(p, (9.2, 13.5), (2.6, 12), (-8.0, -1.7), 0.10) - w * 0.4
    d = np.maximum(d, -b)
    s = 0.23 + 0.035 * noise(p, 0.8, 2, 0.5, 41) + 0.10 * st(4.2, 6.5, p[:, 1])
    s = np.maximum(np.abs(p[:, 0] - SPALT) - s, np.maximum(2.6 - p[:, 1], np.abs(p[:, 2] - 0.8) - 3.4))
    d = np.maximum(d, -s)
    # Die Fläche zum freien Klettern hat tiefere Lagen: echte Griffe
    (x0, x1), (y0, y1), (z0, z1) = WAND
    drin = st(x0, x0 + 0.6, p[:, 0]) * st(x1, x1 - 0.6, p[:, 0])
    drin = drin * st(y0, y0 + 0.5, p[:, 1]) * st(y1 - 0.5, y1 - 1.1, p[:, 1])
    drin = drin * st(z0, z0 + 0.4, p[:, 2])
    griff = noise(p, (1.3, 2.6, 1.3), 2, 0.5, 51)
    d = d - 0.10 * drin * np.clip(griff + 0.15, -0.3, 0.6)
    d = np.minimum(d, _leisten(p, w))
    d = smin(d, _rutsche(p) + 0.03 * noise(p, 0.9, 2, 0.5, 63), 0.12)
    e = np.minimum(np.minimum(_riegel(p, w), _nadel(p) + w), _ufer(p, w))
    d = np.minimum(np.minimum(d, e), _brocken(p, w))
    # Feine Rauheit, auf ebenen Tritten schwächer
    return d + 0.018 * noise(p, 2.6, 3, 0.55, 71)
