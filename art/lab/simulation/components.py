import numpy as np
from timbering import roof, wall


def woodstack(f, x, z, long, high):
    for k in range(high):
        for i in range(int(long / 0.24)):
            f.casing("bark", (x - long / 2 + i * 0.24 + (k % 2) * 0.1, 0.12 + k * 0.21, z), (0.1, 0.1, 0.42))


def barrel(f, x, z, y=0.0, k=1.0):
    p = [(0.27, 0), (0.34, 0.25), (0.36, 0.42), (0.34, 0.6), (0.27, 0.85)]
    f.turner("boards", [(r * k, h * k) for r, h in p], 9, (x, y, z))


def fence(f, pts, high=1.0, every=2.2):
    for a, b in zip(pts[:-1], pts[1:]):
        a, b = np.array([a[0], 0, a[1]], float), np.array([b[0], 0, b[1]], float)
        l = np.linalg.norm(b - a)
        n = max(round(l / every), 1)
        q = np.cross((b - a) / l, [0, 1, 0])
        for i in range(n):
            p = a + (b - a) * i / n
            f.casing("boards", p + [0, high / 2 - 0.2, 0], (0.06, high / 2 + 0.2, 0.06), without="y")
        for h in (0.5, 0.92):
            f.beam("boards", a + [0, high * h, 0], b + [0, high * h, 0], 0.1, 0.05, q)
            f.beam("boards", a + [0, high * h, 0], b + [0, high * h, 0], 0.1, 0.05, -q)


def barn(f, b, t, x=0, z=0, high=3.4, mat="reet", steep=48, yaw=0, seed=1):
    alt = f.spot(x, 0, z, yaw)
    X, Z = b / 2, t / 2
    f.casing("rampart", (0, -0.5, 0), (X + 0.05, 0.75, Z + 0.05), without="y")
    for a, c, n in (
        ((X, -Z), (-X, -Z), (0, -1)),
        ((-X, Z), (X, Z), (0, 1)),
        ((-X, -Z), (-X, Z), (-1, 0)),
        ((X, Z), (X, -Z), (1, 0)),
    ):
        wall(f, a, c, 0.25, high, n, "boards", "beam", (), None, None, True, 2.4, seed)
    f.beam("door", (-1.5, 0.2, -Z - 0.03), (-1.5 + 0.0, 2.9, -Z - 0.03), 0.1, 0.05, (0, 0, -1))
    f.beam("door", (0, 0.1, -Z - 0.05), (0, 2.8, -Z - 0.05), 2.9, 0.06, (0, 0, -1))
    for s in (-1, 1):
        f.beam(
            "beam",
            (s * 0.08 - 1.4 * (s < 0), 0.3, -Z - 0.09),
            (s * 0.08 + 1.4 * (s > 0), 2.6, -Z - 0.09),
            0.13,
            0.04,
            (0, 0, -1),
        )
    top = roof(f, -X, X, -Z, Z, high, steep, mat, (0.6, 0.4), "x", "boards")
    f.pose = alt
    return top


def grain(f, x0, x1, z0, z1, high=0.95, rows=0.85, mat="grain", seed=1):
    r = np.random.default_rng(seed)
    n = max(int((z1 - z0) / rows), 1)
    m = max(int((x1 - x0) / 0.9), 2)
    xs = np.linspace(x0, x1, m + 1)
    for i in range(n):
        z = z0 + (i + 0.5) * rows
        w = rows * 0.36
        h = high * (0.85 + 0.3 * r.random(m + 1))
        dz = r.normal(0, 0.05, m + 1)
        pos, nrm, tri, var = [], [], [], []
        for k in range(m + 1):
            pos += [
                [xs[k], -0.1, z - w + dz[k]],
                [xs[k], h[k], z - w * 0.55 + dz[k]],
                [xs[k], h[k], z + w * 0.55 + dz[k]],
                [xs[k], -0.1, z + w + dz[k]],
            ]
            nrm += [[0, 0.35, -0.94], [0, 0.9, -0.43], [0, 0.9, 0.43], [0, 0.35, 0.94]]
            var += [0.1, 0.55 + 0.4 * r.random(), 0.55 + 0.4 * r.random(), 0.1]
        for k in range(m):
            o = k * 4
            for q in range(3):
                a, b, c, d = o + q, o + q + 1, o + q + 5, o + q + 4
                tri += [[a, b, c], [a, c, d]]
        ao = np.tile([0.35, 1, 1, 0.35], m + 1)
        f.mesh(mat, pos, nrm, tri, var=np.array(var), ao=ao)


def shield(f, x, y, z, mat="gold"):
    f.casing("iron", (x, y + 0.42, z - 0.5), (0.03, 0.03, 0.55))
    f.casing("beam", (x, y, z - 0.68), (0.04, 0.33, 0.33))
    f.casing(mat, (x, y, z - 0.68), (0.055, 0.2, 0.2))
