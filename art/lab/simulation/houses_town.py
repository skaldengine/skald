import numpy as np
from components import barrel, grain, shield, fence
from timbering import roof, house, chimney, wall
from form import Form


def baker(seed):
    f = Form(seed)
    house(
        f, 9.2, 8.4, 2, seed % 2 == 0, "plaster_" + "ce"[seed % 2], "brick", "shutter_b", 50, 0.3, "rampart", seed, 0, 0
    )
    f.turner("rampart", [(1.5, -0.6), (1.5, 1.1), (1.25, 1.8), (0.7, 2.2), (0.05, 2.35)], 12, (3.4, 0, 4.6), False)
    chimney(f, 3.4, 4.9, 1.8, 6.0, 0.36)
    shield(f, -3.4, 3.0, -4.35)
    f.casing("boards", (2.2, 0.85, -4.6), (1.1, 0.05, 0.35))
    for i in range(5):
        f.turner("bread", [(0.17, 0), (0.18, 0.07), (0.1, 0.15), (0.01, 0.17)], 7, (1.4 + i * 0.4, 0.9, -4.6), False)
    return f


def brauer(seed):
    f = Form(seed)
    house(f, 11, 9.6, 2, False, "plaster_b", "brick", "shutter_a", 48, 0.25, "rampart", seed, 0, 0.4, 2)
    for i in range(7):
        barrel(f, -4 + (i % 4) * 0.85, -5.5 - (i // 4) * 0.8, 0, 1.1)
    f.turner("copper", [(0.9, 0), (1.0, 0.6), (0.8, 1.3), (0.2, 1.8), (0.12, 2.6)], 14, (4.3, 0, -5.4))
    shield(f, 1.0, 3.1, -4.9, "copper")
    return f


def weber(seed):
    f = Form(seed)
    house(f, 9, 8.4, 2, True, "plaster_" + "fd"[seed % 2], "brick", "shutter_c", 52, 0.3, "plaster", seed)
    for i, m in enumerate(("fabric_red", "fabric_blue", "fabric", "fabric_gold")):
        x = -3 + i * 2
        for s in (-1, 1):
            f.casing("beam", (x + s * 0.85, 1.1, 5.2), (0.05, 1.25, 0.05))
        f.casing("beam", (x, 2.3, 5.2), (0.95, 0.05, 0.05))
        f.casing(m, (x, 1.45, 5.2), (0.72, 0.82, 0.025))
    return f


def market(seed):
    f = Form(seed)
    r = np.random.default_rng(seed)
    colours = ["fabric_red", "fabric_blue", "fabric_gold", "fabric_red", "fabric_green", "fabric_blue"]
    for i in range(6):
        x, z = -6.4 + (i % 3) * 6.4, -3.9 + (i // 3) * 8.2
        alt = f.spot(x, 0, z, 180 * (i // 3) + r.uniform(-6, 6))
        B, T = 1.7, 1.15
        for sx in (-1, 1):
            f.casing("beam", (sx * B, 1.1, -T), (0.05, 1.25, 0.05))
            f.casing("beam", (sx * B, 1.3, T), (0.05, 1.4, 0.05))
        n = 8
        for k in range(n):
            a, b = -B - 0.25 + (2 * B + 0.5) * k / n, -B - 0.25 + (2 * B + 0.5) * (k + 1) / n
            m = colours[i] if k % 2 == 0 else "fabric"
            v, h = (2.2, -T - 0.55), (2.85, T + 0.2)
            e = [(a, v[0], v[1]), (a, h[0], h[1]), (b, h[0], h[1]), (b, v[0], v[1])]
            f.area(m, e), f.area(m, e[::-1], ao=0.7)
            e = [(a, v[0] - 0.28, v[1]), (a, v[0], v[1]), (b, v[0], v[1]), (b, v[0] - 0.28, v[1])]
            f.area(m, e), f.area(m, e[::-1])
        f.casing("boards", (0, 0.88, -T + 0.35), (B, 0.05, 0.5))
        f.casing("boards", (0, 0.44, -T + 0.3), (B - 0.1, 0.42, 0.4), without="yY")
        for k in range(9):
            q, w = -B + 0.3 + k * (2 * B - 0.6) / 8, k % 3
            ware = ["bread", "apple", "cabbage", "wool", "sack"][(i + w) % 5]
            f.turner(
                ware, [(0.14, 0), (0.17, 0.08), (0.1, 0.17), (0.01, 0.2)], 6, (q, 0.93, -T + 0.2 + 0.3 * (k % 2)), False
            )
        barrel(f, B * 0.7, T - 0.1, 0, 0.8)
        f.casing("boards", (-B * 0.5, 0.25, T), (0.35, 0.25, 0.28), without="y")
        f.pose = alt
    return f


def well(seed):
    f = Form(seed)
    f.turner("rampart", [(1.5, -0.4), (1.5, 0.85), (1.15, 0.85), (1.15, 0.2)], 16, lid=False)
    f.turner("water_dark", [(1.16, 0.3), (1.15, 0.31)], 16)
    for s in (-1, 1):
        f.casing("beam", (s * 1.3, 1.6, 0), (0.09, 1.7, 0.09))
    roof(f, -1.7, 1.7, -1.1, 1.1, 3.0, 45, "brick", (0.2, 0.15), "x", "boards", "beam")
    f.casing("boards", (0, 2.4, 0), (1.3, 0.08, 0.08))
    f.casing("sack", (0.2, 1.8, 0), (0.02, 0.55, 0.02))
    f.turner("boards", [(0.16, 1.05), (0.2, 1.35)], 8, (0.2, 0, 0))
    return f


def inn(seed):
    f = Form(seed)
    alt = f.spot(0, 0, 1.4)
    house(
        f,
        12.6,
        8.6,
        3,
        seed % 2 == 1,
        "plaster_" + "db"[seed % 2],
        "brick",
        "shutter_b",
        50,
        0.32,
        "rampart",
        seed,
        3,
        0,
        2,
    )
    f.pose = alt
    shield(f, 0.9, 3.1, -3.3)
    for i in range(3):
        x = -4.2 + i * 4.2
        f.casing("boards", (x, 0.76, -4.9), (0.95, 0.04, 0.42))
        for s in (-1, 1):
            f.casing("boards", (x + s * 0.7, 0.37, -4.9), (0.05, 0.37, 0.35))
            f.casing("boards", (x, 0.45, -4.9 + s * 0.75), (0.95, 0.035, 0.15))
            f.casing("boards", (x + 0.7, 0.21, -4.9 + s * 0.75), (0.05, 0.21, 0.12))
            f.casing("boards", (x - 0.7, 0.21, -4.9 + s * 0.75), (0.05, 0.21, 0.12))
        for k in range(3):
            f.turner("boards", [(0.05, 0), (0.05, 0.14)], 6, (x - 0.6 + k * 0.6, 0.8, -4.9 + 0.2 * (-1) ** k))
    barrel(f, 6.1, -3.6), barrel(f, 6.1, -4.5), barrel(f, 6.1, -4.05, 0.93)
    return f


def school(seed):
    f = Form(seed)
    house(f, 14.6, 9, 2, False, "plaster_b", "slate", "shutter_a", 46, 0.25, "rampart", seed, 3, 0.4)
    alt = f.spot(0, 11.2, 0)
    f.casing("boards", (0, 0.6, 0), (0.8, 1.3, 0.8))
    f.casing("gold", (0, 0.9, 0), (0.3, 0.3, 0.82))
    roof(f, -0.9, 0.9, -0.9, 0.9, 1.9, 62, "slate", (0.2, 0.2), "x", "boards", "beam", 0.99)
    f.pose = alt
    return f


def heiler(seed):
    f = Form(seed)
    alt = f.spot(-1.2, 0, 1.3)
    house(f, 7.6, 7.4, 2, True, "plaster_a", "reet", "shutter_c", 54, 0.3, "plaster", seed)
    f.pose = alt
    for i in range(4):
        grain(
            f,
            -4.4 + i * 2.3,
            -2.6 + i * 2.3,
            -5.3,
            -3.4,
            0.45,
            0.6,
            ("cabbage", "herb", "cabbage", "lavender")[i],
            seed + i,
        )
    fence(f, [(-4.8, -3.2), (-4.8, -5.6), (-0.7, -5.6)], 0.7), fence(f, [(0.7, -5.6), (4.8, -5.6), (4.8, -3.2)], 0.7)
    return f


def sentry(seed):
    f = Form(seed)
    f.casing("rampart", (0, 4.6, 0), (2.9, 5.6, 2.9), without="yY")
    f.casing("rampart", (0, 10.0, 0), (3.2, 0.2, 3.2))
    for a, b, n in (
        ((3.3, -3.3), (-3.3, -3.3), (0, -1)),
        ((-3.3, 3.3), (3.3, 3.3), (0, 1)),
        ((-3.3, -3.3), (-3.3, 3.3), (-1, 0)),
        ((3.3, 3.3), (3.3, -3.3), (1, 0)),
    ):
        wall(f, a, b, 10.2, 12.8, n, "plaster_a", "beam", (0.28, 0.72), None, None, True, 1.4, seed)
    f.area("beam", [(-3.3, 10.2, -3.3), (3.3, 10.2, -3.3), (3.3, 10.2, 3.3), (-3.3, 10.2, 3.3)], ao=0.5)
    roof(f, -3.3, 3.3, -3.3, 3.3, 12.8, 58, "brick", (0.5, 0.5), "x", "plaster_a", "beam", 0.99)
    f.casing("beam", (0, 1.3, -2.92), (0.8, 1.4, 0.08)), f.casing("door", (0, 1.2, -2.96), (0.65, 1.25, 0.08))
    for y in (4.2, 7.2):
        for x, z in ((0, -2.91), (0, 2.91), (-2.91, 0), (2.91, 0)):
            f.casing("russ", (x, y, z), (0.12 if not x else 0.02, 0.5, 0.12 if not z else 0.02))
    f.casing("fabric_red", (1.6, 6.6, -2.98), (0.55, 1.6, 0.03))
    return f


def church(seed):
    f = Form(seed)
    f.casing("rampart", (0, 3.4, 4.5), (6.2, 4.6, 10.5), without="yY")
    roof(f, -6.2, 6.2, -6, 15, 8.0, 52, "slate", (0.5, 0.3), "z", "rampart")
    f.casing("rampart", (0, 9.5, -10), (3.4, 10.5, 3.4), without="yY")
    for y in (7.2, 13.6, 19.8):
        f.casing("stone", (0, y, -10), (3.6, 0.2, 3.6))
    f.turner("slate", [(5.0, 20.0), (3.0, 23.5), (1.4, 29), (0.05, 38)], 8, (0, 0, -10), False)
    f.turner("gold", [(0.05, 37.6), (0.3, 38.1), (0.05, 38.6)], 8, (0, 0, -10), False)
    f.casing("gold", (0, 39.3, -10), (0.05, 0.9, 0.05)), f.casing("gold", (0, 39.5, -10), (0.45, 0.05, 0.05))
    for w in range(4):
        a = np.radians(90 * w)
        alt = f.spot(-np.sin(a) * 3.4, 0, -10 - np.cos(a) * 3.4, 90 * w)
        archwindow(f, -1.1, 15.2, 0.7, 3.0, "russ"), archwindow(f, 1.1, 15.2, 0.7, 3.0, "russ")
        (
            f.casing("gold", (0, 11.2, -0.03), (1.0, 1.0, 0.03)),
            f.casing("plaster_a", (0, 11.2, -0.05), (0.85, 0.85, 0.03)),
        )
        (
            f.casing("russ", (0, 11.45, -0.09), (0.05, 0.35, 0.02)),
            f.casing("russ", (0.25, 11.2, -0.09), (0.25, 0.05, 0.02)),
        )
        f.pose = alt
    alt = f.spot(0, 0, -13.4)
    archwindow(f, 0, 0.1, 1.2, 3.6, "door")
    f.pose = alt
    for s in (-1, 1):
        for i in range(5):
            z = -3.4 + i * 4.2
            f.casing("rampart", (s * 6.6, 2.6, z - 2.1), (0.55, 3.8, 0.45), without="y")
            alt = f.spot(s * 6.2, 0, z, 90 if s < 0 else -90)
            archwindow(f, 0, 2.2, 0.75, 4.2, "window")
            f.pose = alt
    f.turner("rampart", [(4.4, -1), (4.4, 7.2)], 10, (0, 0, 15), False, 180)
    f.turner("slate", [(4.8, 7.0), (0.05, 11.4)], 10, (0, 0, 15), False, 180)
    return f


def archwindow(f, x, y, b, h, mat):
    for m, k, o in (("stone", 1.25, 0.05), (mat, 1.0, 0.09)):
        w, q = b * k, h * (1 + (k - 1) * 0.4)
        e = [
            (x + w, y, -o),
            (x - w, y, -o),
            (x - w, y + q * 0.68, -o),
            (x - w * 0.62, y + q * 0.88, -o),
            (x, y + q, -o),
            (x + w * 0.62, y + q * 0.88, -o),
            (x + w, y + q * 0.68, -o),
        ]
        f.area(m, e, var=0.9)
