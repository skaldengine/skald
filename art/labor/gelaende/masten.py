"""Leitungsmast, Leitpfosten und Wegweiser der Landschaft. python art/labor/gelaende/masten.py"""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "licht"))
from form import dreh, gitter, schreibe

HOLZ, EISEN, STEIN = "gelaende_wood", "gelaende_iron", "gelaende_stone"


def balken(mat, a, b, dick, hoch):
    """Vierkantholz von a nach b mit gebrochenen Kanten und Stirnflächen"""
    a, b = np.asarray(a, float), np.asarray(b, float)
    t = (b - a) / np.linalg.norm(b - a)
    s = np.cross(t, [0, 1, 0]) if abs(t[1]) < 0.9 else np.array([1.0, 0, 0])
    s /= np.linalg.norm(s)
    h = np.cross(s, t)
    x, y, f = dick / 2, hoch / 2, min(dick, hoch) * 0.14
    ring = [(-x + f, -y), (x - f, -y), (x, -y + f), (x, y - f), (x - f, y), (-x + f, y), (-x, y - f), (-x, -y + f)]
    seite = np.array([s * u + h * v for u, v in ring])
    lagen = [a + seite * 0.01, a + seite * 0.86, a + t * f + seite]
    lagen += [b - t * f + seite, b + seite * 0.86, b + seite * 0.01]
    return gitter(mat, np.array(lagen), zu=(False, True))


def mast():
    zufall = np.random.default_rng(5)
    hoch = np.linspace(-1.2, 7.6, 15)
    dick = np.interp(hoch, [-1.2, 7.6], [0.155, 0.095]) * (1 + zufall.normal(0, 0.014, 15))
    profil = [(r, y) for r, y in zip(dick, hoch)] + [(0.05, 7.68), (0.002, 7.69)]
    lappen = lambda w: 1 + 0.018 * np.sin(5 * w + 1) + 0.012 * np.sin(11 * w)
    teile = [dreh(HOLZ, profil, 14, lappen)]
    teile.append(balken(HOLZ, (-0.95, 7.0, -0.13), (0.95, 7.02, -0.13), 0.1, 0.13))
    for x in (-1, 1):
        teile.append(balken(EISEN, (x * 0.1, 6.35, -0.1), (x * 0.62, 6.95, -0.16), 0.012, 0.045))
    glocke = [(0.018, -0.1), (0.018, 0.02), (0.052, 0.02), (0.058, 0.05), (0.04, 0.075), (0.03, 0.09), (0.045, 0.115),
              (0.035, 0.15), (0.004, 0.155)]
    for x in (-0.8, 0.8):
        teile.append(dreh("gelaende_glaze", glocke, 14, mitte=(x, 7.13, -0.13)))
    schreibe("gelaende_mast", teile)


def pfosten():
    """Leitpfosten aus Stein, oben schräg"""
    r = np.array([(-0.085, -0.075), (0.085, -0.075), (0.085, 0.075), (-0.085, 0.075)])
    f = 0.018
    ring = []
    for i, p in enumerate(r):
        for q in (r[i - 1], r[(i + 1) % 4]):
            ring.append(p + (q - p) / np.linalg.norm(q - p) * f)
    ring = np.array(ring)
    lagen = [(1.15, -0.4), (1.05, 0.02), (1.0, 0.72), (0.86, 0.79), (0.01, 0.82)]
    p = np.array([[(x * k, y + (z * 0.25 if y > 0.7 else 0), z * k) for x, z in ring] for k, y in lagen])
    schreibe("gelaende_marker", [gitter(STEIN, p, zu=(False, True), dreh=True)])


def wegweiser():
    teile = [balken(HOLZ, (0, -0.5, 0), (0.03, 2.35, 0.02), 0.12, 0.12)]
    teile.append(balken(HOLZ, (-0.1, 2.06, 0.075), (0.92, 2.12, 0.075), 0.03, 0.2))
    teile.append(balken(HOLZ, (0.12, 1.78, -0.075), (-0.8, 1.74, -0.075), 0.03, 0.19))
    schreibe("gelaende_signpost", teile)


if __name__ == "__main__":
    mast()
    pfosten()
    wegweiser()
