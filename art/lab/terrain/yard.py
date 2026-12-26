import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "light"))
from form import Part, turn, colour, grid, emit
from masts import beam

WOOD, FIRELOG, HAY = "terrain_wood", "terrain_split", "terrain_hay"


def firelog(z, x, y, r, deep):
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
    a, b = -deep / 2 + z.normal(0, 0.018), deep / 2 + z.normal(0, 0.018)
    m = ring.mean(0)
    pose = lambda f, t: np.concatenate([m + (ring - m) * f, np.full((len(ring), 1), t)], 1)
    pipe = np.array([pose(0.96, a), pose(1, a + 0.012), pose(1, b - 0.012), pose(0.96, b)])
    coat = grid(WOOD, pipe, shut=(False, True))
    ends = [grid(FIRELOG, np.array([pose(0.96, t), pose(0.02, t)]), shut=(False, True), turn=t < 0) for t in (a, b)]
    return [coat, *ends]


def woodpile():
    z = np.random.default_rng(3)
    parts, wide, deep = [], 2.6, 0.42
    y, line = 0.16, 0
    while y < 1.42:
        x = -wide / 2 + 0.08 + (line % 2) * 0.06
        while x < wide / 2 - 0.06:
            parts += firelog(z, x + z.normal(0, 0.008), y + z.normal(0, 0.012), z.uniform(0.052, 0.072), deep)
            x += z.uniform(0.115, 0.14)
        y, line = y + 0.112, line + 1
    for x in (-wide / 2 - 0.06, wide / 2 + 0.06):
        for t, h in ((-0.2, 1.72), (0.2, 1.95)):
            parts.append(beam(WOOD, (x, -0.4, t), (x + 0.01, h, t), 0.075, 0.075))
    for t in (-0.16, 0.16):
        parts.append(beam(WOOD, (-wide / 2 - 0.1, 0.05, t), (wide / 2 + 0.1, 0.06, t), 0.09, 0.09))
    for i in range(5):
        t = -0.42 + i * 0.2
        h = 1.665 + (t + 0.2) * 0.575 + 0.028
        a, b = -wide / 2 - 0.24 + z.normal(0, 0.02), wide / 2 + 0.24 + z.normal(0, 0.02)
        parts.append(beam(WOOD, (a, h, t), (b, h + 0.01, t), 0.235, 0.026))
    emit("terrain_woodpile", parts)


def choppingblock():
    z = np.random.default_rng(8)
    rag = lambda w: 1 + 0.05 * np.sin(3 * w) + 0.03 * np.sin(7 * w + 2)
    parts = [turn(WOOD, [(0.29, -0.1), (0.26, 0.05), (0.245, 0.4), (0.235, 0.44)], 22, rag)]
    parts.append(turn(FIRELOG, [(0.235, 0.44), (0.12, 0.452), (0.004, 0.448)], 22, rag))
    parts.append(beam(FIRELOG, (0.05, 0.5, 0.0), (0.62, 0.86, 0.1), 0.028, 0.04))
    parts.append(beam("terrain_iron", (0.07, 0.43, 0.0), (0.0, 0.6, 0.0), 0.035, 0.09))
    for _ in range(14):
        w, r = z.uniform(0, 2 * np.pi), z.uniform(0.4, 1.0)
        for t in firelog(z, 0, 0, z.uniform(0.045, 0.065), 0.4):
            c, s = np.cos(w * 3), np.sin(w * 3)
            p = t.pos @ np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]]) + [np.cos(w) * r, 0.045, np.sin(w) * r]
            parts.append(Part(t.mat, p, t.nrm @ np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]]), t.tris, t.uv, t.col))
    emit("terrain_block", parts)


def hay():
    z = np.random.default_rng(12)
    silhouette = np.array(
        [(0.9, -0.05), (1.0, 0.15), (0.94, 0.5), (0.76, 1.0), (0.5, 1.5), (0.27, 1.9), (0.1, 2.12), (0.02, 2.18)]
    )
    rag = lambda w: 1 + 0.05 * np.sin(3 * w + 1) + 0.035 * np.sin(5 * w) + 0.02 * np.sin(11 * w)
    parts = [turn(HAY, silhouette * [0.94, 1], 36, rag), beam(WOOD, (0, 0, 0), (0.05, 2.65, 0.03), 0.07, 0.07)]
    number, je = 5200, 6
    t = np.sqrt(z.uniform(0, 1, number))
    h = np.interp(t, np.linspace(0, 1, len(silhouette)), silhouette[::-1, 1]) + z.normal(0, 0.03, number)
    r = np.interp(h, silhouette[:, 1], silhouette[:, 0])
    w = z.uniform(0, 2 * np.pi, number)
    r = r * rag(w)
    off = np.stack([np.cos(w), np.zeros(number), -np.sin(w)], 1)
    across = np.stack([-np.sin(w), np.zeros(number), -np.cos(w)], 1)
    steep = np.interp(h, [0, 0.5, 1.2, 2.1], [-0.35, 0.05, 0.35, 0.9])[:, None]
    down = (
        off * steep
        + [0, -1, 0]
        + across * z.normal(0, 0.55, number)[:, None]
        + off * z.normal(0.14, 0.16, number)[:, None]
    )
    down /= np.linalg.norm(down, axis=1)[:, None]
    long, thick = z.uniform(0.16, 0.42, number)[:, None], z.uniform(0.004, 0.009, number)[:, None]
    a = off * (r * 0.96)[:, None] + np.stack([np.zeros(number), h, np.zeros(number)], 1)
    s = np.cross(down, off)
    s /= np.linalg.norm(s, axis=1)[:, None].clip(1e-6)
    m, e = a + down * long * 0.55 + off * 0.012, a + down * long + off * z.normal(0, 0.03, number)[:, None]
    p = np.stack([a - s * thick, a + s * thick, m - s * thick, m + s * thick, e], 1).reshape(-1, 3)
    n = np.repeat(off * 0.8 + [0, 0.45, 0], 5, 0)
    f = np.array([[0, 1, 2], [1, 3, 2], [2, 3, 4]])
    tris = (np.arange(number)[:, None, None] * 5 + f[None]).reshape(-1, 3)
    uv = np.tile([[0.3, 0], [0.7, 0], [0.3, 0.5], [0.7, 0.5], [0.5, 1]], (number, 1))
    clay = np.repeat(np.clip(z.normal(0.5, 0.2, number), 0, 1), 5)
    parts.append(Part(HAY, p, n / np.linalg.norm(n, axis=1)[:, None], tris, uv, colour(len(p), 0.95, clay)))
    emit("terrain_haystack", parts)


if __name__ == "__main__":
    woodpile()
    choppingblock()
    hay()
