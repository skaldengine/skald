"""Netze und Laufhöhen des Bergtals. -> games/labor/models/himmel_{wiese,tal,berge,ferne}.skraw,
games/labor/himmel_tal.hgt. Je zwei Netze für nah und fern: Das Netz fürs Raytracing hat einen Fehler für alles."""

import struct

import numpy as np
from scipy.ndimage import gaussian_filter
from skraw import Part, write

from form import ROOT, fbm, hoehe, ss

OUT = ROOT + "/games/labor/"
RAND = 256.0


def gitter(a, b):
    i = np.arange(a * b).reshape(a, b)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    return np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])


def kachel(x0, z0, size, step):
    n = int(round(size / step)) + 1
    e = min(step, 0.1)
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y, erde, spur = hoehe(X, Z)
    nx = -(hoehe(X + e, Z)[0] - hoehe(X - e, Z)[0]) / (2 * e)
    nz = -(hoehe(X, Z + e)[0] - hoehe(X, Z - e)[0]) / (2 * e)
    kern = max(0.6 / step, 0.8)
    rand = np.minimum(np.minimum(X - x0, x0 + size - X), np.minimum(Z - z0, z0 + size - Z))
    ao = np.clip(1 + (Y - gaussian_filter(Y, kern, mode="nearest")) * 5 * ss(0, 1.2, rand), 0.55, 1)
    bunt = 0.5 + 0.5 * fbm(X * 0.09, Z * 0.09, 4)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([ao, erde, bunt * 0, 0 * ao], -1).reshape(-1, 4)
    nr = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    # Schürze: verdeckt Spalten zwischen verschieden feinen Kacheln
    i = np.arange(n * n).reshape(n, n)
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    k = np.arange(len(ring))
    k2, o = (k + 1) % len(ring), n * n
    t = [gitter(n, n), np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)]
    return Part(
        "himmel_boden",
        np.vstack([p, p[ring] - [0, 0.8, 0]]),
        np.vstack([nr, nr[ring]]),
        np.concatenate(t),
        None,
        np.vstack([c, c[ring]]),
    )


def tal():
    S = 32
    nah, fern = [], []
    for i in range(int(-RAND / S), int(RAND / S)):
        for j in range(int(-RAND / S), int(RAND / S)):
            d = np.hypot(max(abs(i * S + 16) - 16, 0), max(abs(j * S + 16 - 10) - 16, 0))
            step = 0.2 if d < 40 else 0.4 if d < 80 else 0.8
            (nah if d < 40 else fern).append(kachel(float(i * S), float(j * S), S, step))
    write(OUT + "models/himmel_wiese.skraw", nah)
    write(OUT + "models/himmel_tal.skraw", fern)


def berge():
    """Ringe um das Tal, nach außen gröber. Innen stoßen sie unter den Rand der Kacheln"""
    n, m = 620, 2400
    R = 250 * (5950 / 250) ** np.linspace(0, 1, n)
    T = np.linspace(0, 2 * np.pi, m, endpoint=False)
    RR, TT = np.meshgrid(R, T, indexing="ij")
    # Der innerste Ring folgt dem Quadrat der Kacheln
    q = 1 / np.maximum(np.abs(np.cos(TT)), np.abs(np.sin(TT)))
    RR = RR * (1 + (q - 1) * ss(700, 260, RR))
    X, Z = RR * np.cos(TT), RR * np.sin(TT)
    Y = hoehe(X, Z)[0]
    Y[np.maximum(np.abs(X), np.abs(Z)) < RAND] -= 0.6
    e = np.maximum(RR * 0.0022, 0.4)
    nx = -(hoehe(X + e, Z)[0] - hoehe(X - e, Z)[0]) / (2 * e)
    nz = -(hoehe(X, Z + e)[0] - hoehe(X, Z - e)[0]) / (2 * e)
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    if np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])[1] < 0:
        t = t[:, ::-1]
    steil = np.hypot(nx, nz)
    gras = ss(0.95, 0.55, steil + 0.35 * fbm(X * 0.012, Z * 0.012, 5))
    gras = gras * ss(760, 430, Y + 130 * fbm(X * 0.004, Z * 0.004, 4))
    ao = np.clip(0.8 + (Y - gaussian_filter(Y, 5, mode="nearest")) / RR * 14, 0.45, 1)
    col = np.stack([ao, 0 * ao, 0.5 + 0 * ao, gras], -1).reshape(-1, 4)
    nr = np.stack([nx, 0 * nx + 1, nz], -1).reshape(-1, 3)
    grenze = int(np.searchsorted(R, 1100))
    fern = t.min(1) // m >= grenze
    for name, k in (("berge", ~fern), ("ferne", fern)):
        q, neu = np.unique(t[k], return_inverse=True)
        teil = Part("himmel_berg", pos[q], nr[q], neu.reshape(-1, 3), None, col[q])
        write(OUT + f"models/himmel_{name}.skraw", [teil])


def hoehen():
    a = np.arange(-RAND, RAND + 0.01, 0.5)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = hoehe(X, Z)[0].astype("<f4")
    with open(OUT + "himmel_tal.hgt", "wb") as f:
        f.write(struct.pack("<4sIff", b"SKHF", len(a), -RAND, 0.5) + Y.tobytes())
    print("Höhen", Y.shape, Y.min(), Y.max(), flush=True)
