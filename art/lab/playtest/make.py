import os, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path[:0] = [os.path.join(ROOT, "art", "lab", "settings"), os.path.join(ROOT, "art")]
import skraw
from shapes import cuboid, together

TARGET = os.path.join(ROOT, "tests", "lab", "models")
rng = np.random.default_rng(11)
UPPER, WIDE, FOOT = 9.0, 2.5, -1.5
HOLE = (-0.75, 0.95, 7.2, 8.8)
TUB = (-2.0, 2.0, -5.0, -1.0)
DEEP = 1.9


class Pile:
    def __init__(s):
        s.g, s.c = [], []

    def stone(s, a, b, moss=0.2, wobble=0.012, bevel=0.02):
        a, b = np.minimum(a, b), np.maximum(a, b)
        if (b - a).min() < 0.06:
            return
        g = cuboid((a + b) / 2, (b - a) / 2 - 0.006, min(bevel, (b - a).min() * 0.2), rng, wobble)
        c = np.tile([1.0, 0.0, rng.uniform(0.1, 0.9), 0.0], (len(g[0]), 1))
        c[:, 3] = np.clip(moss + rng.normal(0, 0.12), 0, 1)
        s.g.append(g), s.c.append(c)

    def emit(s, name, borders=()):
        place = np.searchsorted(borders, [g[0][:, 2].mean() for g in s.g])
        for k in range(len(borders) + 1):
            i = np.flatnonzero(place == k)
            p, n, t = together([s.g[j] for j in i])
            part = skraw.Part("playtest_stone", p, n, t, col=np.concatenate([s.c[j] for j in i]))
            skraw.write(os.path.join(TARGET, f"playtest_{name}{k if borders else ''}.skraw"), [part])


def parts(a, b, since, till):
    x = [a]
    while x[-1] < b - till * 1.2:
        x.append(x[-1] + rng.uniform(since, till))
    return list(zip(x, x[1:] + [b]))


def free(x0, x1, z0, z1, hole):
    return x1 <= hole[0] or x0 >= hole[1] or z1 <= hole[2] or z0 >= hole[3]


def coating(h, x0, x1, z0, z1, hole=None, y=UPPER, thick=0.34):
    zs = parts(z0, z1, 0.7, 1.05)
    if hole:
        zs = sorted({z for p in zs for z in p if min(abs(z - hole[2]), abs(z - hole[3])) > 0.3} | {hole[2], hole[3]})
        zs = list(zip(zs, zs[1:]))
    for a, b in zs:
        xs = [x for p in parts(x0, x1, 0.8, 1.5) for x in p]
        if hole and not free(x0, x1, a, b, hole):
            xs = [x for x in xs if min(abs(x - hole[0]), abs(x - hole[1])) > 0.25] + [hole[0], hole[1]]
        xs = sorted(set(xs))
        for c, d in zip(xs, xs[1:]):
            if hole and not free(c + 0.01, d - 0.01, a + 0.01, b - 0.01, hole):
                continue
            o = y + rng.normal(0, 0.007)
            h.stone((c, o - thick, a), (d, o, b), moss=0.25, wobble=0.006, bevel=0.014)


def rampart(h, a, b, x, thick, y0, y1, rough=0.0, across=False, arc=None, course=0.46):
    ys = parts(y0, y1, course * 0.85, course * 1.15)
    for i, (u, o) in enumerate(ys):
        for c, d in parts(a - (i % 2) * 0.3, b, 0.7, 1.35):
            c = max(c, a)
            if rough and i == len(ys) - 1 and rng.random() < rough:
                continue
            if arc:
                m, k, r = arc
                high = max(u - k, 0.0)
                w = np.sqrt(max(r * r - high * high, 0.0))
                if c < m - w < d:
                    d = m - w
                elif c < m + w < d:
                    c = m + w
                elif c >= m - w and d <= m + w:
                    continue
            v = rng.normal(0, 0.012)
            e, f = (x - thick + v, x + thick + v), (c, d)
            p, q = ((f[0], u, e[0]), (f[1], o, e[1])) if across else ((e[0], u, f[0]), (e[1], o, f[1]))
            h.stone(p, q, moss=0.18 + 0.3 * (o < 2.0))


def archpiece(h, z0, z1, hole=None):
    m, r = (z0 + z1) / 2, (z1 - z0) / 2 - 0.9
    k = UPPER - 0.55 - r - 0.35
    for x in (-WIDE + 0.1, WIDE - 0.1):
        rampart(h, z0, z1, x, 0.32, k, UPPER - 0.36, arc=(m, k, r + 0.35))
    n = 17
    for i in range(n):
        w0, w1 = np.pi * i / n, np.pi * (i + 1) / n
        w = (w0 + w1) / 2
        for c, d in parts(-WIDE - 0.3, WIDE + 0.3, 1.0, 1.9):
            z, y = m + np.cos(w) * (r + 0.18), k + np.sin(w) * (r + 0.18)
            if hole and not free(c, d, z - 0.2, z + 0.2, hole) and np.sin(w) > 0.7:
                if d - hole[1] > 0.3:
                    c = hole[1]
                elif hole[0] - c > 0.3:
                    d = hole[0]
                else:
                    continue
            b = r * np.pi / n / 2 * 1.04
            g = cuboid((0, 0, 0), ((d - c) / 2 - 0.006, 0.19, b), 0.02, rng, 0.01)
            s, co = np.sin(w - np.pi / 2), np.cos(w - np.pi / 2)
            about = lambda v: np.stack([v[:, 0], v[:, 1] * co + v[:, 2] * s, -v[:, 1] * s + v[:, 2] * co], 1)
            colour = np.tile([1.0, 0.0, rng.uniform(0.1, 0.9), np.clip(rng.normal(0.2, 0.1), 0, 1)], (len(g[0]), 1))
            h.g.append((about(g[0]) + [(c + d) / 2, y, z], about(g[1]), g[2])), h.c.append(colour)
    return k


def pillar(h, z, half, wide=WIDE, upper=UPPER - 0.36):
    for x in (-wide, wide):
        rampart(h, z - half, z + half, x, 0.35, FOOT, upper)
    for s in (-half, half):
        rampart(h, -wide, wide, z + s, 0.3, FOOT, upper, across=True)


def parapet(h, a, b, x, across=False):
    rampart(h, a, b, x, 0.2, UPPER - 0.05, UPPER + 0.62, across=across, course=0.34)
    rampart(h, a, b, x, 0.2, UPPER + 0.62, UPPER + 0.95, across=across, rough=0.4, course=0.34)


def bastion(h, z, half, opened):
    pillar(h, z, half, half)
    for x in (-half + 0.2, half - 0.2):
        parapet(h, z - half, z + half, x)
    for s in (-1, 1):
        zz = z + s * (half - 0.2)
        if s in opened:
            parapet(h, -half, -WIDE + 0.1, zz, True)
            parapet(h, WIDE - 0.1, half, zz, True)
        else:
            parapet(h, -half, half, zz, True)


def bridge():
    ground, wall = Pile(), Pile()
    coating(ground, -5, 5, 15, 25)
    bastion(wall, 20, 5, (-1,))
    coating(ground, -WIDE, WIDE, 2, 15, HOLE)
    k = archpiece(wall, 11.5, 15.0 + 1.9)
    archpiece(wall, 4.6, 11.4, HOLE)
    pillar(wall, 11.5, 0.7, upper=k + 0.2)
    pillar(wall, 3.3, 1.2)
    for x in (-WIDE + 0.1, WIDE - 0.1):
        parapet(wall, 2, 15, x)
    coating(ground, -5, 5, -8, 2, TUB)
    bastion(wall, -3, 5, (-1, 1))
    x0, x1, z0, z1 = TUB
    coating(ground, x0 - 0.3, x1 + 0.3, z0 - 0.3, z1 + 0.3, y=UPPER - DEEP)
    for x in (x0 - 0.18, x1 + 0.18):
        rampart(wall, z0, z1, x, 0.18, UPPER - DEEP - 0.2, UPPER - 0.03)
    for z in (z0 - 0.18, z1 + 0.18):
        rampart(wall, x0 - 0.3, x1 + 0.3, z, 0.18, UPPER - DEEP - 0.2, UPPER - 0.03, across=True)
    coating(ground, -WIDE, WIDE, -20, -8)
    archpiece(wall, -14.8, -8.0)
    pillar(wall, -17.4, 2.6)
    for x in (-WIDE + 0.1, WIDE - 0.1):
        parapet(wall, -20, -8, x)
    parapet(wall, -WIDE, WIDE, -19.8, True)
    for i in range(26):
        z = -20 - rng.uniform(0, 1.6)
        x, y = rng.uniform(-2.4, 2.4), UPPER - 0.5 - (-20 - z) * 2.2 - rng.uniform(0, 1.2)
        wall.stone((x, y, z), (x + 0.8, y + 0.45, z + 1.3), wobble=0.05)
    parts_z = (-14, -8, 2, 8, 15)
    ground.emit("way", parts_z), wall.emit("rampart", parts_z)


def sims():
    h = Pile()
    coating(h, -4.6, -1.8, 21.6, 24.6, y=UPPER + 1.25)
    for z in (21.75, 24.45):
        rampart(h, -4.6, -1.8, z, 0.15, UPPER - 0.1, UPPER + 0.93, across=True, course=0.36)
    for x in (-4.45, -1.95):
        rampart(h, 21.6, 24.6, x, 0.15, UPPER - 0.1, UPPER + 0.93, course=0.36)
    for i, o in enumerate((0.98, 0.72)):
        z = 21.6 - 0.34 * i
        h.stone((-3.9, UPPER - 0.05 + 0.3 * i, z - 0.36), (-2.5, UPPER + o, z), moss=0.35)
    for x, z, w in ((-2.4, 20.5, 0.42), (-3.7, 20.3, 0.36), (-3.1, 20.1, 0.3)):
        h.stone((x, UPPER - 0.03, z), (x + w * 1.5, UPPER + w * 0.62, z + w), moss=0.4, wobble=0.05)
    h.emit("sims")


bridge()
sims()
