"""Einrichtung des Kellers und alles, was man aufhebt, wirft oder abbekommt. Von schräg oben, Licht von links oben."""

import numpy as np

from core import noise, ramp
from folk import DARK
from grove import AMBER, Paper, merge, oval
from hamlet import IRON, PANE, PLANK
from vermin import BONE, GOLD

SLATE = ramp("181830 2a3050 444e78 6c7ca4 a4b8d0 e0eef4")
BOOKS = [
    ramp("3a1428 7a2438 b84848"),
    ramp("142c34 28605c 5c9c84"),
    ramp("3a2a18 86602c d0a050"),
    ramp("1c2048 38488c 7088c4"),
]
INK = ramp("0a0820 1c1448 3c2c8c 7c6cdc")


def flame(p, x, y, cx, cy, k=0, size=1.0):
    """Kerzenflamme, k wackelt sie"""
    lean = np.sin(k * 1.6) * (cy - y) * 0.09
    on = oval(x - lean, y, cx, cy, 1.5 * size, (2.9 + 0.4 * np.sin(k * 2.3)) * size) < 1
    p.put(on, AMBER, 0.98 - (cy - y) * 0.06, 9)
    p.glow(on, "ffb858", 1.0)


def candles(frames=4):
    """Ständer mit drei Kerzen"""
    out = []
    for k in range(frames):
        p = Paper(24, 40)
        x, y, mx, low = p.x, p.y, 12, 37
        p.put(oval(x, y, mx, low - 1, 6, 2.2) < 1, GOLD, 0.45 - (x - mx) * 0.03, 2)
        p.put((np.abs(x - mx) < 1.1) & (y > low - 20) & (y < low - 1), GOLD, 0.55 - (x - mx) * 0.15, 4)
        arc = oval(x, y, mx, low - 22, 7.5, 6)
        p.put((arc < 1) & (arc > 0.6) & (y > low - 22), GOLD, 0.6 - (x - mx) * 0.03, 5)
        for i, (cx, up) in enumerate(((-7, 22), (0, 25), (7, 22))):
            p.put(
                (np.abs(x - mx - cx) < 1.6) & (y > low - up - 4) & (y < low - up + 1),
                BONE,
                0.85 - (x - mx - cx) * 0.1,
                6,
            )
            flame(p, x, y, mx + cx, low - up - 6.4, k * np.pi / 2 + i * 2)
        out.append(p.done(0.6, DARK))
    return merge(out)


def shelf(seed=0):
    """Regal voller Hauptbücher, zwei Meter breit"""
    p = Paper(40, 48)
    x, y, mx, low = p.x, p.y, 20, 45
    body = (np.abs(x - mx) < 17) & (y > low - 38) & (y < low)
    p.put(body, PLANK, 0.34 - (x - mx) * 0.004, 3)
    p.put(body & (np.abs(x - mx) < 15) & (y > low - 33), PLANK, 0.05, 0)
    rng = np.random.default_rng(seed)
    for floor_ in (3, 13.5, 24):
        foot = low - floor_
        px = mx - 14.5
        while px < mx + 12.5:
            w, h = rng.uniform(1.8, 3.6), rng.uniform(5.2, 7.8)
            if rng.random() > 0.12:
                b = BOOKS[rng.integers(4)]
                on = (x > px) & (x < px + w) & (y > foot - h) & (y < foot)
                p.put(on, b, 0.72 - (x - px) / w * 0.35 - (np.abs(y - foot + h * 0.6) < 0.6) * 0.3, 2)
            px += w + 0.2
        p.put((np.abs(x - mx) < 16) & (y > foot) & (y < foot + 2), PLANK, 0.7, 4)
    p.put((np.abs(x - mx) < 18.4) & (y > low - 42) & (y < low - 35), PLANK, 0.92 - (y - low + 42) * 0.06, 6)
    return p.done(0.6, DARK)


def desk(k=0):
    """Schreibtisch mit Büchern, Tinte und einer Kerze"""
    p = Paper(40, 36)
    x, y, mx, low = p.x, p.y, 20, 33
    p.put(
        (np.abs(x - mx) < 16) & (y > low - 10) & (y < low),
        PLANK,
        0.42 - (np.abs(x - mx) < 6) * 0.22 - (x - mx) * 0.004,
        4,
    )
    p.put((np.abs(x - mx) < 17.5) & (y > low - 19) & (y < low - 9), PLANK, 0.80 - ((y - low) % 3 < 0.8) * 0.12, 7)
    p.put((np.abs(x - mx) < 17.5) & (np.abs(y - low + 9.4) < 1), PLANK, 0.3, 7)
    for s in (-1, 1):
        page = (np.abs(x - mx - s * 3.6) < 3.4) & (np.abs(y - low + 14.4) < 3.4)
        p.put(page, BONE, 0.92 - s * 0.08 - ((y - low) % 2 < 0.7) * (np.abs(x - mx - s * 3.6) < 2.4) * 0.35, 9)
    p.put((np.abs(x - mx - 12) < 3.6) & (y > low - 22) & (y < low - 13), BOOKS[0], 0.75 - ((y - low) % 3 < 1) * 0.4, 11)
    p.put(oval(x, y, mx - 9, low - 14, 1.8, 1.8) < 1, INK, 0.5 - (x - mx + 9) * 0.1, 10)
    p.put((np.abs(x - mx + 13) < 1.5) & (y > low - 22) & (y < low - 15), BONE, 0.85, 10)
    flame(p, x, y, mx - 13, low - 24.4, k * np.pi / 2)
    return p.done(0.6, DARK)


def banner(seed=0):
    """Wappen des Königs für die Wand"""
    p = Paper(24, 40)
    x, y, mx = p.x, p.y, 12
    p.put((np.abs(x - mx) < 10.5) & (np.abs(y - 4) < 1.2), GOLD, 0.6 - (x - mx) * 0.02, 6)
    end = 30 + (np.abs(x - mx) < 8) * (8 - np.abs(x - mx)) * -0.7 + noise(x / 2, x * 0 + seed, 0, seed) * 4
    on = (np.abs(x - mx) < 8) & (y > 4) & (y < end)
    red = ramp("2c0c24 5c1830 94283c c84c48")
    p.put(on, red, 0.62 + np.sin(x * 0.9) * 0.14 - y * 0.008, 4 + np.sin(x * 0.9))
    p.put(on & (np.abs(np.abs(x - mx) - 6.6) < 0.7), GOLD, 0.5, 5)
    c = oval(x, y, mx, 15, 4.6, 4.6)
    p.put(c < 1, GOLD, 0.75 - c * 0.3 - (x - mx) * 0.03, 6)
    p.put((np.abs(x - mx) < 2.6) & (np.abs(y - 15) < 1.8) & ((x - mx + 20) % 2.6 < 1.7), red, 0.1, 5)
    return p.done(0.5, DARK)


def vault_door(open_=False):
    """Tresortür in der Wand, drei Meter breit. Offen: nur der Rahmen"""
    p = Paper(56, 56)
    x, y, mx, low = p.x, p.y, 28, 53
    p.put(
        (np.abs(x - mx) < 24) & (y > low - 44) & (y < low),
        SLATE,
        0.52 - (x - mx) * 0.006 - ((y - low) % 8 < 1) * 0.2,
        5,
    )
    hole = (np.abs(x - mx) < 17) & (y > low - 38) & (y < low)
    p.put((np.abs(x - mx) < 19) & (y > low - 40) & (y < low), GOLD, 0.62 - (x - mx) * 0.008, 7)
    if open_:
        p.put(hole, PANE, 0.04 + (y - low + 38) * 0.004, 0)
        return p.done(0.6, DARK)
    p.put(hole, IRON, 0.52 - (x - mx) * 0.008 - (np.abs(x - mx) < 0.7) * 0.4, 4)
    r = np.hypot(x - mx, y - low + 19)
    p.put((r < 11) & hole, IRON, 0.72 - (x - mx + y - low + 19) * 0.014, 8)
    p.put((r < 9) & (r > 7.6), IRON, 0.3, 6)
    a = np.arctan2(y - low + 19, x - mx)
    p.put((r < 7.5) & (np.abs(np.sin(a * 1.5)) < 1.2 / np.maximum(r, 1)), GOLD, 0.7, 11)
    p.put(r < 2.4, GOLD, 0.9 - (x - mx) * 0.06, 12)
    for sx in (-14, 14):
        for sy in (5, 15, 25, 34):
            p.put(oval(x, y, mx + sx, low - sy, 1.3, 1.3) < 1, GOLD, 0.7, 8)
    return p.done(0.6, DARK)


def stairs():
    """Treppe hinauf ins Tageslicht"""
    p = Paper(48, 56)
    x, y, mx, low = p.x, p.y, 24, 53
    p.put((np.abs(x - mx) < 21) & (y > low - 46) & (y < low), SLATE, 0.45 - ((y - low) % 8 < 1) * 0.2, 5)
    t = (low - y) / 40
    way = (np.abs(x - mx) < 15) & (t < 1) & (t > 0)
    s = (low - y) % 5
    p.put(way, SLATE, 0.34 + t * 0.55 + (s > 3.4) * 0.16 - (s < 1) * 0.12, 4)
    p.glow(way & (t > 0.35), "90b8ff", 0.35)
    p.glow(way & (t > 0.7), "c0dcff", 0.6)
    return p.done(0.6, DARK)


def chest(open_=False):
    p = Paper(28, 28)
    x, y, mx, low = p.x, p.y, 14, 25
    base = (np.abs(x - mx) < 9) & (y > low - 8) & (y < low)
    p.put(base, PLANK, 0.55 - (x - mx) * 0.015 - ((y - low) % 3 < 1) * 0.14, 4)
    lid = low - 8
    if open_:
        p.put((np.abs(x - mx) < 9) & (y > lid - 9) & (y < lid - 3), PLANK, 0.32, 3)
        p.put((np.abs(x - mx) < 8) & (y > lid - 4) & (y < lid + 0.5), PLANK, 0.0, 1)
        p.put((np.abs(x - mx) < 9) & (np.abs(y - lid + 9) < 1), GOLD, 0.6, 5)
    else:
        dome = (np.abs(x - mx) < 9) & (y > lid - 7 + ((x - mx) / 9) ** 2 * 2) & (y < lid + 0.5)
        p.put(dome, PLANK, 0.85 - (y - lid + 7) * 0.05 - (x - mx) * 0.015, 7)
        base = base | dome
    for bx in (-8, 8):
        p.put((np.abs(x - mx - bx) < 1.1) & base, GOLD, 0.6, 8)
    p.put((np.abs(y - lid) < 0.9) & (np.abs(x - mx) < 9), GOLD, 0.5, 8)
    p.put(oval(x, y, mx, lid + 1, 2, 2.2) < 1, GOLD, 0.9, 9)
    return p.done(0.6, DARK)


def heap(seed=1):
    """Haufen Münzen"""
    p = Paper(32, 24)
    rng = np.random.default_rng(seed)
    for _ in range(70):
        t = rng.random()
        cx, cy = 16 + rng.normal() * 5.5 * (1.2 - t), 20 - t * 10
        c = oval(p.x, p.y, cx, cy, 2, 1.3)
        p.put(c < 1, GOLD, 0.45 + t * 0.4 - c * 0.2 - (cx - 16) * 0.015, 2 + t * 5)
    return p.done(0.6, DARK)


def coin(frames=6):
    out = []
    for i in range(frames):
        p = Paper(12, 12)
        w = abs(np.cos(i / frames * np.pi)) * 3.6 + 0.7
        c = oval(p.x, p.y, 6, 6, w, 3.9)
        p.put(c < 1, GOLD, 0.8 - (c > 0.55) * 0.3 - (p.x - 6) * 0.03, 3)
        p.put((np.abs(p.x - 5) < 0.6) & (np.abs(p.y - 5) < 1.5) & (w > 2), GOLD, 0.99, 4)
        p.glow(c < 1, "a86018", 0.35)
        out.append(p.done(0.6, DARK))
    return merge(out)


def spoon():
    p = Paper(16, 16)
    u, v = (p.x + p.y - 16) / 1.414, (p.x - p.y) / 1.414
    p.put((np.abs(u) < 0.9) & (v > -8) & (v < 3), IRON, 0.75 - u * 0.2, 3)
    c = oval(u, v, 0, 5, 2.4, 3.3)
    p.put(c < 1, IRON, 0.98 - c * 0.35, 5)
    p.glow(c < 1, "6080a0", 0.4)
    return p.done(0.6, DARK)


def potion():
    p = Paper(16, 18)
    x, y = p.x, p.y
    c = oval(x, y, 8, 11, 5, 4.8)
    p.put((np.abs(x - 8) < 1.8) & (y > 3.5) & (y < 8), PANE, 0.95, 3)
    p.put(c < 1, ramp("5a1030 a82048 f04c68 ffa8b0"), 0.75 - c * 0.3 - (x - 8) * 0.05, 5)
    p.glow(c < 0.8, "b02048", 0.5)
    p.put(oval(x, y, 6, 9.4, 1.1, 1.5) < 1, BONE, 0.99, 6)
    p.put((np.abs(x - 8) < 2.2) & (np.abs(y - 3.4) < 1.3), PLANK, 0.75, 5)
    return p.done(0.6, DARK)


def key():
    p = Paper(16, 18)
    x, y = p.x, p.y
    c = oval(x, y, 8, 5, 3.8, 3.8)
    p.put((c < 1) & (c > 0.2), GOLD, 0.8 - (x - 8) * 0.05, 4)
    p.put((np.abs(x - 8) < 1) & (y > 8) & (y < 16), GOLD, 0.7, 4)
    p.put((x > 8) & (x < 12) & ((np.abs(y - 11.5) < 0.9) | (np.abs(y - 14.5) < 0.9)), GOLD, 0.6, 4)
    p.glow(p.c[..., 3] > 0, "a86018", 0.35)
    return p.done(0.6, DARK)


def light(frames=6):
    """Das Licht von Tallow: ein Tropfen Gold, der atmet"""
    out = []
    for i in range(frames):
        p = Paper(20, 24)
        a = i / frames * 2 * np.pi
        r = np.hypot((p.x - 10 - np.sin(a) * (14 - p.y) * 0.05) * (1 + (p.y < 11) * (11 - p.y) * 0.16), p.y - 13)
        size = 6.4 + np.sin(a) * 0.5
        p.put(r < size, AMBER, 1.02 - r / size * 0.5, 4)
        p.glow(r < size, "ffb050", 0.9)
        p.glow(r < size * 0.55, "fff4d0", 1.0)
        out.append(p.done(0.3, None))
    return merge(out)


def blot(frames=4):
    """Tintenklecks im Flug"""
    out = []
    for i in range(frames):
        p = Paper(16, 16)
        a = np.arctan2(p.y - 8, p.x - 8)
        r = np.hypot(p.x - 8, p.y - 8) / (4.6 + np.sin(a * 3 + i * 1.6) * 0.8)
        p.put(r < 1, INK, 0.75 - r * 0.6, 4 - r * 2)
        p.glow(r < 1, "5038c0", 0.55)
        p.put(oval(p.x, p.y, 6.4, 6.2, 1.1, 1.1) < 1, INK, 0.99, 5)
        out.append(p.done(0.5, "b8a8ff"))
    return merge(out)
