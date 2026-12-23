"""Gelände der Szene ki: Hof, Graben im Süden und Osten, Weg, Wiese und Hügel.
-> games/labor/models/ki_boden.skraw, games/labor/ki.hgt"""

import os
import struct
import sys

import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, ROOT + "/art")
from skraw import Part, write
from terrain import fbm, ss

SPIEL = ROOT + "/games/labor/"
# Mauerring: Mittellinien der vier Mauern
W, O, N, S = -18.0, 18.0, -16.0, 14.0
TIEFE = 3.1


def kasten(x, z):
    """Abstand zum Mauerring, innen negativ"""
    a, b = np.abs(x) - O, np.abs(z - (N + S) / 2) - (S - N) / 2
    return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0)


def weg(x, z):
    """Abstand zur Mitte des Wegs"""
    m = 3.5 * np.sin((z - 26) * 0.07) * ss(26, 40, z)
    return np.abs(x - m) + 30 * ss(-2, -6, z)


def fields(x, z):
    """Höhe, Erde (b), Verdeckung"""
    d = kasten(x, z)
    weich = fbm(x * 0.05, z * 0.05, 4)
    fern = ss(30, 100, np.hypot(x, z))
    y = 1.5 * weich * ss(12, 26, d) + fern * (7 + 9 * fbm(x * 0.018 + 5, z * 0.018, 4))
    y = y + 0.05 * fbm(x * 0.6, z * 0.6, 4) + 0.012 * fbm(x * 3.1, z * 3.1, 3)
    y = y * (1 - ss(5, 0.5, weg(x, z)) * ss(75, 50, z) * 0.8)
    # Graben: außen um die Mauer, nur im Süden und Osten
    wo = np.maximum(ss(9, 13, z), ss(12, 17, x))
    q = d + 0.5 * fbm(x * 0.21, z * 0.21, 3)
    flach = ss(17, 27, x) * ss(8, 18, z)  # im Südosten kommt man hinunter
    aus = 9.4 + 0.4 * weich
    g = ss(1.5, 2.9, q) * (1 - ss(aus - 1.7 + 0.6 * flach, aus + 7.5 * flach, q))
    ende = ss(-23, -14, x) * ss(-20, -12, z)
    # Vor der Bresche in der Ostmauer liegt Schutt, der Grund steigt bis zur Schwelle an
    schutt = ss(6.2, 1.2, np.abs(z + 4.1)) * ss(25.5, 19.5, x) * ss(14, 17, x)
    g = g * wo * ende
    y = y - TIEFE * g * (1 - 0.93 * schutt)
    # Bach im tiefsten Teil
    tief = np.exp(-(((q - 5.6) / 1.0) ** 2)) * wo * ende * (1 - schutt)
    y = y - 0.28 * tief
    hof = ss(0.5, -3, d) * (0.65 + 0.5 * fbm(x * 0.23 + 3, z * 0.23, 4))
    pfad = ss(2.6, 0.9, weg(x, z) + 0.9 * fbm(x * 0.5, z * 0.5, 4))
    erde = np.clip(np.maximum.reduce([hof, pfad, 0.75 * g + 0.4 * tief, schutt * g]), 0, 1)
    return y, erde, 1 - 0.35 * g


def flicken(x0, z0, size, step, skirt=0.3):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y, erde, ao = fields(X, Z)
    e = min(step, 0.06)
    nx = -(fields(X + e, Z)[0] - fields(X - e, Z)[0]) / (2 * e)
    nz = -(fields(X, Z + e)[0] - fields(X, Z - e)[0]) / (2 * e)
    n3 = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([ao, erde, 0 * ao, 0 * ao], -1).reshape(-1, 4)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    m, o = len(ring), n * n
    k, k2 = np.arange(m), (np.arange(m) + 1) % m
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)])
    return Part(
        "ki_boden", np.vstack([p, p[ring] - [0, skirt, 0]]), np.vstack([n3, n3[ring]]), t, None, np.vstack([c, c[ring]])
    )


def bauen():
    teile = []
    for i in range(-15, 15):
        for j in range(-15, 15):
            x, z = i * 8 + 4, j * 8 + 4
            r = max(abs(x), abs(z))
            teile.append(flicken(i * 8, j * 8, 8, 0.1 if r < 37 else 0.25 if r < 62 else 0.5))
    write(SPIEL + "models/ki_boden.skraw", teile)
    a = np.arange(-120, 120.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = fields(X, Z)[0].astype("<f4")
    open(SPIEL + "ki.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -120.0, 0.25) + Y.tobytes())
    print("Höhen", Y.shape, Y.min(), Y.max(), sum(len(t.tris) for t in teile), "Dreiecke")


if __name__ == "__main__":
    bauen()
