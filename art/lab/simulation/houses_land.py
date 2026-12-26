import numpy as np
from components import woodstack, grain, barn, fence
from timbering import house
from form import Form


def yard(seed):
    f = Form(seed)
    alt = f.spot(-3.6, 0, -11.8)
    house(f, 7.6, 8, 1, False, "plaster_" + "abf"[seed % 3], "reet", "shutter_c", 50, 0, "plaster", seed, 0, 0.35)
    f.pose = alt
    barn(f, 6, 8.5, 4.4, -9.8, 3.0, "reet", 50, 90 if seed % 2 else 0, seed)
    if seed % 3 == 2:
        for i in range(3):
            grain(f, -7.4 + i * 5.1, -2.7 + i * 5.1, -4.4, 16.4, 0.5, 1.3, "cabbage", seed + i)
    else:
        grain(f, -7.5, 7.5, -4.2, 16.5, 0.95, 0.85, "grain", seed)
    fence(f, [(-7.8, -5), (-7.8, 16.8), (7.8, 16.8), (7.8, -5)])
    return f


def shepherd(seed):
    f = Form(seed)
    barn(f, 9, 7, -2.5, -8.4, 2.8, "reet", 46, 0, seed)
    fence(f, [(-7.6, -4), (-7.6, 12.6), (7.6, 12.6), (7.6, -4), (1.4, -4)])
    r = np.random.default_rng(seed)
    for _ in range(11):
        alt = f.spot(r.uniform(-6.5, 6.5), 0, r.uniform(-2.5, 11.5), r.uniform(0, 360), r.uniform(0.85, 1.1))
        f.turner("wool", [(0.02, 0.32), (0.27, 0.42), (0.33, 0.6), (0.24, 0.8), (0.02, 0.88)], 8, (0, 0, 0.12), False)
        f.turner("wool", [(0.02, 0.32), (0.27, 0.42), (0.33, 0.6), (0.24, 0.8), (0.02, 0.88)], 8, (0, 0, -0.22), False)
        f.casing("russ", (0, 0.78, -0.62), (0.08, 0.1, 0.15))
        for x in (-0.15, 0.15):
            for z in (-0.3, 0.25):
                f.casing("russ", (x, 0.2, z), (0.035, 0.2, 0.035), without="yY")
        f.pose = alt
    f.casing("boards", (3, 0.3, 4), (1.2, 0.18, 0.3))
    return f


def woodcutter(seed):
    f = Form(seed)
    barn(f, 7, 5.5, -2.8, -3.4, 2.7, "boards", 38, 0, seed)
    r = np.random.default_rng(seed)
    for k in range(3):
        for i in range(5 - k):
            alt = f.spot(3.9, 0.35 + k * 0.52, -2.5 + i * 0.62 + k * 0.31, 90)
            f.pose = f.pose @ np.array([[0, 0, 1, 0], [1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 0, 1.0]])
            f.turner("bark", [(0.3, -2.4), (0.27, 2.4)], 8, lid=True)
            f.pose = alt
    woodstack(f, -2.5, 3.4, 5, 6)
    woodstack(f, -2.5, 4.4, 5, 5)
    for _ in range(5):
        x, z = r.uniform(0, 5), r.uniform(2, 5)
        f.turner("bark", [(0.3, -0.2), (0.25, 0.42)], 8, (x, 0, z))
    return f


def mill(seed):
    f = Form(seed)
    f.turner("plaster_a", [(4.1, -1), (3.9, 0.6), (2.7, 9.2)], 20)
    f.turner("rampart", [(4.25, -1), (4.2, 0.9), (3.95, 1.0)], 20, lid=False)
    f.turner("beam", [(3.25, 5.0), (3.32, 5.0), (3.32, 5.2), (3.2, 5.2)], 20, lid=False)
    f.turner("beam", [(2.75, 9.0), (3.0, 9.0), (3.0, 9.25), (2.7, 9.25)], 20, lid=False)
    f.turner("slate", [(3.05, 9.2), (2.6, 10.6), (1.5, 11.9), (0.05, 12.6)], 20, lid=False)
    f.casing("beam", (0, 10.0, -2.4), (0.22, 0.22, 1.5))
    alt = f.spot(0, 0, -3.92, 0)
    f.casing("beam", (0, 1.4, 0.12), (0.72, 1.3, 0.12))
    f.casing("door", (0, 1.3, 0.05), (0.6, 1.2, 0.1))
    f.pose = alt
    for w, y in ((50, 3.6), (-60, 6.4), (180, 4.4), (0, 6.6)):
        a = np.radians(w)
        r = 3.9 - (y - 0.6) * 0.14
        alt = f.spot(-np.sin(a) * r, y, -np.cos(a) * r, w)
        f.casing("beam", (0, 0, 0.05), (0.42, 0.55, 0.12))
        f.area(
            "window", [(0.32, -0.45, -0.08), (-0.32, -0.45, -0.08), (-0.32, 0.45, -0.08), (0.32, 0.45, -0.08)], var=0.8
        )
        f.pose = alt
    for i in range(4):
        f.casing("sack", (3.2 + (i % 2) * 0.7, 0.35 + (i == 3) * 0.6, -4.6 - (i // 2) * 0.6), (0.3, 0.38, 0.24))
    return f


def wing():
    f = Form(3)
    f.casing("beam", (0, 0, 0.1), (0.3, 0.3, 0.35))
    for i in range(4):
        a = np.radians(45 + 90 * i)
        d, q = np.array([np.sin(a), np.cos(a), 0]), np.array([np.cos(a), -np.sin(a), 0])
        n = np.array([0, 0, -1.0])
        for m in (n, -n):
            f.beam("beam", d * 0.2, d * 6.3, 0.2, 0.14, m)
            for k in range(9):
                f.beam("boards", d * (1.4 + k * 0.6) - q * 0.12, d * (1.4 + k * 0.6) + q * 1.25, 0.07, 0.05, m)
            f.beam("boards", d * 1.3 + q * 1.2, d * 6.3 + q * 1.2, 0.07, 0.05, m)
            e = [d * 1.4 + q * 0.1, d * 6.2 + q * 0.1, d * 6.2 + q * 1.2, d * 1.4 + q * 1.2]
            e = [p + m * 0.02 for p in e]
            f.area("fabric", e if np.cross(e[1] - e[0], e[2] - e[0]) @ m > 0 else e[::-1])
    return f
