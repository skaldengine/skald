"""Pixeldinge von schräg oben: Bäume, Büsche, Gras, Säulen, Laternen, Kristalle, Steinkreis."""

import numpy as np

from core import fbm, grid, image, noise, normals, pick, ramp, rgb, rim, sheet
from meadow import GRASS, STONE

GREEN = ramp("14343c 1d4d45 2c6d4a 4c8f4c 82b355 cbd973")
AMBER = ramp("4a1f3a 7f2f3c b84e38 e07f3c f4b552 ffe59a")
PINK = ramp("43254f 733a68 b0547d dd829a f6b6b6 ffe6dc")
BARK = ramp("251a30 432c40 68454a 93695a")
GEM = ramp("1b3f7a 2f86c0 63d0e2 baf6f0 ffffff")
EDGE = "141129"


class Paper:
    """Farbe, Höhe und Leuchten eines Dings, Stück für Stück"""

    def __init__(self, w, h):
        self.x, self.y = grid(w, h)
        self.c, self.h = np.zeros((h, w, 4)), np.zeros((h, w))
        self.g = np.zeros((h, w, 4)) + [0, 0, 0, 1]

    def put(self, on, colors, light, high=1.0):
        c = pick(colors, np.clip(np.broadcast_to(light, on.shape), 0, 0.999))
        self.c[on] = np.dstack([c, np.ones(on.shape)])[on]
        self.h[on] = np.broadcast_to(high, on.shape)[on]
        self.g[on] = [0, 0, 0, 1]

    def glow(self, on, color, k):
        self.g[on & (self.c[..., 3] > 0)] = [*(rgb(color) * k), 1]

    def done(self, strength=0.6, edge=EDGE):
        on = self.c[..., 3] > 0
        c = rim(self.c, edge) if edge else self.c
        return c, image(normals(np.where(on, self.h, 0), strength), np.ones(on.shape)), self.g


def oval(x, y, cx, cy, a, b):
    return ((x - cx) / a) ** 2 + ((y - cy) / b) ** 2


def tree(colors, seed=0, w=64, h=80):
    """Laubbaum: Stamm mit Wurzeln, Krone aus runden Büscheln, jedes oben hell"""
    p = Paper(w, h)
    x, y, rng = p.x, p.y, np.random.default_rng(seed)
    mx, low = w / 2, h - 3
    half = 3.4 + np.clip((y - low + 7) / 7, 0, 1) ** 2 * 4 + (y < low - 20) * 1.5
    p.put(
        (np.abs(x - mx) < half) & (y > low - 30) & (y < low),
        BARK,
        0.55 - (x - mx) * 0.07 + (noise(x / 1.4, y / 5, 0, seed) - 0.5) * 0.7,
        3 - np.abs(x - mx) * 0.5,
    )
    puffs = []
    for i in range(19):
        a = i * 2.4 + rng.uniform(0, 0.6)
        r = np.sqrt((i + 0.5) / 19)
        puffs.append((mx + np.cos(a) * r * w * 0.31, low - 44 + np.sin(a) * r * h * 0.24, rng.uniform(7.5, 11.5)))
    for cx, cy, r in sorted(puffs, key=lambda q: q[1]):
        rag = (fbm(x / 3, y / 3, 2, 0, seed + 3) - 0.5) * 0.9
        d = oval(x, y, cx, cy, r, r * 0.84) + rag
        light = 0.62 - (y - cy) / r * 0.24 - (x - cx) / r * 0.12 - (cy - (low - 44)) / h * 0.55
        light += (noise(x / 1.6, y / 1.6, 0, seed + 5) - 0.5) * 0.34 - (d > 0.72) * 0.16
        p.put(d < 1, colors, light, 14 - (cy - low + 44) * 0.12 + 4 * (1 - d))
    return p.done(0.45)


def bush(colors, seed=0, berries=None):
    p = Paper(28, 24)
    x, y, rng = p.x, p.y, np.random.default_rng(seed)
    for cx, cy, r in ((9, 12, 6), (19, 12, 6.4), (14, 9, 7), (8, 17, 5), (20, 17, 5), (14, 17, 6)):
        d = oval(x, y, cx, cy, r, r * 0.85) + (fbm(x / 2.5, y / 2.5, 2, 0, seed) - 0.5) * 0.8
        light = 0.60 - (y - cy) / r * 0.24 - (x - cx) / r * 0.10 - (cy - 12) * 0.03
        p.put(d < 1, colors, light + (noise(x / 1.4, y / 1.4, 0, seed + 1) - 0.5) * 0.35, 6 + 3 * (1 - d))
    if berries is not None:
        for _ in range(9):
            bx, by = rng.integers(5, 23), rng.integers(6, 19)
            on = oval(x, y, bx + 0.5, by + 0.5, 1.2, 1.2) < 1
            p.put(on & (p.c[..., 3] > 0), berries, 0.8 - (y - by) * 0.2, 10)
    return p.done(0.5)


def blades(seed=0, frames=4, colors=GRASS, tall=11):
    """Hohes Gras, je Bild ein anderes Büschel. Lässt sich abschlagen"""
    out = []
    for i in range(frames):
        p = Paper(16, 16)
        rng = np.random.default_rng(seed + i)
        for _ in range(11):
            px, up, lean = rng.uniform(2, 14), rng.uniform(tall * 0.5, tall), rng.uniform(-3, 3)
            for k in range(int(up)):
                t = k / up
                gx, gy = int(px + lean * t * t), 15 - k
                if 0 <= gx < 16:
                    p.put((np.floor(p.x) == gx) & (np.floor(p.y) == gy), colors, 0.28 + t * 0.62, k * 0.4)
        out.append(p.done(0.4, None))
    return merge(out)


def flowers(seed=0):
    """Vier Sorten Blumen nebeneinander"""
    out = []
    for i, c in enumerate((AMBER, PINK, GEM, STONE)):
        p = Paper(16, 16)
        rng = np.random.default_rng(seed + i)
        for _ in range(5):
            px, py = rng.integers(2, 14), rng.integers(4, 12)
            for k in range(1, 4):
                p.put((np.floor(p.x) == px) & (np.floor(p.y) == py + k), GRASS, 0.75 - k * 0.12)
            p.put(oval(p.x, p.y, px + 0.5, py + 0.5, 1.6, 1.6) < 1, c, 0.85 - (p.y - py) * 0.12, 2)
            p.put((np.floor(p.x) == px) & (np.floor(p.y) == py), c, 0.99, 2)
        out.append(p.done(0.4, None))
    return merge(out)


def merge(parts, columns=None):
    return tuple(sheet([q[k] for q in parts], columns) for k in range(3))


def pillar(tall=30, seed=0, broken=False):
    p = Paper(24, 48)
    x, y = p.x, p.y
    low, mx = 45, 12
    p.put(oval(x, y, mx, low - 3, 9, 4) < 1, STONE, 0.45 - (y - low) * 0.03, 2)
    p.put((np.abs(x - mx) < 8) & (y > low - 6) & (y < low - 3), STONE, 0.66 - (x - mx) * 0.03, 3)
    top = low - 4 - tall
    cut = top + (noise(x / 2.5, x * 0 + seed, 0, seed) * 7 if broken else 0)
    on = (np.abs(x - mx) < 5.6) & (y > cut) & (y < low - 5)
    groove = np.abs((x - mx + 20) % 3 - 1) < 0.6
    v = 0.62 - (x - mx) * 0.055 - groove * 0.14 + (noise(x / 3, y / 3, 0, seed) - 0.5) * 0.3
    v -= (np.abs((y - top) % 10 - 0.5) < 0.6) * 0.24
    p.put(on, STONE, v, 6 - np.abs(x - mx) * 0.7)
    if broken:
        p.put(on & (y < cut + 2), STONE, 0.95, 7)
    else:
        p.put((np.abs(x - mx) < 7.6) & (np.abs(y - top) < 2.4), STONE, 0.78 - (y - top) * 0.10 - (x - mx) * 0.02, 7)
        p.put(oval(x, y, mx, top - 2.4, 7.6, 2) < 1, STONE, 0.9, 7)
    vine = noise(x / 3, y / 6, 0, seed + 7) > 0.66
    p.put(on & vine, GRASS, 0.75 - (x - mx) * 0.04 - (y - top) * 0.006, 7)
    return p.done(0.6)


def lantern():
    """Steinlaterne, ihr Fenster leuchtet"""
    p = Paper(20, 32)
    x, y, mx, low = p.x, p.y, 10, 29
    p.put((np.abs(x - mx) < 5.6) & (np.abs(y - low + 2) < 2), STONE, 0.45 - (x - mx) * 0.03, 2)
    p.put((np.abs(x - mx) < 2.8) & (y > low - 13) & (y < low - 3), STONE, 0.60 - (x - mx) * 0.09, 4)
    p.put((np.abs(x - mx) < 5.6) & (y > low - 21) & (y < low - 12), STONE, 0.62 - (x - mx) * 0.05, 5)
    roof = low - 21
    p.put(
        (np.abs(x - mx) < 8 - (roof - y) * 1.1) & (y > roof - 6) & (y < roof + 1.2),
        STONE,
        0.72 - (x - mx) * 0.05 + (y < roof - 3) * 0.1,
        7,
    )
    win = (np.abs(x - mx) < 3) & (y > low - 19) & (y < low - 13.5)
    p.put(win, AMBER, 0.95 - np.hypot(x - mx, y - low + 15.5) * 0.10, 5)
    p.glow(win, "ffb14e", 0.9)
    return p.done(0.6)


def crystal(frames=6):
    """Kristall, der in der Luft dreht"""
    out = []
    for i in range(frames):
        p = Paper(16, 24)
        x, y = p.x, p.y
        a = i / frames * np.pi / 2
        dx, dy = np.abs(x - 8), y - 12
        on = dx / 5.4 + np.abs(dy) / 9 < 1
        edges = [np.sin(a + k * np.pi / 2 - np.pi / 2) * 5.4 * (1 - np.abs(dy) / 9) for k in range(3)]
        side = (x - 8 > edges[1]).astype(float)
        v = 0.42 + (1 - side) * 0.30 - (dy > 0) * 0.16 + (np.abs(x - 8 - edges[1]) < 0.7) * 0.3
        p.put(on, GEM, v, 5 - dx * 0.8)
        p.glow(on, "4fd6e8", 0.34)
        p.glow(on & (v > 0.7), "bff8ff", 0.5)
        out.append(p.done(0.8, "0f2350"))
    return merge(out)


def shrine():
    """Steinkreis mit drei Fassungen und einer Rune in der Mitte. `lit` gibt nur das Leuchtende"""
    p = Paper(96, 64)
    x, y, cx, cy = p.x, p.y, 48, 34
    for k, (a, b, v) in enumerate(((44, 27, 0.40), (42, 25, 0.62), (32, 18.6, 0.34), (31, 17.6, 0.52))):
        d = oval(x, y, cx, cy + (2 if k == 0 else 0), a, b)
        ang = np.arctan2((y - cy) / b, (x - cx) / a)
        tile = noise(np.floor(ang * 3.5) * 2.3 + 40, np.zeros_like(x) + k * 3.1, 0, 4)
        gap = np.abs((ang * 3.5) % 1 - 0.5) > 0.44
        w = v + (tile - 0.5) * 0.16 + (noise(x / 2, y / 2, 0, 8) - 0.5) * 0.18 - (gap & (k % 2 == 1)) * 0.2
        p.put(d < 1, STONE, w - (y - cy) * 0.002, 2 + k)
    r = np.sqrt(oval(x, y, cx, cy, 1, 0.58))
    ang = np.arctan2((y - cy) / 0.58, x - cx)
    rune = (
        (np.abs(r - 20) < 1.0)
        | (np.abs(r - 11) < 0.9)
        | ((np.abs(np.sin(ang * 1.5 + 0.785)) < 0.07) & (r > 11) & (r < 20))
    )
    p.put(rune, GEM, 0.32, 3)
    p.glow(rune, "55e0ea", 0.8)
    for k in range(3):
        a = np.pi / 2 + k * 2 * np.pi / 3
        sx, sy = cx + np.cos(a) * 36, cy + np.sin(a) * 21 * 0.98
        p.put(oval(x, y, sx, sy + 1, 6, 4.6) < 1, STONE, 0.30, 5)
        p.put(oval(x, y, sx, sy - 1.5, 6, 4) < 1, STONE, 0.80 - (y - sy) * 0.04, 7)
        p.put(oval(x, y, sx, sy - 1.5, 3, 1.8) < 1, STONE, 0.08, 4)
    return p.done(0.5)


def pot():
    p = Paper(16, 18)
    x, y = p.x, p.y
    clay = ramp("4a2436 7d3f3f b0614a d89262 f3c78e")
    d = oval(x, y, 8, 11, 5.6, 5.2)
    p.put(d < 1, clay, 0.62 - (x - 8) * 0.07 - (y - 11) * 0.05, 5 - d * 4)
    p.put((d < 1) & (np.abs(y - 11 - np.sin(x * 1.6)) < 0.8), clay, 0.95, 5)
    p.put((np.abs(x - 8) < 3.6) & (np.abs(y - 5.5) < 1.5), clay, 0.75 - (x - 8) * 0.08, 4)
    p.put(oval(x, y, 8, 4.4, 3.2, 1.0) < 1, clay, 0.05, 1)
    return p.done(0.7)
