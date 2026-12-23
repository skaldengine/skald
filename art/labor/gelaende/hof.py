"""Für die Höfe des Dorfes: Holzstoß mit Dach, Hackklotz, Heumännchen. python art/labor/gelaende/hof.py"""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "licht"))
from form import Part, dreh, farbe, gitter, schreibe
from masten import balken

HOLZ, SCHEIT, HEU = "gelaende_wood", "gelaende_split", "gelaende_hay"


def scheit(z, x, y, r, tief):
    """Ein Scheit liegt längs z: ganz rund, halb oder ein Viertel, mit unregelmäßigem Rand"""
    art = z.choice([2 * np.pi, np.pi, np.pi * 0.55], p=[0.25, 0.4, 0.35])
    n, w0 = 9, z.uniform(0, 2 * np.pi)
    w = np.linspace(0, art, n, endpoint=art < 6)
    k = r * (1.0 if art > 6 else 1.18 if art > 3 else 1.4)
    ring = np.stack([np.cos(w), np.sin(w)], 1) * (k * z.uniform(0.92, 1.06, n))[:, None]
    if art < 6:
        ring = np.concatenate([ring, [[0, 0]]])
    ring -= ring.mean(0)
    c, s = np.cos(w0), np.sin(w0)
    ring = ring @ np.array([[c, s], [-s, c]]) + [x, y]
    a, b = -tief / 2 + z.normal(0, 0.018), tief / 2 + z.normal(0, 0.018)
    m = ring.mean(0)
    lage = lambda f, t: np.concatenate([m + (ring - m) * f, np.full((len(ring), 1), t)], 1)
    rohr = np.array([lage(0.96, a), lage(1, a + 0.012), lage(1, b - 0.012), lage(0.96, b)])
    mantel = gitter(HOLZ, rohr, zu=(False, True))
    enden = [gitter(SCHEIT, np.array([lage(0.96, t), lage(0.02, t)]), zu=(False, True), dreh=t < 0) for t in (a, b)]
    return [mantel, *enden]


def holzstoss():
    z = np.random.default_rng(3)
    teile, breit, tief = [], 2.6, 0.42
    y, zeile = 0.16, 0
    while y < 1.42:
        x = -breit / 2 + 0.08 + (zeile % 2) * 0.06
        while x < breit / 2 - 0.06:
            teile += scheit(z, x + z.normal(0, 0.008), y + z.normal(0, 0.012), z.uniform(0.052, 0.072), tief)
            x += z.uniform(0.115, 0.14)
        y, zeile = y + 0.112, zeile + 1
    for x in (-breit / 2 - 0.06, breit / 2 + 0.06):
        for t, h in ((-0.2, 1.72), (0.2, 1.95)):
            teile.append(balken(HOLZ, (x, -0.4, t), (x + 0.01, h, t), 0.075, 0.075))
    for t in (-0.16, 0.16):
        teile.append(balken(HOLZ, (-breit / 2 - 0.1, 0.05, t), (breit / 2 + 0.1, 0.06, t), 0.09, 0.09))
    for i in range(5):  # Bretter übereinander wie Schindeln
        t = -0.42 + i * 0.2
        h = 1.665 + (t + 0.2) * 0.575 + 0.028
        a, b = -breit / 2 - 0.24 + z.normal(0, 0.02), breit / 2 + 0.24 + z.normal(0, 0.02)
        teile.append(balken(HOLZ, (a, h, t), (b, h + 0.01, t), 0.235, 0.026))
    schreibe("gelaende_woodpile", teile)


def hackklotz():
    z = np.random.default_rng(8)
    lappen = lambda w: 1 + 0.05 * np.sin(3 * w) + 0.03 * np.sin(7 * w + 2)
    teile = [dreh(HOLZ, [(0.29, -0.1), (0.26, 0.05), (0.245, 0.4), (0.235, 0.44)], 22, lappen)]
    teile.append(dreh(SCHEIT, [(0.235, 0.44), (0.12, 0.452), (0.004, 0.448)], 22, lappen))
    teile.append(balken(SCHEIT, (0.05, 0.5, 0.0), (0.62, 0.86, 0.1), 0.028, 0.04))
    teile.append(balken("gelaende_iron", (0.07, 0.43, 0.0), (0.0, 0.6, 0.0), 0.035, 0.09))
    for _ in range(14):
        w, r = z.uniform(0, 2 * np.pi), z.uniform(0.4, 1.0)
        for t in scheit(z, 0, 0, z.uniform(0.045, 0.065), 0.4):
            c, s = np.cos(w * 3), np.sin(w * 3)
            p = t.pos @ np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]]) + [np.cos(w) * r, 0.045, np.sin(w) * r]
            teile.append(Part(t.mat, p, t.nrm @ np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]]), t.tris, t.uv, t.col))
    schreibe("gelaende_block", teile)


def heu():
    """Heu um eine Stange. Der Kern ist ein Körper, außen liegen lose Halme wie Dachstroh"""
    z = np.random.default_rng(12)
    umriss = np.array([(0.9, -0.05), (1.0, 0.15), (0.94, 0.5), (0.76, 1.0), (0.5, 1.5),
                       (0.27, 1.9), (0.1, 2.12), (0.02, 2.18)])
    lappen = lambda w: 1 + 0.05 * np.sin(3 * w + 1) + 0.035 * np.sin(5 * w) + 0.02 * np.sin(11 * w)
    teile = [dreh(HEU, umriss * [0.94, 1], 36, lappen), balken(HOLZ, (0, 0, 0), (0.05, 2.65, 0.03), 0.07, 0.07)]
    zahl, je = 5200, 6
    t = np.sqrt(z.uniform(0, 1, zahl))
    h = np.interp(t, np.linspace(0, 1, len(umriss)), umriss[::-1, 1]) + z.normal(0, 0.03, zahl)
    r = np.interp(h, umriss[:, 1], umriss[:, 0])
    w = z.uniform(0, 2 * np.pi, zahl)
    r = r * lappen(w)
    aus = np.stack([np.cos(w), np.zeros(zahl), -np.sin(w)], 1)
    quer = np.stack([-np.sin(w), np.zeros(zahl), -np.cos(w)], 1)
    steil = np.interp(h, [0, 0.5, 1.2, 2.1], [-0.35, 0.05, 0.35, 0.9])[:, None]
    ab = aus * steil + [0, -1, 0] + quer * z.normal(0, 0.55, zahl)[:, None] + aus * z.normal(0.14, 0.16, zahl)[:, None]
    ab /= np.linalg.norm(ab, axis=1)[:, None]
    lang, dick = z.uniform(0.16, 0.42, zahl)[:, None], z.uniform(0.004, 0.009, zahl)[:, None]
    a = aus * (r * 0.96)[:, None] + np.stack([np.zeros(zahl), h, np.zeros(zahl)], 1)
    s = np.cross(ab, aus)
    s /= np.linalg.norm(s, axis=1)[:, None].clip(1e-6)
    m, e = a + ab * lang * 0.55 + aus * 0.012, a + ab * lang + aus * z.normal(0, 0.03, zahl)[:, None]
    p = np.stack([a - s * dick, a + s * dick, m - s * dick, m + s * dick, e], 1).reshape(-1, 3)
    n = np.repeat(aus * 0.8 + [0, 0.45, 0], 5, 0)
    f = np.array([[0, 1, 2], [1, 3, 2], [2, 3, 4]])
    tris = (np.arange(zahl)[:, None, None] * 5 + f[None]).reshape(-1, 3)
    uv = np.tile([[0.3, 0], [0.7, 0], [0.3, 0.5], [0.7, 0.5], [0.5, 1]], (zahl, 1))
    ton = np.repeat(np.clip(z.normal(0.5, 0.2, zahl), 0, 1), 5)
    teile.append(Part(HEU, p, n / np.linalg.norm(n, axis=1)[:, None], tris, uv, farbe(len(p), 0.95, ton)))
    schreibe("gelaende_haystack", teile)


if __name__ == "__main__":
    holzstoss()
    hackklotz()
    heu()
