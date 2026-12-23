"""Gemaltes aus Stein und Holz: Torbogen mit Runen, Säule, Findling, alter Baum, dunkle Zweige ganz vorn."""

import numpy as np

from brush import Sheet, area, circle, limb, oval, rough, stroke
from core import cells, fbm, noise, rgb, smooth

STONE = "a9b4c6 76809c 474c6c"
MOSS = "93dc97 2f8f74 14565a"


def block(s, pts, seed, tone=1.0, bulge=9):
    """Behauener Stein mit abgestoßenen Kanten"""
    d = rough(s.x, s.y, area(s.x, s.y, pts) + 2.5, 2.2, 13, seed) - 1.5
    c = np.stack([rgb(c) * tone for c in STONE.split()])
    s.lay(
        d,
        " ".join("".join(f"{int(np.clip(v, 0, 1) * 255):02x}" for v in q) for q in c),
        bulge,
        1,
        dry=0.22,
        seed=seed,
        rim="d3dcea",
        rim_width=2,
    )
    return d


def cushion(s, d, seed, thick=9, where=True):
    """Moos auf allem, was nach oben zeigt. `d`: die Form darunter"""
    up = np.gradient(d, axis=0) * s.ss
    long = thick * (0.4 + 1.1 * noise(s.x / 13, s.y * 0 + seed, 0, seed))
    m = np.maximum(-d - long, d - 2.5)
    s.lay(np.where((up < -0.45) & (d > -thick * 2) & where, m, 9.0), MOSS, 4, 5, dry=0.25, seed=seed, soft=0.8)


def gate(w=336, h=416):
    """Torbogen, 3,5 m breit. Die Runen leuchten im Leuchtbild, das Spiel regelt ihre Stärke"""
    s = Sheet(w, h, 2)
    x, y, m = s.x, s.y, w / 2
    base, spring = h, 178.0
    r0, r1 = 92, 142
    for side in (-1, 1):
        rows = [base, base - 60, base - 118, base - 172, spring + 2]
        for i in range(4):
            jut = (4, -2, 3, 0)[i]
            a, b = m + side * (r0 + jut), m + side * (r1 + (12 if i == 0 else jut))
            d = block(
                s,
                [(a, rows[i]), (b, rows[i]), (b, rows[i + 1] + 1), (a, rows[i + 1] + 1)],
                10 + i + side * 5,
                0.86 + 0.07 * (i % 2),
            )
            if i in (0, 2):
                cushion(s, d, i + side, 6)
    n = 9
    for i in range(n):
        a0, a1 = np.pi * (i + 0.03) / n, np.pi * (i + 0.97) / n
        out = r1 + (14 if i == n // 2 else (i % 2) * 5)
        q = [
            (m - np.cos(a) * r, spring - np.sin(a) * r)
            for a, r in ((a0, r0), (a0, out), ((a0 + a1) / 2, out + 2), (a1, out), (a1, r0))
        ]
        d = block(s, q, 30 + i, 0.85 + 0.1 * (i % 2))
        if 1 < i < n - 2:
            cushion(s, d, 40 + i, 8)
    # Runen: kurze Striche auf Keilsteinen und Pfeilern
    rng = np.random.default_rng(5)
    spots = [(m - np.cos(np.pi * (i + 0.5) / n) * 118, spring - np.sin(np.pi * (i + 0.5) / n) * 118) for i in range(n)]
    spots += [(m + k * 118, base - z) for k in (-1, 1) for z in (90, 145)]
    for cx, cy in spots:
        d = np.full(x.shape, 60.0)
        p = [np.array([cx, cy]) + rng.uniform(-11, 11, 2) for _ in range(4)]
        for a, b in ((0, 1), (1, 2), (1, 3)):
            d = np.minimum(d, limb(x, y, p[a], p[b], 1.5, 1.1))
        s.lay(d, "c8fff0 7fe8d8", 2, -3, glow=1.0, dry=0, flat=True)
    return s.out(0.9)


def raft(w=300, h=96):
    """Schwebender Stein mit Moos, leuchtet von unten"""
    s = Sheet(w, h, 2)
    pts = [(14, 16), (w - 14, 16), (w - 22, 40), (w * 0.72, 58), (w * 0.52, 84), (w * 0.34, 60), (24, 42)]
    d = rough(s.x, s.y, area(s.x, s.y, pts), 4, 17, 4)
    s.lay(d, STONE, 20, 2, dry=0.25, seed=4)
    for k in (0.3, 0.5, 0.68):
        s.lay(
            limb(s.x, s.y, (w * k, 38), (w * (k * 0.8 + 0.1), 56), 1.7, 0.8),
            "c8fff0 7fe8d8",
            2,
            -2,
            glow=1.0,
            dry=0,
            flat=True,
        )
    cushion(s, d, 4, 15)
    return s.out(0.9)


def pillar(w=112, h=300, seed=2, broken=True):
    """Säule, oben abgebrochen"""
    s = Sheet(w, h, 2)
    m = w / 2
    d = block(s, [(m - 40, h), (m + 40, h), (m + 40, h - 30), (m - 40, h - 30)], seed, 0.8)
    cushion(s, d, seed, 6)
    top = 46 if broken else 20
    for i in range(4):
        a, b = h - 30 - (h - 30 - top) * i / 4, h - 30 - (h - 30 - top) * (i + 1) / 4
        tilt = 16 if broken and i == 3 else 0
        d = block(
            s,
            [(m - 28, a), (m + 28, a), (m + 28, b + 1 + tilt), (m + 4, b + 1 - tilt * 0.6), (m - 28, b + 1)],
            seed + i + 1,
            0.9 + 0.06 * (i % 2),
            26,
        )
    for k in (-14, 0, 14):
        s.lay(
            np.maximum(limb(s.x, s.y, (m + k, top + 30), (m + k, h - 34), 1.8, 1.8), d * 0 - 9),
            "474c6c",
            1,
            0,
            alpha=0.5,
            dry=0,
            flat=True,
            soft=1.5,
        )
    cushion(s, d, seed + 9, 11)
    return s.out(0.9)


def boulder(w=208, h=128, seed=3):
    s = Sheet(w, h, 2)
    x, y = s.x, s.y
    pts = [(14, h + 8), (8, h - 34), (38, h - 82), (92, h - 112), (142, h - 96), (188, h - 54), (200, h + 8)]
    d = rough(x, y, area(x, y, pts, 6) + 3, 5, 22, seed)
    s.lay(d, STONE, 34, 2, dry=0.25, seed=seed, rim="d3dcea")
    _, gap, ident = cells(x / 52 + 0.2, y / 40, 0, seed)
    s.high += (ident * 5 + smooth(0, 0.12, gap) * 3) * (d < 0)
    s.color *= (1 - 0.35 * smooth(0.09, 0.0, gap))[..., None] * (0.86 + ident * 0.22)[..., None]
    cushion(s, d, seed, 17)
    return s.out(0.8)


def trunk(w=256, h=560, seed=6):
    """Alter Baum hinter der Spielebene, oben geht er aus dem Bild"""
    s = Sheet(w, h, 2)
    x, y, m = s.x, s.y, w / 2
    d = stroke(x, y, [(m - 6, h + 20), (m + 12, h * 0.62), (m - 14, h * 0.28), (m + 6, -30)], [66, 44, 40, 38, 42])
    stem = d
    for k, far, z in ((-1, 118, 0), (1, 112, 6), (-0.4, 70, 12), (0.5, 78, 12)):
        d = np.minimum(
            d, stroke(x, y, [(m + k * 20, h - 110), (m + k * 52, h - 40), (m + k * far, h + z)], [26, 20, 7])
        )
    d = rough(x, y, d, 5, 24, seed)
    s.lay(d, "4f5674 3a3c5c 2a2844", 46, 1, dry=0.2, seed=seed, rim="7f8db0", rim_width=2)
    # Rinde: lange Furchen, die dem Stamm folgen
    bark = fbm(x / 9 + noise(x / 60, y / 90, 0, 3) * 5, y / 70, 4, 0, seed) - 0.5
    s.high += bark * 26 * smooth(0, -10, d)
    s.color *= (1 + bark * 0.9)[..., None]
    hole = oval(x, y, m + 4, h * 0.47, 15, 25, 0.12)
    s.lay(hole - 5, "565c7c 34365a", 5, 8, dry=0.2)
    s.lay(hole, "0a0a18", 4, -10, dry=0, soft=1.5)
    for k in (-1, 1):
        s.lay(oval(x, y, m + 4 + k * 5, h * 0.47 - 2, 2.2, 3.4), "fff0a0", 1, -8, glow=1.2, dry=0)
    # Moos nur auf den Wurzeln, in Flecken
    cushion(s, d, seed, 11, (stem > -3) & (fbm(x / 26, y / 26, 2, 0, 4) > 0.42))
    return s.out(0.6)


def front(w=720, h=300, seed=8):
    """Dunkle Zweige und Blätter, die ganz nah vorbeiziehen. Hängt von oben, umgedreht wächst es von unten"""
    rng = np.random.default_rng(seed)
    s = Sheet(w, h, 1)
    x, y = s.x, s.y
    d = np.full(x.shape, 60.0)
    for i in range(7):
        px = w * (i + 0.5) / 7 + rng.uniform(-30, 30)
        long = h * rng.uniform(0.45, 0.92) * (1 - 0.5 * abs(px / w - 0.5))
        bend = rng.uniform(-60, 60)
        pts = [(px, -20), (px + bend * 0.3, long * 0.5), (px + bend, long)]
        d = np.minimum(d, stroke(x, y, pts, [6, 3.5, 1]))
        for j in range(9):
            t = 0.15 + j / 10
            a = np.array([px + bend * t**1.6, long * t])
            k = 1 if j % 2 else -1
            b = a + (k * rng.uniform(34, 62), rng.uniform(16, 44))
            d = np.minimum(d, stroke(x, y, [a, (a + b) / 2 + (0, -7), b], [1, 10, 0.5], 6))
    a = smooth(2, -2, d)
    return np.dstack([np.zeros(x.shape + (3,)) + rgb("03070d"), a]), None, None
