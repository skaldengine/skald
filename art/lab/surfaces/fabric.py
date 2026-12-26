import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from abrasion import grid, model  # noqa: E402
from make import fbm, st  # noqa: E402

TABLE, HIGH, KINK = 0.40, 0.84, 0.035


def girth(a, deep):
    wave = np.cos(9 * a + 1.3 * np.sin(2 * a) + 0.8 * np.sin(3 * a + 1))
    return TABLE + KINK + 0.05 * deep + 0.085 * st(0, 0.65, deep) * (0.35 + wave)


def fabric_place(s, a):
    arc = np.clip((s - TABLE) / KINK, 0, np.pi / 2)
    deep = np.maximum(s - TABLE - KINK * np.pi / 2, 0)
    r = np.where(s < TABLE, s, np.where(deep > 0, girth(a, deep), TABLE + KINK * np.sin(arc)))
    y = HIGH - KINK * (1 - np.cos(arc)) - deep
    return np.stack([r * np.cos(a), y, r * np.sin(a)], -1)


def area(place, u, v, e=1e-4):
    uu, vv = np.meshgrid(u, v, indexing="ij")
    p = place(uu, vv)
    n = np.cross(place(uu, vv + e) - place(uu, vv - e), place(uu + e, vv) - place(uu - e, vv)).reshape(-1, 3)
    p = p.reshape(-1, 3)
    n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
    if np.median(np.sum(n * (p - [0, 0.4, 0]), 1)) < 0:
        n = -n
    return p, n, grid(len(u), len(v))


def fabric():
    s = np.concatenate([np.linspace(0.004, TABLE, 24), np.linspace(TABLE, 1.26, 96)[1:]])
    p, n, t = area(fabric_place, s, np.linspace(0, 2 * np.pi, 361))

    def field(q):
        a, r = np.arctan2(q[:, 2], q[:, 0]), np.hypot(q[:, 0], q[:, 2])
        return np.maximum(0.6 * (r - girth(a, np.maximum(HIGH - KINK - q[:, 1], 0))), q[:, 1] - HIGH)

    return [(p, n, t, field)]


def roller(radius=0.15, high=1.25, circular=0.03):
    def place(s, a):
        straight = high - circular
        arc = np.clip((s - straight) / circular, 0, np.pi / 2)
        r = radius - circular * (1 - np.cos(arc)) - np.maximum(s - straight - circular * np.pi / 2, 0)
        return np.stack([r * np.cos(a), np.minimum(s, straight) + circular * np.sin(arc), r * np.sin(a)], -1)

    upper = high - circular + circular * np.pi / 2 + radius - circular
    p, n, t = area(place, np.linspace(0, upper - 0.002, 120), np.linspace(0, 2 * np.pi, 97))
    return [(p, n, t, lambda q: np.maximum(np.hypot(q[:, 0], q[:, 2]) - radius, q[:, 1] - high))]


def bed(wide=2.0, deep=1.8):
    def place(x, z):
        rand = np.minimum(wide - np.abs(x), deep - np.abs(z))
        p = np.stack([x, 0 * x, z], -1)
        y = -0.24 + 0.26 * st(0, 0.30, rand) + 0.10 * st(0.2, 1.8, rand)
        return p + np.stack([0 * x, y + 0.03 * fbm(p.reshape(-1, 3), 0.6).reshape(x.shape), 0 * x], -1)

    u, v = np.linspace(-wide, wide, 81), np.linspace(-deep, deep, 73)
    p, n, t = area(place, u, v, 2e-3)
    n = np.where(n[:, 1:2] < 0, -n, n)
    return [(p, n, t, lambda q: np.ones(len(q)))]


if __name__ == "__main__":
    model("surfaces_fabric", fabric(), "surfaces_wool")
    model("surfaces_roller", roller(), "surfaces_wool")
    model("surfaces_bed", bed(), "surfaces_furrows")
