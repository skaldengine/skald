"""Gras in Stücken von gut zwei Metern: kurz gemäht für die Streifen neben der Straße, hoch für die Wiese dahinter."""

import os, sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path[:0] = [HERE, os.path.join(ROOT, "art")]
from skraw import Part, write


def blades(r, count, reach, low, high, wide, lean, steps):
    """Halme als Streifen mit `steps` Gliedern und einer Spitze"""
    # Büschel: Halme sammeln sich um Mittelpunkte
    hub = r.uniform(-reach, reach, (count // 9, 2))
    root = hub[r.integers(0, len(hub), count)] + r.normal(0, 0.055, (count, 2))
    a, h = r.uniform(0, 2 * np.pi, count), r.uniform(low, high, count) * r.uniform(0.6, 1, count)
    # Zum Rand hin kürzer, damit die Stücke ineinander laufen
    h *= np.clip(1.25 - np.hypot(*root.T) / reach * 0.55, 0.35, 1)
    out = np.stack([np.cos(a), 0 * a, np.sin(a)], -1)
    side = np.stack([-np.sin(a), 0 * a, np.cos(a)], -1)
    bend = r.uniform(0.15, 1.0, count) * lean
    w = wide * r.uniform(0.7, 1.3, count)
    p, n, c = [], [], []
    vary = np.clip(r.normal(0.5, 0.2, count), 0, 1)
    for k in range(steps + 1):
        t = k / steps
        mid = np.stack([root[:, 0], 0 * h, root[:, 1]], -1) + out * (bend * h * t**1.8)[:, None]
        mid[:, 1] += h * t * (1 - 0.25 * bend * t) - 0.02
        half = (w * (1 - t**1.6) * 0.5)[:, None]
        nrm = -out * 0.55 + np.array([0, 1.0, 0]) + r.normal(0, 0.06, (count, 1))
        col = np.stack([np.full(count, 0.42 + 0.58 * t), 0 * h, vary, np.full(count, t * t)], -1)
        for g in (-1, 1) if k < steps else (0,):
            p.append(mid + side * half * g), n.append(nrm + side * g * 0.35), c.append(col)
    i = np.arange(count)
    tri = []
    for k in range(steps):
        a0, b0 = i + 2 * k * count, i + (2 * k + 1) * count
        if k < steps - 1:
            a1, b1 = a0 + 2 * count, b0 + 2 * count
            tri += [np.stack([a0, b0, b1], -1), np.stack([a0, b1, a1], -1)]
        else:
            tri.append(np.stack([a0, b0, i + 2 * steps * count], -1))
    return Part("fahrzeug_halm", np.concatenate(p), np.concatenate(n), np.concatenate(tri), None, np.concatenate(c))


if __name__ == "__main__":
    to = lambda n: os.path.join(ROOT, "games", "labor", "models", f"fahrzeug_{n}.skraw")
    for k in range(3):
        r = np.random.default_rng(30 + k)
        write(to(f"rasen{k}"), [blades(r, 3400, 1.15, 0.05, 0.13, 0.0085, 0.8, 2)])
        write(to(f"wiese_hoch{k}"), [blades(r, 2300, 1.2, 0.16, 0.42, 0.010, 0.9, 3)])
