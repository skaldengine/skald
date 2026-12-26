import numpy as np
import sdf
from shapes import moved, rotate, rotation, edges, cuboid, emit
from noises import noise
from skraw import Part

X, Z, DEEP = 5.0, 9.0, 0.7
WINDOW = (-5.2, 0.0, 5.2)
W, H = 1.4, 4.2
BANK = 1.35
F = np.float32


def pointed(x, y, wide, high):
    R = wide / 2 * 1.72
    upper = high - np.sqrt(R * R - (R - wide / 2) ** 2)
    q = np.abs(x)
    d = np.where(y > upper, np.hypot(q + R - wide / 2, y - upper) - R, q - wide / 2)
    return np.maximum(d, -y)


def stones(u, v, w, h):
    r = np.floor(v / h)
    s = u / w + (r % 2) * 0.5 + np.sin(r * 12.9) * 0.18
    f = np.minimum(np.abs(((s + 0.5) % 1) - 0.5) * w, np.abs(((v / h + 0.5) % 1) - 0.5) * h)
    return f, np.sin((np.floor(s) * 127.1 + r * 311.7)) * 43758.5 % 1


def chapel():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        ax = np.abs(x)
        R = 6.9
        roof = np.where(y > 4.6, np.hypot(ax + R - X, y - 4.6) - R, ax - X)
        room = np.maximum(np.maximum(roof, -y), np.abs(z) - Z)
        rippe = np.abs(((z + 2.6) / 5.2 + 0.5) % 1 - 0.5) * 5.2
        column = sdf.smax(-roof - 0.34, rippe - 0.24, 0.06)
        room = np.maximum(room, -column)
        plinth = np.maximum(-roof - 0.16, y - 0.62)
        room = np.maximum(room, -plinth)
        fu, n = stones(np.where(ax > X - 0.8, z, x), y, 0.86, 0.43)
        fb, nb = stones(x, z, 1.05, 0.78)
        wall = 0.018 * np.exp(-((fu / 0.028) ** 2)) + 0.012 * n
        ground = 0.010 * np.exp(-((fb / 0.025) ** 2)) + 0.007 * nb
        room = room + np.where(y < 0.05, -ground, wall * (y > 0.1))
        off = np.maximum(
            np.maximum(ax - X - DEEP, np.abs(z) - Z - DEEP),
            np.maximum(np.hypot(ax + R - X, np.maximum(y - 4.6, 0)) - R - 0.5, -y - 0.5),
        )
        d = np.maximum(off, -room)
        for z0 in WINDOW:
            t = np.clip((X + 0.32 - np.abs(x)) / 0.32, 0, 1)
            q = pointed(z - z0, y - BANK + 0.16 * t, W - 0.05 + 0.5 * t, H - 0.03 + 0.42 * t)
            d = sdf.smax(d, -np.maximum(q, 4 - x), 0.03)
        circular = np.hypot(x, y - 6.05) - 1.66 - 0.22 * np.clip((z + Z + 0.3) / 0.3, 0, 1)
        d = sdf.smax(d, -np.maximum(circular, z + Z - 0.5), 0.03)
        gate = pointed(x, y + 0.05, 2.7, 3.55)
        d = sdf.smax(d, -np.maximum(gate, z + Z - 0.5), 0.04)
        gate = pointed(x, y + 0.05, 2.4, 3.4)
        d = sdf.smax(d, -np.maximum(gate, -z + Z - 0.5), 0.04)
        return d + 0.010 * noise(p * 2.1, 2) + 0.004 * noise(p * 9, 2)

    pos, nrm, tri = sdf.mesh(f, (-X - 1, -0.6, -Z - 1), (X + 1, 10.4, Z + 1), 0.052)
    pos, nrm, tri, bottom = _cut(pos, nrm, tri, 0.04)
    emit("hall", [_part("glass_rampart", pos, nrm, tri[~bottom]), _part("glass_ground", pos, nrm, tri[bottom])])


def _cut(pos, nrm, tri, y):
    h = pos[:, 1] - y
    h = np.where(np.abs(h) < 1e-5, 1e-5, h)
    u = h[tri] < 0
    across = u.any(1) & ~u.all(1)
    t = tri[across]
    v = u[across]
    alone = np.where(v.sum(1) == 1, v.argmax(1), (~v).argmax(1))
    a, b, c = (t[np.arange(len(t)), (alone + k) % 3] for k in range(3))

    def middle(p, q):
        p, q = np.minimum(p, q), np.maximum(p, q)
        w = (h[p] / (h[p] - h[q]))[:, None].astype(pos.dtype)
        return pos[p] + (pos[q] - pos[p]) * w, nrm[p] + (nrm[q] - nrm[p]) * w

    (down, nab), (ac, nac) = middle(a, b), middle(a, c)
    n, k = len(pos), np.arange(len(t))
    x, z = n + k, n + len(t) + k
    new = np.concatenate([np.stack([a, x, z], 1), np.stack([x, b, c], 1), np.stack([x, c, z], 1)])
    ist = h[a] < 0
    return (
        np.concatenate([pos, down, ac]),
        np.concatenate([nrm, nab, nac]),
        np.concatenate([tri[~across], new]),
        np.concatenate([u[~across].all(1), ist, ~ist, ~ist]),
    )


def _part(mat, pos, nrm, tri):
    i, t = np.unique(tri, return_inverse=True)
    return Part(mat, pos[i], nrm[i], t.reshape(-1, 3))


def grotto():
    def room(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        hollow = sdf.elbow(p, (0.3, 1.4, -16.8), (5.6, 3.9, 6.4))
        hollow = sdf.smin(hollow, sdf.elbow(p, (0, 1.2, -10.6), (1.9, 2.5, 2.6)), 0.8)
        hollow = sdf.smin(hollow, sdf.cone(p, (1.6, 3.5, -17.5), (4.2, 8.5, -18.6), 1.0, 1.3), 0.7)
        rock = (
            0.55 * noise(p * 0.55 + 7, 3) + 0.20 * noise(p * np.array([1.7, 2.6, 1.7], F), 3) + 0.05 * noise(p * 7, 2)
        )
        hollow = hollow + rock * np.clip((-9.3 - z) / 1.2, 0, 1)
        return sdf.smax(hollow, -(y + 0.02 + 0.05 * noise(p * 1.4, 3) - 0.05), 0.35)

    def f(p):
        y, z, hollow = p[:, 1], p[:, 2], room(p)
        outside = hollow - 0.9
        outside = np.maximum(outside, np.maximum(z + 9.62, y - 5.6))
        outside = np.maximum(outside, np.where(z > -11.5, y - 4.05, -9))
        return np.maximum(outside, -hollow)

    pos, nrm, tri = sdf.mesh(f, (-7.5, -2, -25), (8, 6, -9.4), 0.074)
    inside = np.abs(room(pos.astype(F))) < 0.05
    tri = tri[inside[tri].any(1)]
    da, tri = np.unique(tri, return_inverse=True)
    pos, nrm, tri = pos[da], nrm[da], tri.reshape(-1, 3)
    deep = np.array([[0, -14, -16.6], [0.1, -14, -16.6], [0, -14, -16.5]], F)
    upper = np.tile(np.array([0, 1, 0], F), (3, 1))
    emit("cave", [Part("glass_rock", pos, nrm, tri), Part("glass_rock", deep, upper, [[0, 2, 1]])])


def board(name, mat, w, h, nx, ny, circular=False):
    x, y = np.meshgrid(np.linspace(-w / 2, w / 2, nx + 1), np.linspace(0, h, ny + 1))
    p = np.stack([x, y, 0 * x], -1).reshape(-1, 3)
    uv = np.stack([x / w + 0.5, 1 - y / h], -1).reshape(-1, 2)
    i = (np.arange(ny)[:, None] * (nx + 1) + np.arange(nx)).ravel()
    t = np.concatenate([np.stack([i, i + 1, i + nx + 2], 1), np.stack([i, i + nx + 2, i + nx + 1], 1)])
    if circular:
        c = p[t].mean(1) - [0, h / 2, 0]
        t = t[np.hypot(c[:, 0], c[:, 1]) < w / 2]
    emit(name, [Part(mat, p, np.tile([0.0, 0, 1], (len(p), 1)), t, uv=uv)])


def furniture():
    rng = np.random.RandomState(3)
    t = []
    for k in range(5):
        z = (k - 2) * 0.186
        a = cuboid("glass_wood", (0, 0, 0), (1.16 + rng.uniform(-0.03, 0.03), 0.031, 0.0905), 0.006)
        t.append(
            moved(
                a,
                (rng.uniform(-0.01, 0.01), 0.835 + rng.uniform(-0.003, 0.003), z),
                rotation(z=rng.uniform(-0.25, 0.25), x=rng.uniform(-0.6, 0.6)),
            )
        )
    for x in (-0.88, 0.88):
        t.append(cuboid("glass_wood", (x, 0.765, 0), (0.05, 0.04, 0.44), 0.006))
        for s in (-1, 1):
            t.append(
                moved(
                    cuboid("glass_wood", (0, 0.36, 0), (0.042, 0.385, 0.042), 0.007),
                    (x, 0, s * 0.34),
                    rotation(x=-6 * s, z=4 * np.sign(x)),
                )
            )
    t.append(cuboid("glass_wood", (0, 0.23, 0), (0.92, 0.032, 0.045), 0.006))
    emit("worktable", t)
    emit("chapelfloor", [cuboid("glass_ground", (0, -0.086, 0), (5.5, 0.10, 9.72))])
    p = [
        (0, 0),
        (0.30, 0, 1),
        (0.30, 0.10, 1),
        (0.235, 0.16),
        (0.205, 0.24),
        (0.195, 0.72),
        (0.225, 0.82),
        (0.28, 0.88, 1),
        (0.28, 0.985, 1),
        (0, 0.985),
    ]
    from shapes import arc

    emit("plinth", [rotate("glass_rampart", arc(p), 40)])
    q = np.linspace(0, 2 * np.pi, 13)
    ring = rotate("glass_iron", np.stack([0.034 - 0.003 * np.cos(q), 0.128 - 0.003 * np.sin(q)], 1)[::-1], 48)
    legs = [
        moved(
            rotate("glass_iron", [(0, -0.002), (0.003, 0), (0.0026, 0.130), (0, 0.132)], 10),
            (0.052 * np.cos(a), 0, 0.052 * np.sin(a)),
            rotation(y=-np.degrees(a) - 90) @ rotation(x=-8),
        )
        for a in (0.4, 2.5, 4.6)
    ]
    emit("tripod", [ring, *legs])
    b = []
    y = 0.0
    for k, (w, h, d) in enumerate(((0.125, 0.021, 0.17), (0.11, 0.016, 0.155), (0.10, 0.024, 0.14))):
        R = rotation(y=(-9, 14, 3)[k])
        b.append(moved(cuboid("glass_paper", (0.003, y + h, 0), (w - 0.008, h - 0.004, d - 0.006)), turn=R))
        for s in (-1, 1):
            b.append(moved(cuboid("glass_leather", (0, y + h + s * (h - 0.002), 0), (w, 0.0024, d), 0.001), turn=R))
        b.append(moved(cuboid("glass_leather", (-w, y + h, 0), (0.003, h, d), 0.0012), turn=R))
        y += 2 * h + 0.001
    emit("books", b)
    p = [
        (0, 0),
        (0.017, 0.0, 1),
        (0.0175, 0.004),
        (0.0165, 0.06),
        (0.0168, 0.088),
        (0.0150, 0.096),
        (0.0125, 0.0925),
        (0, 0.089),
    ]
    wick = rotate("glass_wick", [(0, 0.085), (0.0011, 0.086), (0.0009, 0.103), (0, 0.104)], 8)
    teller = rotate(
        "glass_brass",
        arc(
            [
                (0, -0.008),
                (0.030, -0.008),
                (0.042, -0.001),
                (0.0435, 0.001),
                (0.041, 0.0015),
                (0.028, -0.004),
                (0, -0.004),
            ]
        ),
        48,
    )
    emit("candle", [rotate("glass_wax", arc(p), 40), wick, teller])
    f = [(0, -0.0035), (0.0028, -0.002), (0.0054, 0.005), (0.0060, 0.011), (0.0046, 0.021), (0.0022, 0.032), (0, 0.041)]
    emit("flame", [rotate("glass_flame", arc(f), 40)])


def shields():
    a = np.linspace(-np.pi / 2, np.pi / 2, 33)
    emit("shield", [rotate("glass_shield", np.stack([np.cos(a), np.sin(a)], 1), 64)])
    board("veil", "glass_smoke", 1.0, 1.0, 8, 8)


def every():
    for k in range(3):
        board(f"window{k}", f"glass_window{k}", W, H, 6, 18)
    board("rose", "glass_rose", 3.4, 3.4, 40, 40, circular=True)
    board("disc", "glass_disc", 1.0, 1.0, 1, 1)
    furniture()
    shields()
    chapel()
    grotto()
