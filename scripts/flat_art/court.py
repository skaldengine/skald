"""Was um den Ritter aus knight.py herum steht: Stein, Irrlicht und ferner Bogengang."""

import numpy as np

from brush import Sheet, area, circle, limb, rough
from core import save_color, save_glow, save_normal


def slab(folder):
    """Behauener Stein mit Moos, dessen Mitte sich strecken lässt"""
    s = Sheet(220, 88, 2)
    d = rough(s.x, s.y, area(s.x, s.y, [(4, 6), (216, 5), (217, 84), (3, 85)]), 1.6, 14, 3)
    s.lay(d, "6d7688 474f63 2d3345", bulge=10, rim="aab6c8", dry=0.22, seed=4)
    for x, y0, y1 in ((58, 8, 42), (128, 8, 42), (182, 8, 42), (30, 44, 82), (94, 44, 82), (156, 44, 82)):
        s.lay(
            rough(s.x, s.y, limb(s.x, s.y, (x, y0), (x + 1, y1), 0.7, 0.7), 0.7, 5, x),
            "1f2433",
            bulge=1,
            flat=True,
            alpha=0.8,
        )
    s.lay(
        rough(s.x, s.y, limb(s.x, s.y, (6, 43), (214, 43), 0.8, 0.8), 0.8, 7, 9),
        "1f2433",
        bulge=1,
        flat=True,
        alpha=0.8,
    )
    moss = rough(s.x, s.y, limb(s.x, s.y, (2, 5), (218, 5), 4, 4), 5.5, 9, 5)
    s.lay(np.maximum(moss, d - 1), "8fae62 3f5f3a", bulge=4, height=6, rim="d2e59a", dry=0.25, seed=6)
    color, normal, _ = s.out(1.0, 0.6)
    save_color(folder / "slab.png", color)
    save_normal(folder / "slab_n.png", normal)


def wisp(folder):
    """Irrlicht: weicher Schein mit hellem Kern"""
    s = Sheet(64, 64, 2)
    r = np.hypot(s.x - 32, s.y - 32) / 32
    glow = np.clip(1 - r, 0, 1) ** 2.2
    core = np.clip(1 - r * 3.4, 0, 1) ** 0.6
    s.color = np.array([0.35, 0.95, 0.85]) * glow[..., None] + np.array([0.8, 1.0, 0.95]) * core[..., None]
    s.alpha = np.clip(glow * 1.4 + core, 0, 1)
    s.light = s.color.copy()
    color, _, light = s.out()
    save_color(folder / "wisp.png", color)
    save_glow(folder / "wisp_g.png", light)


def arches(folder):
    """Ferner Bogengang im Dunst, oben und unten offen"""
    s = Sheet(640, 340, 1)
    s.lay(area(s.x, s.y, [(-20, 60), (660, 60), (660, 360), (-20, 360)]), "34435f 53688a", bulge=6, dry=0.12, seed=2)
    for k in range(5):
        x = 64 + k * 128
        hole = np.minimum(
            circle(s.x, s.y, x, 170, 44), area(s.x, s.y, [(x - 44, 170), (x + 44, 170), (x + 44, 360), (x - 44, 360)])
        )
        s.alpha = s.alpha * np.clip(hole + 0.5, 0, 1)
        ring = np.abs(circle(s.x, s.y, x, 170, 50)) - 3.5
        s.lay(np.maximum(ring, s.y - 172), "6f86aa 4a5c7c", bulge=3, dry=0.1, seed=k)
    save_color(folder / "arches.png", s.out()[0])
