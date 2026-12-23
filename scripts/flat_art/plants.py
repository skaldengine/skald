"""Gemaltes, das im Wald steht: Glockenblumen, Pilze, Farn, Ranken, Dornen, Irrlicht."""

import numpy as np

from brush import Sheet, area, circle, curve, limb, oval, stroke
from core import fbm, noise, rgb, smooth


def bells(seed=1, w=112, h=176, count=3, color="8fe9ff 3aa0e8", deep="1d5fae"):
    """Hohe Stängel mit leuchtenden Glocken"""
    rng = np.random.default_rng(seed)
    s = Sheet(w, h, 2)
    x, y = s.x, s.y
    for i in range(6):
        px, k = w / 2 + rng.uniform(-22, 22), rng.uniform(-1, 1)
        s.lay(
            stroke(x, y, [(px, h + 3), (px + k * 16, h - 22), (px + k * 38, h - 30 + abs(k) * 16)], [3.5, 5, 0.5]),
            "2f8f74 14565a",
            3,
            dry=0.05,
        )
    for i in range(count):
        px = w / 2 + (i - (count - 1) / 2) * 13
        lean = (i - (count - 1) / 2) * 13 + rng.uniform(-5, 5)
        top = h * rng.uniform(0.22, 0.42) if i != count // 2 else h * 0.14
        bend = 1 if lean > 0 else -1
        tip = (px + lean + bend * 13, top + 9)
        line = [(px, h + 3), (px + lean * 0.4, h * 0.6), (px + lean, top), tip]
        s.lay(stroke(x, y, line, [2.4, 2.0, 1.6, 1.0]), "4db483 1b6a62", 2, dry=0.05)
        a, b, z = tip[0], tip[1], rng.uniform(0.8, 1.1)
        bell = [
            (a - 3 * z, b),
            (a + 3 * z, b),
            (a + 9 * z, b + 11 * z),
            (a + 12 * z, b + 24 * z),
            (a + 5 * z, b + 21 * z),
            (a, b + 25 * z),
            (a - 5 * z, b + 21 * z),
            (a - 12 * z, b + 24 * z),
            (a - 9 * z, b + 11 * z),
        ]
        d = area(x, y, bell, 5)
        s.lay(d, f"{deep} {color}", 7, 2, glow=0.85, dry=0.06, rim="d8fbff", rim_width=2)
        s.lay(circle(x, y, a, b + 23 * z, 3.2 * z), "fff7c8", 2, 3, glow=1.2, dry=0)
    return s.out(1.0)


def caps(seed=2, w=144, h=112, count=4, top="ffb0e0 d0489c 6a2266", stem="d9c6d8 6d5a86"):
    """Gruppe leuchtender Pilze"""
    rng = np.random.default_rng(seed)
    s = Sheet(w, h, 2)
    x, y = s.x, s.y
    order = sorted(range(count), key=lambda i: -abs(i - (count - 1) / 2))
    for i in order:
        k = (i - (count - 1) / 2) / max(count / 2, 1)
        px = w / 2 + k * w * 0.32
        tall = h * (0.80 - abs(k) * 0.42) * rng.uniform(0.85, 1.05)
        r = 16 + (1 - abs(k)) * 14
        head = (px + k * 10, h - tall + r * 0.6)
        s.lay(stroke(x, y, [(px, h + 2), (px - k * 4, h - tall * 0.5), (head[0], head[1])], [5.5, 3.6, 3.2]), stem, 4)
        dome = np.maximum(
            oval(x, y, head[0], head[1], r, r * 0.72), y - head[1] - 1.5 - np.cos((x - head[0]) / 4) * 1.2
        )
        s.lay(
            np.maximum(oval(x, y, head[0], head[1] + 1, r * 0.86, r * 0.24), -99),
            "ffd9a8 b0508a",
            3,
            1,
            glow=0.7,
            dry=0,
        )
        s.lay(dome, top, r * 0.7, 2, glow=0.35, rim="ffe6f6", rim_width=3, seed=i)
        for _ in range(4):
            u, v = rng.uniform(-0.7, 0.7), rng.uniform(0.2, 0.85)
            q = (head[0] + u * r * 0.85, head[1] - v * r * 0.5)
            s.lay(np.maximum(oval(x, y, *q, 2.6, 1.8), dome + 2), "fff0fb", 1, 3, glow=0.9, dry=0)
    return s.out(1.0)


def fern(seed=3, w=256, h=136, colors=("12444c 1f7a6c", "1b6a62 3fa57e", "2a8a70 86d98f")):
    """Farnbusch aus gebogenen Wedeln"""
    rng = np.random.default_rng(seed)
    s = Sheet(w, h, 2)
    x, y = s.x, s.y
    for j in range(9):
        k = (-1, 1, -0.75, 0.8, -0.5, 0.5, -0.25, 0.3, 0.03)[j] + rng.uniform(-0.06, 0.06)
        long = h * rng.uniform(0.75, 0.98)
        pts = [
            (w / 2 + k * 6, h + 3),
            (w / 2 + k * long * 0.42, h - long * (0.72 - abs(k) * 0.22)),
            (w / 2 + k * long * 0.98, h - long * (0.62 - abs(k) * 0.42)),
        ]
        line = curve(pts, 12)
        tone = colors[min(j // 3, 2)].split()
        leaves = np.full(x.shape, 60.0)
        for i in range(3, len(line) - 1):
            t = i / len(line)
            a, d = line[i], line[i + 1] - line[i - 1]
            d = d / max(np.hypot(*d), 1e-6)
            size = 21 * np.sin(np.pi * min(t * 1.05, 1)) ** 0.7
            for side in (-1, 1):
                n = np.array([-d[1], d[0]]) * side * 0.85 + d * 0.55
                leaves = np.minimum(
                    leaves, stroke(x, y, [a, a + n * size * 0.5 + d * 1, a + n * size], [1.0, 2.6, 0.3], 4)
                )
        s.lay(leaves, f"{tone[1]} {tone[0]}", 2.5, j * 0.5, dry=0.06)
        s.lay(stroke(x, y, pts, [2.0, 1.4, 0.5]), tone[0], 2, j * 0.5 + 1, dry=0)
    return s.out(0.9)


def vine(seed=4, w=64, h=300, lights=3):
    """Hängende Ranke mit Blättern und leuchtenden Knospen"""
    rng = np.random.default_rng(seed)
    s = Sheet(w, h, 2)
    x, y = s.x, s.y
    ph = rng.uniform(0, 6)
    pts = [(w / 2 + np.sin(ph + t * 5) * 9 * t, t * (h - 26) - 4) for t in np.linspace(0, 1, 7)]
    line = curve(pts, 10)
    s.lay(stroke(x, y, pts, [2.2, 1.6, 1.4, 1.0]), "1b6a62 14454e", 2, dry=0)
    for i in range(4, len(line), 3):
        side = 1 if (i // 3) % 2 else -1
        a = line[i]
        long = rng.uniform(9, 17) * (1.1 - 0.5 * i / len(line))
        b = a + np.array([side * long, long * 0.45])
        s.lay(
            stroke(x, y, [a, (a + b) / 2 + (side * 2, -3), b], [0.6, long * 0.26, 0.4], 6),
            "56b886 1f7a6c",
            2.5,
            1,
            dry=0.08,
        )
    for j in range(lights):
        a = line[int(len(line) * (0.45 + 0.27 * j)) - 1]
        s.lay(oval(x, y, a[0], a[1] + 6, 4.2, 6.5), "fff3b0 ffb84a", 3, 3, glow=1.0, dry=0)
    return s.out(1.0)


def thorns(seed=5, w=192, h=80):
    """Dornen, an denen man sich sticht. Links und rechts geht es nahtlos weiter"""
    rng = np.random.default_rng(seed)
    s = Sheet(w, h, 2)
    x, y = s.x, s.y
    for j in range(3):
        base = h - 8 - j * 9
        ph = j * 2.1
        pts = [(t * w, base + np.sin(t * 4 * np.pi + ph) * 11) for t in np.linspace(-0.25, 1.25, 25)]
        line = curve(pts, 5)
        d = stroke(x, y, pts, [5.5 - j * 0.8] * 2, 5)
        spikes = np.full(x.shape, 60.0)
        for i in range(0, len(line), 7):
            a = line[i]
            k = -1 if (i // 7) % 3 else 0.5
            tip = a + (np.sin(i * 1.3 + j) * 11, k * (22 + 8 * np.sin(i * 0.7)))
            spikes = np.minimum(spikes, stroke(x, y, [a, tip], [4.2, 0.2], 4))
        s.lay(
            np.minimum(d, spikes),
            ("3d1d3f 1a0f26", "6b2a52 2c1535", "a8406a 47204a")[j],
            5,
            j * 3,
            rim="ff7a98",
            rim_width=1.6,
        )
    return s.out(1.0)


def wisp(frames=8, size=96):
    """Irrlicht: heller Kern, weicher Schein, kleine Flamme"""
    out = []
    for i in range(frames):
        t = i / frames * 2 * np.pi
        s = Sheet(size, size, 2)
        x, y, m = s.x, s.y, size / 2
        glow = np.exp(-np.hypot(x - m, y - m) / 13.0) * smooth(m, m * 0.6, np.hypot(x - m, y - m))
        s.color += rgb("7ff0d0")
        s.alpha = glow * 0.55
        s.light += rgb("7ff0d0") * 0.55
        flame = stroke(
            x,
            y,
            [(m, m + 7), (m + np.sin(t) * 2, m - 4), (m + np.sin(t + 1.2) * 5, m - 19 - np.sin(t * 2) * 3)],
            [8.5, 6.5, 0.6],
            8,
        )
        s.lay(flame, "aef7d8 e8fff0", 5, 1, glow=1.2, dry=0, soft=1.6)
        s.lay(circle(x, y, m, m + 5, 5), "ffffff", 3, 2, glow=1.6, dry=0, soft=1.5)
        for k in (-1, 1):
            s.lay(oval(x, y, m + k * 3.2, m + 5, 1.1, 2.0), "1b4a52", 1, 2, dry=0, soft=0.6)
        out.append(s.out(1.0))
    return out


def beetle(frames=6, w=128, h=88):
    """Dornkäfer: runder Panzer, kurze Beine, ein leuchtendes Auge"""
    out = []
    for i in range(frames):
        t = i / frames * 2 * np.pi
        s = Sheet(w, h, 2)
        x, y = s.x, s.y
        bob = np.sin(t * 2) * 1.5
        for k in range(4):
            a = t + k * np.pi / 2
            hip = (40 + k * 14, h - 22 + bob)
            foot = (hip[0] + np.cos(a) * 9, h - 4 - max(np.sin(a), 0) * 7)
            s.lay(
                stroke(x, y, [hip, ((hip[0] + foot[0]) / 2 + 3, h - 15), foot], [4.5, 3.4, 2.4], 6), "4a2c4e 1f1229", 3
            )
        shell = np.maximum(oval(x, y, 60, h - 24 + bob, 42, 38), y - (h - 17 + bob))
        horns = np.full(x.shape, 60.0)
        for k, (u, v, long) in enumerate(((-28, -20, 17), (-10, -34, 21), (12, -34, 20), (30, -20, 14))):
            a = np.array([60 + u, h - 24 + v + bob])
            horns = np.minimum(horns, stroke(x, y, [a + (0, 6), a + (u * 0.25, -long)], [6, 0.4], 5))
        s.lay(horns, "ff9a8a 7a2f56", 4, 1)
        s.lay(shell, "a8406a 5b2450 27142f", 20, 3, rim="ffb0a0", rim_width=3)
        for k in (-14, 6, 24):
            s.lay(
                np.maximum(
                    stroke(x, y, [(60 + k, h - 60 + bob), (56 + k * 1.3, h - 18 + bob)], [0.8, 1.6], 4), shell + 2
                ),
                "27142f",
                1,
                2,
                alpha=0.7,
                soft=1.0,
                dry=0,
                flat=True,
            )
        head = oval(x, y, 101, h - 23 + bob, 15, 12.5)
        s.lay(head, "5b2450 1f1229", 8, 4, rim="d06a80")
        s.lay(oval(x, y, 107, h - 25 + bob, 4.2, 4.8), "fff0a0 ff9040", 2, 6, glow=1.2, dry=0)
        out.append(s.out(1.0))
    return out
