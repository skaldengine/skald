import numpy as np
from sdf import F, V, box, noise, rot, st
from stuffs import down, hsh, cuboid, rough, tl

PASSAGE = 3.6


def X(p):
    return p[:, 0], p[:, 1], p[:, 2]


def moss(P, N, C):
    C[:, 1] = 0
    n = noise(P, 0.9, 4, seed=4)
    C[:, 3] = np.clip(st(-0.1, 0.45, n + 0.35 * N[:, 1] - 0.16 * P[:, 1] + 0.10), 0, 1)


def merlons(u, y, v, long, s, foot=PASSAGE):
    d = np.maximum(np.maximum(down(u) - long, down(v) - 0.225), np.maximum(foot - 0.3 - y, y - foot - 1.62))
    gap = np.maximum(down(np.mod(u + 1.0, 2.0) - 1.0) - 0.36, foot + 0.92 - y)
    d = np.maximum(d, -gap)
    d, _ = cuboid(d, np.where(down(v) > 0.2, u, v), y, s, 0.52, 0.30, 0.02)
    upper = np.where(down(np.mod(u + 1.0, 2.0) - 1.0) < 0.40, foot + 0.92, foot + 1.62)
    slab = np.maximum(np.maximum(down(u) - long, down(v) - 0.29), down(y - upper) - 0.055)
    return np.minimum(d, slab + 0.012 * noise(np.stack([u, y, v], 1), 3, 2, seed=3))


def torso(p, s, long=3.0, deep=-1.6):
    x, y, z = X(p)
    on = 0.10 * np.clip(1.6 - y, 0, 4)
    d = np.maximum(np.maximum(down(x) - long, down(z) - 1.1 - on), np.maximum(deep - y, y - PASSAGE + 0.02))
    d, _ = cuboid(d, x, y, s, 0.86, 0.44, 0.034)
    j = np.floor(x / 0.75)
    f = np.minimum(x / 0.75 - j, 1 - x / 0.75 + j) * 0.75
    k = np.floor(z / 0.62 + 0.5 * (j % 2))
    g = z / 0.62 + 0.5 * (j % 2) - k
    f = np.minimum(f, np.minimum(g, 1 - g) * 0.62)
    way = np.maximum(
        np.maximum(down(x) - long, down(z) - 1.16), down(y - PASSAGE + 0.05) - 0.05 - 0.012 * (hsh(j, k, s) - 0.5)
    )
    return np.minimum(d, way + 0.03 * np.exp(-((f / 0.018) ** 2)))


def rampart(s):
    def f(p):
        x, y, z = X(p)
        d = np.minimum(torso(p, s), merlons(x, y, z - 0.875, 3.0, s + 1))
        slot = np.maximum(np.maximum(down(x - 0.4) - 0.09, down(y - 1.9) - 0.55), down(z) - 2)
        return rough(np.maximum(d, -np.where(z > -0.2, slot, 9)), p, s, 0.018)

    return tl(f, (-3.02, -1.6, -1.5), (3.02, 5.4, 1.5), 0.0200, "ai_stone", moss)


def chunk(p, listing):
    d = np.full(len(p), 9.0, F)
    for c, h, w, q in listing:
        near = down(p - V(*c)).max(1) < 1.4
        if near.any():
            d[near] = np.minimum(d[near], box(p[near], c, h, 0.05, rot("y", w) @ rot("x", q)))
    return d


def rubble(seed, number, wide, long):
    r = np.random.RandomState(seed)
    B = []
    for _ in range(number):
        z = r.uniform(-long, long)
        x = r.normal(0, wide)
        rand = np.clip(down(x) / 1.4, 0, 1)
        g = r.uniform(0.10, 0.36)
        B.append(
            ((x, -0.10 + rand * r.uniform(0, 0.55), z), (g * 1.5, g * 0.8, g), r.uniform(0, 180), r.uniform(-25, 25))
        )
    return B


def breach():
    B = rubble(5, 60, 1.5, 2.6)
    B = [b for b in B if down(b[0][0]) > 0.95 or b[1][1] < 0.11]

    def f(p):
        x, y, z = X(p)
        d = np.minimum(torso(p, 31), merlons(x, y, z - 0.875, 3.0, 32))
        i, j = np.floor(x / 0.43 + 0.5 * (np.floor(y / 0.44) % 2)), np.floor(y / 0.44)
        hole = down(x) - (1.15 + 0.34 * np.maximum(y, 0) + 0.45 * hsh(i, j, 3) + 0.25 * noise(p, 1.1, 2, seed=7))
        d = np.maximum(d, -np.maximum(hole, 0.0 - y))
        ground = np.maximum(np.maximum(down(x) - 2.2, down(z) - 1.3), np.maximum(-1.6 - y, y - 0.02))
        return rough(np.minimum(np.minimum(d, ground), chunk(p, B)), p, 33, 0.022)

    return tl(f, (-3.4, -1.6, -3.3), (3.4, 5.4, 3.3), 0.0210, "ai_stone", moss)


def corner():
    def f(p):
        x, y, z = X(p)
        on = 0.10 * np.clip(1.6 - y, 0, 6)
        q = np.maximum(down(x), down(z))
        d = np.maximum(q - 2.7 - on, np.maximum(-3.9 - y, y - PASSAGE))
        d, _ = cuboid(d, np.where(down(x) > down(z), z, x), y, 41, 0.92, 0.46, 0.036)
        collar = np.maximum(down(q - 2.72) - 0.12, down(y - PASSAGE + 0.22) - 0.13)
        d = np.minimum(d, collar)
        d = np.minimum(d, merlons(x, y, z - 2.5, 2.72, 42))
        d = np.minimum(d, merlons(z, y, x - 2.5, 2.72, 43))
        inside = np.maximum(down(x + 2.05) - 0.65, down(z + 2.5) - 0.2)
        inside = np.minimum(inside, np.maximum(down(z + 2.05) - 0.65, down(x + 2.5) - 0.2))
        return rough(np.minimum(d, np.maximum(inside, down(y - PASSAGE - 0.35) - 0.55)), p, 44, 0.018)

    return tl(f, (-3.4, -3.9, -3.4), (3.4, 5.4, 3.4), 0.0230, "ai_stone", moss)


def gatehouse():
    def f(p):
        x, y, z = X(p)
        on = 0.09 * np.clip(1.6 - y, 0, 6)
        d = np.maximum(np.maximum(down(x) - 3.5 - on, down(z) - 2.4 - on), np.maximum(-3.9 - y, y - PASSAGE))
        d, _ = cuboid(d, np.where(down(z) > 2.3, x, z), y, 51, 0.92, 0.46, 0.036)
        r = np.hypot(x, np.maximum(y - 1.55, 0))
        passage = np.maximum(r - 1.6, -0.02 - y)
        d = np.maximum(d, -passage)
        w = np.arctan2(np.maximum(y - 1.55, 0), x)
        i = np.floor(w * 5.1)
        fr = np.minimum(w * 5.1 - i, 1 - w * 5.1 + i) * 0.32
        ring = np.maximum(np.maximum(down(r - 1.79) - 0.19, down(down(z) - 2.42) - 0.10), 0.0 - y)
        d = np.minimum(d, ring + 0.03 * np.exp(-((fr / 0.014) ** 2)) + 0.02 * (hsh(i, 1) - 0.5))
        d = np.minimum(d, merlons(x, y, z - 2.2, 3.5, 52))
        for a in (-1, 1):
            side = np.maximum(merlons(z, y, x - a * 3.28, 2.4, 53), 0.1 - z)
            d = np.minimum(d, side)
        d = np.minimum(d, np.maximum(np.maximum(down(x) - 3.5, down(z + 2.2) - 0.18), down(y - PASSAGE - 0.3) - 0.5))
        return rough(d, p, 54, 0.018)

    return tl(f, (-4.0, -3.9, -3.0), (4.0, 5.4, 3.0), 0.0230, "ai_stone", moss)


def stairs():
    n = 18

    def f(p):
        x, y, z = X(p)
        k = np.clip(np.floor((x + 3.4) / 0.3) + 1, 0, n)
        down_ = np.where(x > 2.0, PASSAGE, k * 0.2)
        d = np.maximum(np.maximum(down(x) - 3.4, down(z) - 0.72), np.maximum(-0.8 - y, (y - down_) * 0.8))
        d, _ = cuboid(d, x, y, 61, 0.6, 0.40, 0.026)
        cheek = np.maximum(down(z + 0.66) - 0.10, down(x) - 3.4)
        cheek = np.maximum(cheek, np.maximum(-0.8 - y, (y - np.clip((x + 3.7) / 0.3 * 0.2, 0, PASSAGE) - 0.10) * 0.8))
        return rough(np.minimum(d, cheek), p, 62, 0.012)

    return tl(f, (-3.5, -0.8, -0.9), (3.5, 3.9, 0.8), 0.0150, "ai_stone", moss)
