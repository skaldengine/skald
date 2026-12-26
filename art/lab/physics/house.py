from shapes import *
from walls import division

CLAY, BRICK = "collapse_clay", "collapse_brick"
B, T, D, POSE = 5.0, 4.0, 0.4, 0.3
EAVES, STEEP = 5.15, 0.713


def rampart(long, opened, seed):
    r = np.random.RandomState(seed)
    o = []
    way = [(x0, x1, u, h) for x0, x1, u, h in opened] + [(x0 - 0.3, x1 + 0.3, h, h + 1) for x0, x1, _, h in opened]
    for k in range(8):
        pieces = [(a - long / 2, b - long / 2) for a, b in division(long, r, 0.45, 0.75)]
        for x0, x1, u, h in way:
            if not u <= k < h:
                continue
            new = []
            for a, b in pieces:
                if b <= x0 or a >= x1:
                    new.append((a, b))
                else:
                    new += [(a, x0)] * bool(x0 - a > 0.08) + [(x1, b)] * bool(b - x1 > 0.08)
            pieces = new
        for i, (a, b) in enumerate(pieces):
            s = stone(((b - a) / 2 - 0.003, POSE / 2 - 0.002, D / 2 * r.uniform(0.94, 1.05)), seed + 50 * k + i, fine=7)
            o += back([s], way=((a + b) / 2, (k + 0.5) * POSE, 0))
    for i, (x0, x1, _, h) in enumerate(opened):
        y = (h + 0.5) * POSE
        o.append(beam((x0 - 0.297, y, 0), (x1 + 0.297, y, 0), D * 0.95, POSE - 0.006, seed + 900 + i))
    return o


def field(x, y, z, wide, high, seed, across=False):
    h = (0.06, high / 2, wide / 2) if across else (wide / 2, high / 2, 0.06)
    p, t, e = casing(h, 0.02, 9, seed, 0.004, 0.02, 0.01)
    return back([part(CLAY, p, t, e, None, 0.5, 0.0)], way=(x, y, z))


def height(z):
    return EAVES + (1.85 - abs(z)) * STEEP


def house():
    o = back(rampart(B, [(-1.5, -0.5, 0, 7), (0.4, 1.6, 2, 6)], 3000), way=(0, 0, T / 2 - D / 2))
    o += back(rampart(B, [(-0.6, 0.6, 3, 6)], 4000), way=(0, 0, D / 2 - T / 2))
    for x, s in ((-1, 5000), (1, 6000)):
        o += back(rampart(T - 2 * D - 0.006, [(-0.5, 0.5, 3, 6)], s), (90, 0, 0), (x * (B / 2 - D / 2), 0, 0))
    for i, x in enumerate(np.linspace(-2.2, 2.2, 9)):
        o.append(beam((x, 2.51, -T / 2 - 0.15), (x, 2.51, T / 2 + 0.15), 0.18, 0.215, 7000 + i))
    for i, z in enumerate(np.linspace(-1.85, 1.85, 11)):
        for a, b in ((-2.5, -0.003), (0.003, 2.5)):
            o.append(beam((a, 2.645, z), (b, 2.645, z), 0.362, 0.05, 7100 + 2 * i + (a > 0), fine=5))
    n = 7200
    for y in (2.77, 4.97):
        for z in (-1.85, 1.85):
            n += 1
            o.append(beam((-2.5, y, z), (2.5, y, z), 0.2, 0.196, n))
        for x in (-2.4, 2.4):
            n += 1
            o.append(beam((x, y, -1.747), (x, y, 1.747), 0.2, 0.196, n))
    row = np.linspace(-2.4, 2.4, 4)
    for x, z in [(x, z) for x in row for z in (-1.85, 1.85)] + [(-2.4, 0), (2.4, 0)]:
        n += 1
        o.append(beam((x, 2.87, z), (x, 4.87, z), 0.18, 0.18, n))
    for z in (-1.85, 1.85):
        for i in range(3):
            n += 1
            if z > 0 and i == 1:
                continue
            o += field((row[i] + row[i + 1]) / 2, 3.87, z, 1.415, 1.99, n)
    for x in (-2.4, 2.4):
        for z in (-0.925, 0.925):
            n += 1
            o += field(x, 3.87, z, 1.665, 1.99, n, True)
    first = EAVES + 1.78 * STEEP
    for x in (-2.4, 2.4):
        n += 1
        o.append(beam((x, 5.07, 0), (x, first - 0.1, 0), 0.16, 0.16, n))
    o.append(beam((-2.65, first, 0), (2.65, first, 0), 0.14, 0.2, n + 1))
    w = np.degrees(np.arctan(STEEP))
    for i, x in enumerate(np.linspace(-2.4, 2.4, 5)):
        for s in (-1, 1):
            bottom, upper = (x, height(2.25), 2.25 * s), (x, height(0.075), 0.075 * s)
            o.append(beam(bottom, upper, 0.12, 0.16, 7400 + 2 * i + (s > 0)))
    c, si = np.cos(np.radians(w)), np.sin(np.radians(w))
    for i, x in enumerate((-1.8, -0.6, 0.6, 1.8)):
        for k, u in enumerate(np.linspace(0.05, 2.35, 6)[:-1] + 0.23):
            for s in (-1, 1):
                q = 7500 + 20 * i + 2 * k + (s > 0)
                p, t, e = casing((0.597, 0.03, 0.23 / c - 0.004), 0.012, 9, q, 0.004, 0.02, 0.004)
                high = 0.08 + 0.032
                place = (x, height(u) + c * high, (u + si * high) * s)
                o += back([part(BRICK, p, t, e, None, 0.3 + 0.4 * (q * 0.37 % 1), 0.0)], (0, w * s, 0), place)
    return o


def jetty():
    o, n = [], 8000
    for x in (-3.0, -1.0, 1.0, 3.0):
        for z in (-1, 1):
            n += 1
            o.append(stab((x, 0, 0.8 * z), (x, 2.2, 0.55 * z), 0.09, n))
        n += 2
        o.append(beam((x, 2.29, -0.85), (x, 2.29, 0.85), 0.16, 0.18, n - 1))
        o.append(beam((x + 0.12, 0.5, -0.78), (x + 0.12, 1.75, 0.66), 0.06, 0.12, n))
    for z in (-0.5, 0.5):
        for a, b in ((-4.0, -1.003), (-1.0, 0.997), (1.0, 4.0)):
            n += 1
            o.append(beam((a, 2.47, z), (b, 2.47, z), 0.14, 0.18, n))
    for i, x in enumerate(np.linspace(-3.86, 3.86, 27)):
        o.append(beam((x, 2.585, -0.8), (x, 2.585, 0.8), 0.272, 0.05, 8100 + i, fine=5))
    return o
