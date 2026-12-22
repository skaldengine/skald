"""Gelände von Winterwacht: Lager, Pfad, Arena, Hänge und Berge. -> cache/art/models/{terrain,mountains}.skraw,
cache/art/terrain.hgt (Höhen für die Physik).  python art/terrain.py"""

import numpy as np, os, sys, struct, json

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = ROOT + "/cache/art/"
rs = np.random.RandomState(3)
P = rs.permutation(4096)
G = rs.uniform(0, 2 * np.pi, 4096)
GX, GZ = np.cos(G), np.sin(G)


def perlin(x, z):
    i, j = np.floor(x).astype(np.int64), np.floor(z).astype(np.int64)
    f, g = x - i, z - j
    u, v = f * f * f * (f * (f * 6 - 15) + 10), g * g * g * (g * (g * 6 - 15) + 10)
    h = lambda a, b: (lambda k: GX[k] * (f - a) + GZ[k] * (g - b))(P[(P[(i + a) & 4095] + j + b) & 4095])
    return 1.5 * ((h(0, 0) * (1 - u) + h(1, 0) * u) * (1 - v) + (h(0, 1) * (1 - u) + h(1, 1) * u) * v)


def fbm(x, z, o=5, g=0.5, ridge=False):
    s = 0
    a = 1
    n = 0
    for k in range(o):
        v = perlin(x + 17.7 * k, z - 9.1 * k)
        s = s + a * ((1 - 2 * np.abs(v)) if ridge else v)
        n += a
        a *= g
        x, z = x * 1.62 + z * 1.18, z * 1.62 - x * 1.18
    return s / n


ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
CAMP = (3.0, 36.0)


def path_x(z):
    return 1.6 * np.sin(z * 0.16) * ss(14, 20, z) * ss(40, 30, z) + 3 * ss(26, 35, z)


def fields(x, z):
    """Höhe und Masken (Erde, festgetreten, Glut)"""
    r = np.hypot(x, z)
    cd = np.hypot(x - CAMP[0], z - CAMP[1])
    pd = np.abs(x - path_x(z)) + 9 * ss(36, 40, z) + 9 * ss(13, 10, z) * 0
    wob = 2.2 * fbm(x * 0.07, z * 0.07, 4)
    arena = ss(15.5, 25, r + wob)
    camp = ss(6.0, 14, cd + wob * 0.7)
    way = np.maximum(ss(1.9, 8.5, pd + wob * 0.5), np.maximum(ss(12, 5, z), ss(38, 44, z)))
    free = np.minimum(np.minimum(arena, camp), way)
    slope = (
        1.7 * fbm(x * 0.055, z * 0.055, 5)
        + ss(22, 75, r) * (9 + 8 * fbm(x * 0.022 + 4, z * 0.022, 4))
        + 1.3 * ss(0, 1, free)
        + 2.2 * free * np.clip(fbm(x * 0.11 + 9, z * 0.11, 5, 0.55), -0.3, 1)
    )
    base = -1.35 * ss(14, 30, z) * ss(75, 50, r)  # Lager liegt etwas tiefer als die Arena
    y = (
        base
        + slope * free
        + 0.075 * fbm(x * 0.55, z * 0.55, 4) * (0.45 + 0.55 * free)
        + 0.018 * fbm(x * 2.7, z * 2.7, 4)
        + 0.0035 * fbm(x * 13, z * 13, 3)
    )
    # verwehter Schnee am Arenarand
    y = y + 0.32 * np.exp(-(((r - 15.6 + 1.2 * fbm(x * 0.2, z * 0.2, 3)) / 1.5) ** 2)) * (
        1 - ss(6, 10, z) * ss(5.5, 2.5, np.abs(x - path_x(z)))
    ) * (0.6 + 0.5 * fbm(x * 0.35, z * 0.35, 3))
    melt = ss(1.50, 0.55, cd + 0.45 * fbm(x * 1.6, z * 1.6, 5))
    y = y - 0.085 * melt - 0.03 * ss(2.3, 1.1, cd)
    soil = np.maximum(
        melt, 0.62 * ss(0.30, 0.55, fbm(x * 0.45 + 31, z * 0.45, 5)) * ss(3.0, 0.6, pd) * ss(11, 15, z) * ss(37, 34, z)
    )
    em = ss(0.48, 0.16, cd + 0.12 * fbm(x * 6, z * 6, 3))
    pack = np.maximum(
        0.85 * ss(1.6, 0.35, pd + 0.8 * fbm(x * 0.5, z * 0.5, 4)) * ss(11, 15, z) * ss(38, 35, z),
        np.maximum(
            0.55 * ss(3.6, 1.6, cd + 0.6 * fbm(x * 0.8, z * 0.8, 4)),
            0.40 * ss(12, 4, r + 3 * fbm(x * 0.22, z * 0.22, 4)) * ss(-0.25, 0.35, fbm(x * 0.3 + 7, z * 0.3, 5)),
        ),
    )
    return y, soil, pack, em


def patch(x0, z0, size, step, skirt=0.35):
    n = int(round(size / step)) + 1
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y, so, pk, em = fields(X, Z)
    e = min(step, 0.04)
    nx = -(fields(X + e, Z)[0] - fields(X - e, Z)[0]) / (2 * e)
    nz = -(fields(X, Z + e)[0] - fields(X, Z - e)[0]) / (2 * e)
    N = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([np.ones_like(so), so, pk, em], -1).reshape(-1, 4)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    # Schürze: verdeckt Spalte zwischen unterschiedlich feinen Kacheln
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    m = len(ring)
    s = p[ring] - [0, skirt, 0]
    k = np.arange(m)
    k2 = (k + 1) % m
    o = n * n
    t = np.concatenate([t, np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)])
    return Part("terrain", np.vstack([p, s]), np.vstack([N, N[ring]]), t, None, np.vstack([c, c[ring]]))


if __name__ == "__main__":
    from concurrent.futures import ProcessPoolExecutor

    S = 8
    J = []
    for i in range(-10, 10):
        for j in range(-10, 10):
            cx, cz = i * S + 4, j * S + 4
            r = np.hypot(cx, cz)
            near = r < 17 or np.hypot(cx - CAMP[0], cz - CAMP[1]) < 10 or (8 < cz < 40 and abs(cx - path_x(cz)) < 6)
            mid = r < 34 or np.hypot(cx - CAMP[0], cz - CAMP[1]) < 22
            J.append((i * S, j * S, S, 0.05 if near else 0.2 if mid else 0.5))
    if "berge" not in sys.argv:
        with ProcessPoolExecutor(10) as ex:
            V = list(ex.map(patch, *zip(*J), chunksize=4))
    if "berge" not in sys.argv:
        write(OUT + "models/terrain.skraw", V)
    R = np.concatenate([np.linspace(66, 130, 90), 130 * np.exp(np.linspace(0, np.log(1500 / 130), 330))[1:]])
    th = np.linspace(0, 2 * np.pi, 1500, endpoint=False)
    RR, T = np.meshgrid(R, th, indexing="ij")

    def mh(x, z):
        r = np.hypot(x, z)
        inner = fields(x, z)[0]
        a = np.arctan2(z, x)
        wall = 0.55 + 0.45 * np.sin(a * 2 + 1.1) + 0.25 * np.sin(a * 3)
        m = ss(110, 620, r) * (150 + 150 * wall) + ss(500, 1200, r) * 190
        wx, wz = x + 90 * fbm(x * 0.003 + 7, z * 0.003, 4), z + 90 * fbm(x * 0.003, z * 0.003 + 9, 4)
        q = lambda f, o, g: fbm(wx * f, wz * f, o, g, True)
        big = np.clip(q(0.0024, 3, 0.40) * 0.62 + 0.42, 0, 1)
        rid = np.clip(q(0.0062, 7, 0.46) * 0.5 + 0.5, 0, 1)
        h = (
            m * (0.10 + 0.78 * big**1.5 * (0.55 + 0.45 * rid) + 0.10 * rid * big)
            + ss(80, 200, r) * (12 + 20 * fbm(x * 0.012, z * 0.012, 6))
            + ss(90, 400, r) * 9 * fbm(x * 0.03, z * 0.03, 6, 0.55, True)
        )
        return inner * (1 - ss(80, 130, r)) + (17 + h) * ss(80, 130, r) - 1.2 * ss(82, 74, r)

    X, Z = RR * np.cos(T), RR * np.sin(T)
    Y = mh(X, Z)
    e = np.maximum(RR * 0.002, 0.2)
    nx = -(mh(X + e, Z) - mh(X - e, Z)) / (2 * e)
    nz = -(mh(X, Z + e) - mh(X, Z - e)) / (2 * e)
    n, m = X.shape
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])[:, ::1]
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    fn = np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])
    t = t if fn[1] > 0 else t[:, ::-1]
    ao = np.clip(0.75 + (Y - (np.roll(Y, 9, 1) + np.roll(Y, -9, 1)) / 2) / RR * 6, 0.4, 1)
    write(
        OUT + "models/mountains.skraw",
        [
            Part(
                "mountain",
                pos,
                np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3),
                t,
                None,
                np.stack([ao, 0 * ao, 0 * ao + 0.5, 0 * ao], -1).reshape(-1, 4),
            )
        ],
    )
    a = np.arange(-80, 80.01, 0.25)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = fields(X, Z)[0].astype("<f4")
    open(OUT + "terrain.hgt", "wb").write(struct.pack("<4sIff", b"SKHF", len(a), -80.0, 0.25) + Y.tobytes())
    print("Höhen", Y.shape, Y.min(), Y.max())
