import numpy as np

STEEL, BLANK, WOOD = "pvp_weapon_steel", "pvp_weapon_blank", "pvp_weapon_wood"
LEATHER, BLACK, RED, BRASS = "pvp_weapon_leather", "pvp_weapon_black", "pvp_weapon_red", "pvp_brass"


def casing(w, textile, x0, x1, y0, y1, z0, z1, bevel=0.001, **k):
    w.casing(textile, (x0, y0, z0), (x1, y1, z1), bevel, **k)


def bracket(w, textile, z0, z1, y, deep, wide=0.009, thick=0.0022):
    t = np.linspace(0, np.pi, 22)
    m, h = (z0 + z1) / 2, abs(z1 - z0) / 2
    z = m + h * np.sign(np.cos(t)) * np.abs(np.cos(t)) ** 0.55
    w.band(textile, np.stack([z, y - deep * np.sin(t) ** 0.6], 1), wide, thick)


def trigger(w, textile, z, y, high=0.026):
    t = np.linspace(0, 1, 9)
    v = np.stack([z - 0.005 * np.sin(t * np.pi) - 0.001, y - t * high], 1)
    h = np.stack([z + 0.006 - 0.0048 * np.sin(t * np.pi) - 0.003 * t, y - t * high], 1)
    w.punch(textile, np.concatenate([v, h[::-1]]), -0.003, 0.003, 0.0008)


def cartridge(w, shut, R, long=0.056, r=0.0092):
    w.turn(
        RED, [(0.012, r), (-long + 0.013, r), (-long + 0.012, r - 0.0012), (-long + 0.0128, 0)], n=16, R=R, shut=shut
    )
    w.turn(
        BRASS,
        [(0.013, 0.0), (0.013, r + 0.0010), (0.0112, r + 0.0010), (0.0108, r + 0.0003), (0, r + 0.0003), (0, r)],
        n=16,
        R=R,
        shut=shut,
    )
