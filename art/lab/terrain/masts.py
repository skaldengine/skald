import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "light"))
from form import turn, grid, emit

WOOD, IRON, STONE = "terrain_wood", "terrain_iron", "terrain_stone"


def beam(mat, a, b, thick, high):
    a, b = np.asarray(a, float), np.asarray(b, float)
    t = (b - a) / np.linalg.norm(b - a)
    s = np.cross(t, [0, 1, 0]) if abs(t[1]) < 0.9 else np.array([1.0, 0, 0])
    s /= np.linalg.norm(s)
    h = np.cross(s, t)
    x, y, f = thick / 2, high / 2, min(thick, high) * 0.14
    ring = [(-x + f, -y), (x - f, -y), (x, -y + f), (x, y - f), (x - f, y), (-x + f, y), (-x, y - f), (-x, -y + f)]
    side = np.array([s * u + h * v for u, v in ring])
    layers = [a + side * 0.01, a + side * 0.86, a + t * f + side]
    layers += [b - t * f + side, b + side * 0.86, b + side * 0.01]
    return grid(mat, np.array(layers), shut=(False, True))


def mast():
    chance = np.random.default_rng(5)
    high = np.linspace(-1.2, 7.6, 15)
    thick = np.interp(high, [-1.2, 7.6], [0.155, 0.095]) * (1 + chance.normal(0, 0.014, 15))
    profile = [(r, y) for r, y in zip(thick, high)] + [(0.05, 7.68), (0.002, 7.69)]
    rag = lambda w: 1 + 0.018 * np.sin(5 * w + 1) + 0.012 * np.sin(11 * w)
    parts = [turn(WOOD, profile, 14, rag)]
    parts.append(beam(WOOD, (-0.95, 7.0, -0.13), (0.95, 7.02, -0.13), 0.1, 0.13))
    for x in (-1, 1):
        parts.append(beam(IRON, (x * 0.1, 6.35, -0.1), (x * 0.62, 6.95, -0.16), 0.012, 0.045))
    bell = [(0.018, -0.1), (0.018, 0.02), (0.052, 0.02), (0.058, 0.05), (0.04, 0.075), (0.03, 0.09), (0.045, 0.115),
              (0.035, 0.15), (0.004, 0.155)]
    for x in (-0.8, 0.8):
        parts.append(turn("terrain_glaze", bell, 14, middle=(x, 7.13, -0.13)))
    emit("terrain_mast", parts)


def post():
    r = np.array([(-0.085, -0.075), (0.085, -0.075), (0.085, 0.075), (-0.085, 0.075)])
    f = 0.018
    ring = []
    for i, p in enumerate(r):
        for q in (r[i - 1], r[(i + 1) % 4]):
            ring.append(p + (q - p) / np.linalg.norm(q - p) * f)
    ring = np.array(ring)
    layers = [(1.15, -0.4), (1.05, 0.02), (1.0, 0.72), (0.86, 0.79), (0.01, 0.82)]
    p = np.array([[(x * k, y + (z * 0.25 if y > 0.7 else 0), z * k) for x, z in ring] for k, y in layers])
    emit("terrain_marker", [grid(STONE, p, shut=(False, True), turn=True)])


def signpost():
    parts = [beam(WOOD, (0, -0.5, 0), (0.03, 2.35, 0.02), 0.12, 0.12)]
    parts.append(beam(WOOD, (-0.1, 2.06, 0.075), (0.92, 2.12, 0.075), 0.03, 0.2))
    parts.append(beam(WOOD, (0.12, 1.78, -0.075), (-0.8, 1.74, -0.075), 0.03, 0.19))
    emit("terrain_signpost", parts)


if __name__ == "__main__":
    mast()
    post()
    signpost()
