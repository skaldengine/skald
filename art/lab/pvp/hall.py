import sys

import numpy as np

from block import Build
from hall_inside import container, gallery, pipes
from hall_plan import AXES, FIRST, PIT, EAVES, X, ZA, ZR, ZS, F, window, plastermask, rng
from sdf import noise


def ground(b):
    gx0, gz0, gx1, gz1, t = PIT

    def colour(P, a, c):
        k = np.zeros((len(P), 4), F)
        k[:, 0] = 1
        w = noise(P.astype(F), 0.30, 3, seed=21) + 0.35 * np.exp(-(((P[:, 2] - 1.2) / 2.2) ** 2)) - 0.12
        k[:, 3] = np.clip(w * 2.2 + 0.1, 0, 1)
        k[:, 2] = 0.45 + 0.3 * noise(P.astype(F), 1.1, 3, seed=22)
        return k

    deep = lambda P, a, c: 0.012 * noise(P.astype(F), 0.5, 3, seed=23) * (np.abs(P[:, 2] - 2.4) > 0.9)
    b.grid("pvp_ground", (-X, 0, ZA), (2 * X, 0, 0), (0, 0, ZR - ZA), (0, 1, 0), 0.33,
             [(gx0 + X, ZA - gz1, gx1 + X, ZA - gz0)], colour, deep)  # fmt: skip
    for lo, hi in (((-X, ZR), (X, gz0)), ((-X, gz1), (X, ZA)), ((-X, gz0), (gx0, gz1)), ((gx1, gz0), (X, gz1))):
        b.firm("stone", (lo[0], -1.6, lo[1]), (hi[0], 0, hi[1]))
    b.grid("pvp_concrete", (gx0, -t, gz0), (gx1 - gx0, 0, 0), (0, t, 0), (0, 0, 1), 0.3)
    b.grid("pvp_concrete", (gx1, -t, gz1), (gx0 - gx1, 0, 0), (0, t, 0), (0, 0, -1), 0.3)
    b.both("pvp_concrete", "stone", (gx0, -t - 0.4, gz0 - 0.3), (gx1, -t, gz1 + 0.3), 0.01)
    for m in (-1, 1):
        for i in range(5):
            h = -t + (i + 1) * t / 6
            x = m * (gx1 - 1.75 + i * 0.35)
            b.both("pvp_concrete", "stone", (x, -t, gz0), (m * gx1, h, gz1), 0.012)
        b.grid(
            "pvp_concrete", (m * gx1, -t, gz0 if m < 0 else gz1), (0, 0, (gz1 - gz0) * -m), (0, t, 0), (-m, 0, 0), 0.3
        )
    for z in (gz0 - 0.10, gz1 + 0.10):
        b.casing("pvp_rail", (-X, -0.05, z - 0.036), (X, 0.022, z + 0.036), 0.008)
        for s in (-1, 1):
            b.casing("pvp_slit", (-X, -0.03, z + s * 0.055 - 0.016), (X, 0.004, z + s * 0.055 + 0.016), 0.002)
    for z in (gz0, gz1):
        b.casing("pvp_yellow", (gx0, -0.09, z - 0.028), (gx1, 0.007, z + 0.008), 0.003)
    for z in (-8.9, -7.46):
        b.casing("pvp_rail", (-X, -0.05, z - 0.036), (X, 0.020, z + 0.036), 0.008)


def walls(b):
    onto = [(x + 1.15 + X, 5.0, x + 4.35 + X, 8.3) for x in AXES[:-1]] + [(1.2, 5.0, 4.4, 8.3), (39.6, 5.0, 42.8, 8.3)]
    b.grid("pvp_brick", (-X, 0, ZR), (2 * X, 0, 0), (0, EAVES, 0), (0, 0, 1), 0.22, onto, plastermask(2.6, 3))
    for i, a in enumerate(onto):
        window(b, (a[0] - X, a[1], ZR - 0.1), (1, 0, 0), (0, 0, 1), 3.2, 3.3, 8, 7, 0.70, 30 + i)
    b.firm("brick", (-X, -1, ZR - 0.5), (X, 12, ZR))
    onto = [(X - x - 4.35, 0.5, X - x - 1.15, 3.8) for x in AXES[:-1]] + [(1.2, 0.5, 4.4, 3.8), (39.6, 0.5, 42.8, 3.8)]
    b.grid("pvp_brick", (X, 4.7, ZS), (-2 * X, 0, 0), (0, EAVES - 4.7, 0), (0, 0, -1), 0.3, onto, plastermask(-3, 5))
    b.grid("pvp_brick", (-X, 4.7, ZS + 0.4), (2 * X, 0, 0), (0, EAVES - 4.7, 0), (0, 0, 1), 1.0,
             [(2 * X - a[2], a[1], 2 * X - a[0], a[3]) for a in onto])  # fmt: skip
    for i, a in enumerate(onto):
        window(b, (X - a[0], 5.2, ZS + 0.12), (-1, 0, 0), (0, 0, -1), 3.2, 3.3, 8, 7, 0.38, 50 + i)
        for s in (a[0], a[2]):
            b.casing("pvp_brick", (X - s - 0.01, 5.2, ZS), (X - s + 0.01, 8.5, ZS + 0.4), 0.002)
    b.casing("pvp_steel", (-X, 4.35, ZS - 0.12), (X, 4.75, ZS + 0.42), 0.01)
    b.firm("brick", (-X, 4.35, ZS), (X, 12, ZS + 0.4))
    onto = [(X - x - 4.1, 1.5, X - x - 1.4, 3.0) for x in AXES[:-1]]
    b.grid("pvp_brick", (X, 0, ZA), (-2 * X, 0, 0), (0, 3.9, 0), (0, 0, -1), 0.22, onto, plastermask(1.5, 9))
    for i, a in enumerate(onto):
        window(b, (X - a[0], 1.5, ZA + 0.1), (-1, 0, 0), (0, 0, -1), 2.7, 1.5, 6, 3, 0.80, 70 + i)
    b.firm("brick", (-X, -1, ZA), (X, 5, ZA + 0.5))
    for m in (-1, 1):
        u = (0, 0, (ZA - ZR) * m)
        o = (m * X, 0, ZR if m > 0 else ZA)
        w = lambda z0, z1: sorted(((z0 - ZR) if m > 0 else (ZA - z0), (z1 - ZR) if m > 0 else (ZA - z1)))
        band = [(w(z, z + 3.2)[0], 5.6, w(z, z + 3.2)[1], 8.3) for z in (-10.6, -6.4, -2.2, 2.0)]
        b.grid("pvp_brick", o, u, (0, FIRST, 0), (-m, 0, 0), 0.25, band, plastermask(2.9, 11 + m))
        for i, a in enumerate(band):
            p = np.array(o, float) + np.array([m * 0.1, 5.6, m * a[0]])
            window(b, p, (0, 0, m), (-m, 0, 0), 3.2, 2.7, 8, 6, 0.75, 90 + i + 10 * m)
        b.firm("brick", (m * X, -1, ZR), (m * (X + 0.5), 12.5, ZA))
        for i in range(38):
            y = i * 0.115
            b.casing(
                "pvp_gate",
                (m * (X - 0.10), y, -0.2),
                (m * (X - 0.055), y + 0.108, 5.0),
                0.012,
                var=0.35 + 0.2 * rng.random(),
            )
        for z in (-0.32, 5.0):
            b.casing("pvp_steel", (m * (X - 0.2), 0, z), (m * X, 4.6, z + 0.12), 0.006)
        b.casing("pvp_steel", (m * (X - 0.55), 4.35, -0.4), (m * X, 5.0, 5.2), 0.02)
        door = [(1.1, 0, 3.1, 2.6), (11.7, 0, 14.7, 2.8), (22.4, 0, 24.9, 2.6)]
        glass = [(4.2, 3.0, 7.4, 4.6), (8.0, 3.0, 11.2, 4.6), (15.2, 3.0, 18.4, 4.6)]
        for s in (0, 1):
            x = m * (17.0 + s * 0.34)
            n = (m * (1 if s else -1), 0, 0)
            b.grid(
                "pvp_brick",
                (x, 0, ZR),
                (0, 0, ZA - ZR),
                (0, 5.2, 0),
                n,
                0.22,
                door + glass,
                plastermask(2.0, 15 + s + 2 * m),
            )
        b.grid("pvp_concrete", (m * 17.0, 5.2, ZR), (m * 0.34, 0, 0), (0, 0, ZA - ZR), (0, 1, 0), 0.5)
        for a in glass:
            window(b, (m * 17.17, a[1], ZR + a[0]), (0, 0, 1), (-m, 0, 0), 3.2, 1.6, 8, 4, 0.72, int(120 + a[0]))
        for a in door:
            for z in (a[0], a[2]):
                k = -1 if z == a[0] else 1
                b.casing(
                    "pvp_steel",
                    (m * 16.96, 0, ZR + z - 0.05 * (k > 0) - 0.0),
                    (m * 17.38, a[3], ZR + z + 0.05 * (k < 0)),
                    0.006,
                )
            b.casing(
                "pvp_steel",
                (m * 16.96, a[3] - 0.02, ZR + a[0] - 0.15),
                (m * 17.38, a[3] + 0.18, ZR + a[2] + 0.15),
                0.006,
            )
        z = [0] + [v for a in door for v in (a[0], a[2])] + [ZA - ZR]
        for i in range(0, len(z), 2):
            b.firm("brick", (m * 17.0, 0, ZR + z[i]), (m * 17.34, 5.2, ZR + z[i + 1]))
        for a in door:
            b.firm("brick", (m * 17.0, a[3], ZR + a[0]), (m * 17.34, 5.2, ZR + a[2]))


def framework(b):
    for i, x in enumerate(AXES):
        for z in (ZR + 0.22, ZS + 0.15):
            b.girder("pvp_steel", (x, 0, z), (x, EAVES, z), 0.26, 0.34, 0.02, (0, 0, 1))
            for y in np.arange(0.6, EAVES, 0.55):
                b.casing("pvp_steel", (x - 0.13, y, z - 0.175), (x + 0.13, y + 0.018, z + 0.175), 0.002)
        z = ZS + 0.15
        b.both("pvp_concrete", "stone", (x - 0.34, -0.2, z - 0.34), (x + 0.34, 1.05, z + 0.34), 0.025)
        for y in (0.3, 0.6, 0.9):
            b.casing("pvp_yellow", (x - 0.343, y - 0.06, z - 0.343), (x + 0.343, y + 0.06, z + 0.343), 0.025)
        b.firm("metal", (x - 0.13, 0, z - 0.17), (x + 0.13, 4.4, z + 0.17))
        b.firm("metal", (x - 0.13, 0, ZR), (x + 0.13, EAVES, ZR + 0.4))
        zm = (ZR + ZS) / 2
        links, right, peak = (
            np.array([x, EAVES, ZR]),
            np.array([x, EAVES, ZS + 0.3]),
            np.array([x, FIRST - 0.15, zm]),
        )
        for k in (-0.05, 0.05):
            v = np.array([k, 0, 0])
            b.beam("pvp_steel", links + v, right + v, 0.012, 0.14, 0.002)
            b.beam("pvp_steel", links + v, peak + v, 0.012, 0.14, 0.002)
            b.beam("pvp_steel", right + v, peak + v, 0.012, 0.14, 0.002)
        n = 5
        for a, c in ((links, peak), (right, peak)):
            foot = np.array([x, EAVES, zm])
            for j in range(1, n):
                o = a + (c - a) * j / n
                u = a + (foot - a) * j / n
                b.beam("pvp_steel", u, o, 0.06, 0.06, 0.003)
                b.beam("pvp_steel", a + (foot - a) * (j - 1) / n if j > 1 else a, o, 0.05, 0.05, 0.003)
                b.casing("pvp_steel", u - [0.07, 0.10, 0.12], u + [0.07, 0.12, 0.12], 0.003)
            b.beam("pvp_steel", a + (foot - a) * (n - 1) / n, c, 0.05, 0.05, 0.003)
        b.beam("pvp_steel", (x, EAVES, zm), peak, 0.07, 0.07, 0.003)
        for z in (ZR + 0.75, ZS - 0.55):
            b.casing(
                "pvp_steel",
                (x - 0.12, 7.05, min(z, z + np.sign(z) * 0.4)),
                (x + 0.12, 7.25, max(z, z + np.sign(z) * 0.5)),
                0.005,
            )
        b.girder("pvp_steel", (x, 4.45, ZS + 0.3), (x, 3.75, ZA), 0.12, 0.22, 0.012)
    for z in (ZR + 0.75, ZS - 0.55):
        b.girder("pvp_steel", (-X, 7.45, z), (X, 7.45, z), 0.22, 0.40, 0.02)
        b.casing("pvp_rail", (-X, 7.65, z - 0.03), (X, 7.70, z + 0.03), 0.005)


def roof(b):
    zm = (ZR + ZS) / 2
    for side, z0 in ((-1, ZR - 0.4), (1, ZS + 0.8)):
        o = np.array([-X - 0.3, EAVES - 0.05, z0])
        v = np.array([0, FIRST + 0.05, zm]) - np.array([0, EAVES - 0.05, z0])
        l = np.linalg.norm(v)
        n = np.array([0, abs(v[2]), abs(v[1]) * side]) / l
        for i in range(9):
            p = o + v * (i + 0.02) / 8.2 - n * 0.07
            b.casing("pvp_steel", p - [0, 0.05, 0.03], p + [2 * X + 0.6, 0.05, 0.03], 0.004)
        rows, columns = 5, 52
        for i in range(columns):
            for j in range(rows):
                w = rng.random()
                hole = noise(np.array([[i * 0.21, j * 0.5, side * 3]], F), 1, 2, seed=31)[0]
                light = i % 9 in (4,) and j in (1, 2, 3)
                if hole > 0.30 or w < 0.03:
                    continue
                q = o + np.array([i * 0.85, 0, 0]) + v * j / rows + n * (0.012 * ((i + j) % 2) + 0.004 * rng.random())
                tilt = (rng.random() - 0.5) * (0.10 if w > 0.93 else 0.01)
                b.metal("pvp_light" if light else "pvp_roof", q, (0.93, tilt, 0), v / rows * 1.05, n, 0.13, 0.03, 2,
                        0.2 + 0.6 * rng.random(), 0.02, i * 7 + j)  # fmt: skip
    b.casing("pvp_roof", (-X - 0.3, FIRST - 0.02, zm - 0.3), (X + 0.3, FIRST + 0.05, zm + 0.3), 0.02)
    o = np.array([-X, 3.95, ZA + 0.3])
    v = np.array([0, 4.72, ZS + 0.4]) - np.array([0, 3.95, ZA + 0.3])
    n = np.array([0, abs(v[2]), v[1]]) / np.linalg.norm(v)
    for i in range(52):
        for j in range(2):
            if rng.random() < 0.05:
                continue
            q = o + np.array([i * 0.85, 0, 0]) + v * j / 2 + n * 0.008 * ((i + j) % 2)
            textile = "pvp_light" if i % 6 == 3 and j == 1 else "pvp_roof"
            b.metal(
                textile, q, (0.93, 0, 0), v / 2 * 1.04, n, 0.13, 0.03, 1, 0.2 + 0.6 * rng.random(), 0.01, i + 90 * j
            )
    b.firm("metal", (-X, 12.5, ZR), (X, 13, ZA))


def everything():
    b = Build()
    for f in (ground, walls, framework, roof, gallery, pipes):
        f(b)
    return b


if __name__ == "__main__":
    b = everything()
    b.emit("pvp_hall")
    container("pvp_container_a", "pvp_lacquer_a")
    container("pvp_container_b", "pvp_lacquer_b")
    if "--gaze" in sys.argv:
        import mesh

        t = [(p, q, (0.6, 0.5, 0.4)) for l in b.t.values() for p, _, q, _, _ in l]
        mesh.gaze("cache/pvp_gaze.png", t, ("front", "upper", "slanted"), 900)
