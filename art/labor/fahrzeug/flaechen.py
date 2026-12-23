"""Kleine Kachelsätze für alles Künstliche am Auto: glatt, Lack mit Flocken, Kohlefaser, Gummi, Stoff."""

import os
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
TO = os.path.join(HERE, "..", "..", "..", "games", "labor", "textures")


def save(name, base, slope, rough, metal=None, ao=None, height=None):
    """base und rough 0–1, slope = Neigung in x und y"""
    n = rough.shape[0]
    one = np.ones((n, n))
    v = np.dstack([-slope[0], -slope[1], one])
    v /= np.linalg.norm(v, axis=2, keepdims=True)
    maps = {
        "base": np.dstack([base] * 3) if base.ndim == 2 else base,
        "norm": v * 0.5 + 0.5,
        "orm": np.dstack([one if ao is None else ao, rough, one if metal is None else metal]),
        "height": one * 0.5 if height is None else height,
    }
    for k, a in maps.items():
        to = os.path.join(TO, f"fahrzeug_{name}_{k}.png")
        Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)).save(to + ".neu", "PNG")
        os.replace(to + ".neu", to)


def noise(n, cells, seed, octaves=4):
    r, out, w = np.random.default_rng(seed), np.zeros((n, n)), 0
    x = np.arange(n) / n
    for o in range(octaves):
        c = cells << o
        g = r.random((c, c))
        i = np.floor(x * c).astype(int)
        t = x * c - i
        t = t * t * (3 - 2 * t)
        a, b = i % c, (i + 1) % c
        rows = g[a] * (1 - t)[:, None] + g[b] * t[:, None]
        out += (rows[:, a] * (1 - t) + rows[:, b] * t) * 0.5**o
        w += 0.5**o
    return out / w


def slope(h, k):
    return (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k, (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k


def flakes(n=1024, count=60000, seed=5):
    """Jede Flocke liegt etwas anders: Voronoi auf dem Ring"""
    r = np.random.default_rng(seed)
    best, tilt = np.full((n, n), 1e9), np.zeros((n, n, 2))
    p, a = r.random((count, 2)) * n, r.normal(0, 0.085, (count, 2))
    for (x, y), t in zip(p, a):
        i, j = np.arange(int(x) - 4, int(x) + 6), np.arange(int(y) - 4, int(y) + 6)
        d = (i[:, None] - x) ** 2 + (j[None] - y) ** 2
        at = np.ix_(i % n, j % n)
        near = d < best[at]
        best[at] = np.where(near, d, best[at])
        tilt[at] = np.where(near[..., None], t, tilt[at])
    return tilt[..., 0], tilt[..., 1]


if __name__ == "__main__":
    one = np.ones((64, 64))
    save("glatt", one, (one * 0, one * 0), one)
    dust = noise(1024, 6, 1, 6)
    save("lack", np.ones((1024, 1024)), flakes(), 0.92 + 0.16 * (dust - 0.5))
    # Köperbindung 2/2: Bündel gehen über zwei und unter zwei
    n, c = 512, 16
    y, x = np.mgrid[0:n, 0:n] / n * c
    i, j = np.floor(x).astype(int), np.floor(y).astype(int)
    over = (i + j) % 4 < 2
    u, v = x - i - 0.5, y - j - 0.5
    run = np.where(over, (y + 0 * x + i) % 2 - 1, (x + j) % 2 - 1)
    sx, sy = np.where(over, u * 0.55, run * 0.16), np.where(over, run * 0.16, v * 0.55)
    thread = 0.5 + 0.5 * np.sin(np.where(over, u, v) * 40)
    save(
        "kohle",
        0.55 + 0.35 * over + 0.1 * thread,
        (sx, sy),
        one[:1, :1] * 0 + 0.75 + 0.25 * thread,
        ao=1 - 0.35 * np.maximum(abs(u), abs(v)) ** 2 * 4,
    )
    g = noise(1024, 64, 2, 4)
    big = noise(1024, 5, 3, 5)
    save("gummi", 0.72 + 0.28 * big + 0.15 * (g - 0.5), slope(g, 2.2), 0.86 + 0.2 * (big - 0.5), height=g)
    y, x = np.mgrid[0:512, 0:512] / 512 * 64
    w = np.where((np.floor(x) + np.floor(y)) % 2 < 1, np.sin(np.pi * (x % 1)), np.sin(np.pi * (y % 1)))
    save("stoff", 0.75 + 0.25 * w, slope(w, 0.55), 0.95 + 0 * w, ao=0.6 + 0.4 * w, height=w)
    hair = noise(1024, 8, 4, 3)
    r = np.random.default_rng(8)
    lines = np.repeat(np.convolve(np.tile(r.random(1024), 3), np.ones(3) / 3, "same")[1024:2048][:, None], 1024, 1)
    save("metall", 0.94 + 0.06 * lines, slope(lines, 0.12), 0.85 + 0.25 * (hair - 0.5) + 0.2 * (lines - 0.5))
