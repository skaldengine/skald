"""Netz des Bodens in Kacheln und die Höhenkarte"""

import struct

import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates

from skraw import Part, write
from terrain import ss
from .verlauf import MUND, SPIEL, abstand, felder, pfad_x, ufer


def kachel(x0, z0, size, step, skirt=0.6):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    e = min(step, 0.08)
    Y, so, mo = felder(X, Z)
    nx = -(felder(X + e, Z)[0] - felder(X - e, Z)[0]) / (2 * e)
    nz = -(felder(X, Z + e)[0] - felder(X, Z - e)[0]) / (2 * e)
    N = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    w = 3.0
    g = np.arange(-w, size + w + 0.1, 0.25)
    gx, gz = np.meshgrid(x0 + g, z0 + g, indexing="ij")
    weit = map_coordinates(
        gaussian_filter(felder(gx, gz)[0], 4, mode="nearest"), [(X - x0 + w) / 0.25, (Z - z0 + w) / 0.25], order=1
    )
    hell = np.clip(1 + (Y - weit) * 0.9, 0.4, 1)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([hell, so, mo, 0 * so], -1).reshape(-1, 4)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    mi = p[t].mean(1)
    t = t[~((np.abs(mi[:, 0] + 11.6) < 1.95) & (mi[:, 2] < MUND + 0.35) & (mi[:, 2] > MUND - 2.5) & (mi[:, 1] < 4.4))]
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    m = len(ring)
    s = p[ring] - [0, skirt, 0]
    k = np.arange(m)
    k2 = (k + 1) % m
    o = n * n
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)])
    return Part("terrain", np.vstack([p, s]), np.vstack([N, N[ring]]), t, None, np.vstack([c, c[ring]]))


def boden():
    from concurrent.futures import ProcessPoolExecutor

    S = 10
    J = []
    for i in range(-12, 12):
        for j in range(-12, 12):
            gx, gz = np.meshgrid(i * S + np.arange(1, 10, 2.0), j * S + np.arange(1, 10, 2.0))
            D = abstand(gx, gz)[0].min()
            J.append((float(i * S), float(j * S), S, 0.085 if D < 0 and j < 6 else 0.14 if D < 12 else 0.5))
    with ProcessPoolExecutor(4) as ex:
        V = list(ex.map(kachel, *zip(*J), chunksize=6))
    write(SPIEL + "models/klamm.skraw", V)
    print("Boden", sum(len(v.tris) for v in V), flush=True)


def hoehen():
    a = np.arange(-120, 120.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = felder(X, Z)[0] + 0.045 * ss(1.9, 1.5, np.abs(X - pfad_x(Z))) * ss(-24, -22, Z) * ss(75, 73, Z)
    ud, uy = ufer(X, Z)
    Y = np.where((ud < 1.25) & (Z < MUND + 0.4), uy, Y).astype("<f4")
    open(SPIEL + "klamm.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -120.0, 0.25) + Y.tobytes())
    print("Höhen", Y.shape, Y.min(), Y.max(), flush=True)


def boden_y(x, z):
    return felder(np.asarray(x, float), np.asarray(z, float))[0]
