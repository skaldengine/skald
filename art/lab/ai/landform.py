import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, ROOT + "/art")
from heights import fbm, ss
from skraw import Part, write

GAME = ROOT + "/tests/lab/"
W, O, N, S = -18.0, 18.0, -16.0, 14.0
DEPTH = 3.1


def casing(x, z):
    a, b = np.abs(x) - O, np.abs(z - (N + S) / 2) - (S - N) / 2
    return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0)


def way(x, z):
    m = 3.5 * np.sin((z - 26) * 0.07) * ss(26, 40, z)
    return np.abs(x - m) + 30 * ss(-2, -6, z)


def fields(x, z):
    d = casing(x, z)
    soft = fbm(x * 0.05, z * 0.05, 4)
    fern = ss(30, 100, np.hypot(x, z))
    y = 1.5 * soft * ss(12, 26, d) + fern * (7 + 9 * fbm(x * 0.018 + 5, z * 0.018, 4))
    y = y + 0.05 * fbm(x * 0.6, z * 0.6, 4) + 0.012 * fbm(x * 3.1, z * 3.1, 3)
    y = y * (1 - ss(5, 0.5, way(x, z)) * ss(75, 50, z) * 0.8)
    wo = np.maximum(ss(9, 13, z), ss(12, 17, x))
    q = d + 0.5 * fbm(x * 0.21, z * 0.21, 3)
    flat = ss(17, 27, x) * ss(8, 18, z)
    off = 9.4 + 0.4 * soft
    g = ss(1.5, 2.9, q) * (1 - ss(off - 1.7 + 0.6 * flat, off + 7.5 * flat, q))
    finish = ss(-23, -14, x) * ss(-20, -12, z)
    rubble = ss(6.2, 1.2, np.abs(z + 4.1)) * ss(25.5, 19.5, x) * ss(14, 17, x)
    g = g * wo * finish
    y = y - DEPTH * g * (1 - 0.93 * rubble)
    deep = np.exp(-(((q - 5.6) / 1.0) ** 2)) * wo * finish * (1 - rubble)
    y = y - 0.28 * deep
    yard = ss(0.5, -3, d) * (0.65 + 0.5 * fbm(x * 0.23 + 3, z * 0.23, 4))
    route = ss(2.6, 0.9, way(x, z) + 0.9 * fbm(x * 0.5, z * 0.5, 4))
    earth = np.clip(np.maximum.reduce([yard, route, 0.75 * g + 0.4 * deep, rubble * g]), 0, 1)
    return y, earth, 1 - 0.35 * g


def darn(x0, z0, size, step, skirt=0.3):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y, earth, ao = fields(X, Z)
    e = min(step, 0.06)
    nx = -(fields(X + e, Z)[0] - fields(X - e, Z)[0]) / (2 * e)
    nz = -(fields(X, Z + e)[0] - fields(X, Z - e)[0]) / (2 * e)
    n3 = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([ao, earth, 0 * ao, 0 * ao], -1).reshape(-1, 4)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    m, o = len(ring), n * n
    k, k2 = np.arange(m), (np.arange(m) + 1) % m
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)])
    return Part(
        "ai_ground",
        np.vstack([p, p[ring] - [0, skirt, 0]]),
        np.vstack([n3, n3[ring]]),
        t,
        None,
        np.vstack([c, c[ring]]),
    )


def make():
    parts = []
    for i in range(-15, 15):
        for j in range(-15, 15):
            x, z = i * 8 + 4, j * 8 + 4
            r = max(abs(x), abs(z))
            parts.append(darn(i * 8, j * 8, 8, 0.1 if r < 37 else 0.25 if r < 62 else 0.5))
    write(GAME + "models/ai_ground.skraw", parts)
    a = np.arange(-120, 120.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = fields(X, Z)[0].astype("<f4")
    open(GAME + "ai.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -120.0, 0.25) + Y.tobytes())
    print("heights", Y.shape, Y.min(), Y.max(), sum(len(t.tris) for t in parts), "triangles")


if __name__ == "__main__":
    make()
