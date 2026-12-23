"""Gras in Stücken von gut zwei Metern: gemäht für die Streifen neben der Straße, licht für ihren Rand, hoch für die
Wiese dahinter. Dazwischen trockene Halme, Klee und Blüten. `python gras.py`"""

import os, sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path[:0] = [HERE, os.path.join(ROOT, "art")]
from skraw import Part, write

# So weit geht eine Spitze im Wind mit, gemessen an ihrer Höhe. Alpha 1 hieße einen Meter: Kurze Halme lägen dann flach
# im Boden, und auf der Wiese stünde nichts
SOFT = 0.28


def roots(r, count, reach, per, spread):
    """Büschel: Halme sammeln sich um Mittelpunkte. Gleichmäßig in einem Kreis"""
    n = max(1, count // per)
    a, d = r.uniform(0, 2 * np.pi, n), reach * np.sqrt(r.uniform(0, 1, n))
    hub = np.stack([np.cos(a) * d, np.sin(a) * d], -1)
    return hub[r.integers(0, n, count)] + r.normal(0, spread, (count, 2))


def ribbons(mat, r, root, h, wide, lean, steps):
    """Halme als Streifen mit `steps` Gliedern und einer Spitze"""
    count = len(root)
    a = r.uniform(0, 2 * np.pi, count)
    out = np.stack([np.cos(a), 0 * a, np.sin(a)], -1)
    side = np.stack([-np.sin(a), 0 * a, np.cos(a)], -1)
    bend = r.uniform(0.1, 1.0, count) ** 1.3 * lean
    w = wide * r.uniform(0.6, 1.35, count)
    vary = np.clip(r.normal(0.5, 0.24, count), 0, 1)
    p, n, c = [], [], []
    for k in range(steps + 1):
        t = k / steps
        mid = np.stack([root[:, 0], 0 * h, root[:, 1]], -1) + out * (bend * h * t**1.8)[:, None]
        mid[:, 1] += h * t * (1 - 0.3 * bend * t) - 0.015
        half = (w * (1 - 0.35 * t) * 0.5)[:, None]
        nrm = -out * 0.45 + np.array([0, 1.0, 0]) + r.normal(0, 0.10, (count, 3))
        col = np.stack([np.full(count, 0.36 + 0.64 * t), 0 * h, vary, SOFT * h * t * t], -1)
        for g in (-1, 1) if k < steps else (0,):
            p.append(mid + side * half * g), n.append(nrm + side * g * 0.35), c.append(col)
    i, tri = np.arange(count), []
    for k in range(steps):
        a0, b0 = i + 2 * k * count, i + (2 * k + 1) * count
        if k < steps - 1:
            a1, b1 = a0 + 2 * count, b0 + 2 * count
            tri += [np.stack([a0, b0, b1], -1), np.stack([a0, b1, a1], -1)]
        else:
            tri.append(np.stack([a0, b0, i + 2 * steps * count], -1))
    return Part(mat, np.concatenate(p), np.concatenate(n), np.concatenate(tri), None, np.concatenate(c))


def discs(mat, r, at, size, corners, tilt, cup=0.0):
    """Kleine Scheiben: Kleeblätter, Blüten. Die Mitte liegt um `cup` tiefer als der Rand"""
    n = len(at)
    turn, size = r.uniform(0, 2 * np.pi, n), size * r.uniform(0.7, 1.25, n)
    up = np.stack([r.normal(0, tilt, n), np.ones(n), r.normal(0, tilt, n)], -1)
    up /= np.linalg.norm(up, axis=1, keepdims=True)
    x = np.cross(up, [0.0, 0.0, 1.0])
    x /= np.linalg.norm(x, axis=1, keepdims=True)
    y = np.cross(up, x)
    vary, sway = r.uniform(0, 1, n), SOFT * at[:, 1].clip(0)
    ring = [at - up * (size * cup)[:, None]]
    for k in range(corners):
        a = turn + 2 * np.pi * k / corners
        ring.append(at + (x * np.cos(a)[:, None] + y * np.sin(a)[:, None]) * size[:, None])
    i = np.arange(n)
    tri = [np.stack([i, i + (1 + (k + 1) % corners) * n, i + (1 + k) * n], -1) for k in range(corners)]
    col = np.stack([np.full(n, 0.9), 0 * vary, vary, sway], -1)
    tri = np.concatenate(tri + [t[:, ::-1] for t in tri])
    return Part(mat, np.concatenate(ring), np.tile(up, (corners + 1, 1)), tri, None, np.tile(col, (corners + 1, 1)))


def clover(r, count, reach, low, high):
    """Drei Blättchen auf einem Stiel, in Nestern"""
    at = roots(r, count, reach, 26, 0.09)
    h, a = r.uniform(low, high, count), r.uniform(0, 2 * np.pi, count)
    out = []
    for k in range(3):
        b = a + 2 * np.pi * k / 3
        out.append(np.stack([at[:, 0] + np.cos(b) * 0.0085, h, at[:, 1] + np.sin(b) * 0.0085], -1))
    return discs("fahrzeug_klee", r, np.concatenate(out), 0.0085, 6, 0.25)


def flowers(mat, r, count, reach, low, high, size, corners, per):
    """Blüten auf dünnen Stielen"""
    at = roots(r, count, reach, per, 0.12)
    h = r.uniform(low, high, count)
    stem = ribbons("fahrzeug_halm", r, at, h, 0.0035, 0.0, 2)
    return [stem, discs(mat, r, np.stack([at[:, 0], h - 0.012, at[:, 1]], -1), size, corners, 0.3, 0.25)]


def tall(r, count, low, high, reach, at):
    # Zum Rand hin kürzer, damit die Stücke ineinander laufen
    h = r.uniform(low, high, count) * r.uniform(0.6, 1, count)
    return h * np.clip(1.25 - np.hypot(*at.T) / reach * 0.5, 0.4, 1)


def mown(r, reach, count):
    at, dry = roots(r, count, reach, 8, 0.045), roots(r, count // 7, reach, 14, 0.07)
    out = [
        ribbons("fahrzeug_halm", r, at, tall(r, count, 0.045, 0.105, reach, at), 0.0062, 0.9, 2),
        ribbons("fahrzeug_halm_trocken", r, dry, tall(r, len(dry), 0.03, 0.10, reach, dry), 0.0050, 1.3, 2),
        clover(r, int(300 * reach**2), reach, 0.025, 0.055),
    ]
    return out + flowers("fahrzeug_bluete_weiss", r, int(14 * reach**2), reach, 0.05, 0.09, 0.0105, 9, 5)


def meadow(r, reach, count, yellow, white):
    at, dry = roots(r, count, reach, 13, 0.06), roots(r, count // 6, reach, 9, 0.05)
    out = [
        ribbons("fahrzeug_halm", r, at, tall(r, count, 0.16, 0.44, reach, at), 0.0085, 0.95, 3),
        ribbons("fahrzeug_halm_trocken", r, dry, tall(r, len(dry), 0.25, 0.62, reach, dry), 0.0050, 0.5, 3),
    ]
    if yellow:
        out += flowers("fahrzeug_bluete_gelb", r, yellow, reach, 0.18, 0.40, 0.013, 6, 7)
    if white:
        out += flowers("fahrzeug_bluete_weiss", r, white, reach, 0.22, 0.46, 0.019, 11, 5)
    return out


if __name__ == "__main__":
    to = lambda n: os.path.join(ROOT, "games", "labor", "models", f"fahrzeug_gras_{n}.skraw")
    for k in range(3):
        write(to(f"kurz{k}"), mown(np.random.default_rng(130 + k), 1.2, 4600))
        write(to(f"hoch{k}"), meadow(np.random.default_rng(140 + k), 1.25, 2700, [0, 46, 14][k], [16, 0, 34][k]))
    for k in range(2):
        write(to(f"rand{k}"), mown(np.random.default_rng(150 + k), 0.5, [620, 380][k]))
