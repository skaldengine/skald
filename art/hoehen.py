"""Rauschen für Gelände: perlin, fbm mit wahlweise scharfen Graten, ss als weiche Stufe. Immer dieselben Zahlen."""

import numpy as np

rs = np.random.RandomState(3)
P = rs.permutation(4096)
G = rs.uniform(0, 2 * np.pi, 4096)
GX, GZ = np.cos(G), np.sin(G)


def perlin(x, z):
    i, j = np.floor(x).astype(np.int64), np.floor(z).astype(np.int64)
    f, g = x - i, z - j
    u, v = f * f * f * (f * (f * 6 - 15) + 10), g * g * g * (g * (g * 6 - 15) + 10)
    h = lambda a, b: (lambda k: GX[k] * (f - a) + GZ[k] * (g - b))(P[(P[(i + a) & 4095] + j + b) & 4095])
    return 1.5 * ((h(0, 0) * (1 - u) + h(1, 0) * u) * (1 - v) + (h(0, 1) * (1 - u) + h(1, 1) * u) * v)


def fbm(x, z, o=5, g=0.5, ridge=False):
    s = 0
    a = 1
    n = 0
    for k in range(o):
        v = perlin(x + 17.7 * k, z - 9.1 * k)
        s = s + a * ((1 - 2 * np.abs(v)) if ridge else v)
        n += a
        a *= g
        x, z = x * 1.62 + z * 1.18, z * 1.62 - x * 1.18
    return s / n


ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
