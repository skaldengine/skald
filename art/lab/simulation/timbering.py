import numpy as np

HIGH = 2.65
PLINTH = 0.45


def wall(f, a, b, y0, y1, n, plaster, wood="beam", window=(), door=None, shutter=None, struts=True, dense=1.35, seed=0):
    rng = np.random.default_rng(seed)
    a, b, n = np.array([a[0], 0, a[1]], float), np.array([b[0], 0, b[1]], float), np.array([n[0], 0, n[1]], float)
    l = np.linalg.norm(b - a)
    d = (b - a) / l
    P = lambda s, y, o=0.0: a + d * s + [0, y, 0] + n * o
    corners = [P(0, y0), P(l, y0), P(l, y1), P(0, y1)]
    if np.cross(corners[1] - corners[0], corners[2] - corners[0]) @ n < 0:
        corners = corners[::-1]
    f.area(plaster, corners)
    h = y1 - y0
    B, T = 0.17, 0.05
    if wood:
        f.beam(wood, P(0, y0 + B / 2, T / 2), P(l, y0 + B / 2, T / 2), B, T, n)
        f.beam(wood, P(0, y1 - B / 2, T / 2), P(l, y1 - B / 2, T / 2), B, T, n)
    FB, FH, FY = 0.42, 0.55, y0 + h * 0.56
    TB = 0.55
    off = sorted([(x * l, FB) for x in window] + ([(door * l, TB)] if door is not None else []))
    st = [B / 2] + [q for m, w in off for q in (m - w - B / 2, m + w + B / 2)] + [l - B / 2]
    pos = [st[0]]
    for i in range(1, len(st)):
        free = i % 2 == 1
        if free:
            k = int((st[i] - st[i - 1]) / dense)
            pos += [st[i - 1] + (st[i] - st[i - 1]) * j / (k + 1) for j in range(1, k + 1)]
        pos.append(st[i])
    if wood:
        for x in pos:
            f.beam(wood, P(x, y0 + B, T / 2), P(x, y1 - B, T / 2), B * 0.9, T, n)
        for p, q in zip(pos[:-1], pos[1:]):
            m, w = (p + q) / 2, q - p
            if w < 0.35 or any(abs(m - o) < v for o, v in off):
                continue
            yr = y0 + h * 0.48
            z = rng.random()
            if struts and w > 0.75 and z < 0.42:
                about = 1 if rng.random() < 0.5 else -1
                e, g = (p, q) if about > 0 else (q, p)
                f.beam(wood, P(e, y0 + B, T / 2), P(g, y1 - B, T / 2), B * 0.8, T * 0.9, n)
            elif struts and w > 0.75 and z < 0.55:
                f.beam(wood, P(p, y0 + B, T / 2), P(q, y1 - B, T / 2), B * 0.7, T * 0.9, n)
                f.beam(wood, P(q, y0 + B, T / 2), P(p, y1 - B, T / 2), B * 0.7, T * 0.8, n)
            else:
                f.beam(wood, P(p, yr, T / 2), P(q, yr, T / 2), B * 0.8, T * 0.9, n)
    for m, w in off:
        if w == FB:
            opening(f, P, m, FY, FB, FH, n, shutter, wood or "beam")
        else:
            f.beam("door", P(m, y0, 0.03), P(m, y0 + 2.0, 0.03), TB * 1.7, 0.06, n)
            f.beam("beam", P(m - TB - 0.05, y0 + 2.08, 0.05), P(m + TB + 0.05, y0 + 2.08, 0.05), 0.17, 0.1, n)
            f.casing("rampart", P(m, y0 - 0.1, 0.4), (TB * 1.3, 0.12, 0.4), without="y")
    return P


def opening(f, P, m, y, b, h, n, shutter, wood):
    e = [P(m - b, y - h, 0.02), P(m + b, y - h, 0.02), P(m + b, y + h, 0.02), P(m - b, y + h, 0.02)]
    if np.cross(e[1] - e[0], e[2] - e[0]) @ n < 0:
        e = e[::-1]
    f.area("window", e, var=0.55 + 0.45 * f.rng.random())
    R, T = 0.08, 0.075
    f.beam(wood, P(m - b - R, y - h, T / 2), P(m + b + R, y - h, T / 2), R * 1.3, T * 1.5, n)
    f.beam(wood, P(m - b - R, y + h, T / 2), P(m + b + R, y + h, T / 2), R, T, n)
    f.beam(wood, P(m, y - h, 0.03), P(m, y + h, 0.03), 0.05, 0.04, n)
    f.beam(wood, P(m - b, y + h * 0.2, 0.03), P(m + b, y + h * 0.2, 0.03), 0.05, 0.04, n)
    if shutter:
        for s in (-1, 1):
            x = m + s * (b * 1.52 + 0.02)
            f.beam(shutter, P(x, y - h, 0.075), P(x, y + h, 0.075), b * 0.98, 0.04, n)


def roof(
    f, x0, x1, z0, z1, y, steep, mat="brick", over=(0.45, 0.35), first="x", gable="plaster_a", wood="beam", hip=0.0
):
    alt = f.pose
    if first == "z":
        f.spot(yaw=-90)
        x0, x1, z0, z1 = z0, z1, -x1, -x0
    m, half = (z0 + z1) / 2, (z1 - z0) / 2
    k = np.tan(np.radians(steep))
    top = y + half * k
    t, g = over
    D = 0.14
    w = hip * half
    for s in (-1, 1):
        shut, yu = m + s * (half + t), y - t * k * 0.55
        zk, yk = m + s * half * 0.82, y + half * 0.18 * k
        n = np.array([0, 1 / k, s])
        n = n / np.linalg.norm(n)
        run = [(shut, yu, x0 - g, x1 + g), (zk, yk, x0 - g, x1 + g), (m, top, x0 - g + w, x1 + g - w)]
        s0 = 0.0
        for (za, ya, a0, a1), (zb, yb, b0, b1) in zip(run[:-1], run[1:]):
            length = np.hypot(zb - za, yb - ya)
            e = [(a0, ya + D, za), (a1, ya + D, za), (b1, yb + D, zb), (b0, yb + D, zb)]
            uv = [(a0, s0), (a1, s0), (b1, s0 + length), (b0, s0 + length)]
            if s < 0:
                e, uv = e[::-1], uv[::-1]
            f.area(mat, e, uv, var=0.35 + 0.3 * f.rng.random())
            s0 += length
        e = [(x0 - g, yu, shut), (x1 + g, yu, shut), (x1 + g, yu + D, shut), (x0 - g, yu + D, shut)]
        f.area(mat, e if s > 0 else e[::-1], var=0.2, ao=0.8)
        e = [(x0 - g, yu, shut), (x0 - g, y, m + s * half), (x1 + g, y, m + s * half), (x1 + g, yu, shut)]
        f.area(wood, e if s > 0 else e[::-1], var=0.2, ao=0.6)
        if not hip:
            for x, r in ((x0 - g, -1), (x1 + g, 1)):
                for (za, ya, *_), (zb, yb, *_) in zip(run[:-1], run[1:]):
                    f.beam(wood, (x, ya + D * 0.2, za), (x, yb + D * 0.2, zb), 0.24, 0.06, (r, 0, 0), var=0.4)
    f.casing(mat, ((x0 + x1) / 2, top + D + 0.02, m), ((x1 - x0) / 2 + g - w, 0.07, 0.13), var=0.15, without="y")
    for x, r in ((x0, -1), (x1, 1)):
        if hip:
            e = [
                (x + r * g, y - t * k * 0.35, m - r * -(half + t * 0.8)),
                (x + r * g, y - t * k * 0.35, m + r * -(half + t * 0.8)),
                (x + r * (g - w), top + D, m),
            ]
            uv = [(-half, 0), (half, 0), (0, half * 1.4)]
            f.area(mat, e, uv, var=0.4)
            continue
        e = [(x, y, m + r * half), (x, y, m - r * half), (x, top, m)]
        f.area(gable, e)
        if wood:
            for q in (-0.62, -0.31, 0, 0.31, 0.62):
                h = (1 - abs(q)) * half * k
                if h > 0.4:
                    f.beam(
                        wood,
                        (x + r * 0.025, y, m + q * half),
                        (x + r * 0.025, y + h, m + q * half),
                        0.14,
                        0.05,
                        (r, 0, 0),
                    )
            q = 0.5
            f.beam(
                wood,
                (x + r * 0.03, y + half * k * q, m - half * (1 - q)),
                (x + r * 0.03, y + half * k * q, m + half * (1 - q)),
                0.15,
                0.06,
                (r, 0, 0),
            )
    f.pose = alt
    return top


def dormer(f, x, y, z, mat, plaster, wide=1.3, after=-1):
    b, h, t = wide / 2, 1.0, 1.7
    n = np.array([0, 0, after])
    e = [(x + b, y, z), (x - b, y, z), (x - b, y + h, z), (x + b, y + h, z)]
    f.area(plaster, e if after < 0 else e[::-1])
    P = lambda s, yy, o=0.0: np.array([x + s, yy, z]) + n * o
    opening(f, P, 0.0, y + h * 0.5, 0.3, 0.36, n, None, "beam")
    for s in (-1, 1):
        e = [(x + s * b, y, z), (x + s * b, y, z - after * t), (x + s * b, y + h, z - after * t), (x + s * b, y + h, z)]
        f.area(plaster, e if s * after > 0 else e[::-1])
        e = [
            (x + s * (b + 0.2), y + h - 0.1, z + after * 0.25),
            (x + s * (b + 0.2), y + h - 0.1, z - after * t),
            (x, y + h + b * 0.95, z - after * (t + 0.5)),
            (x, y + h + b * 0.95, z + after * 0.25),
        ]
        uv = [(0, 0), (t, 0), (t, b * 1.4), (0, b * 1.4)]
        f.area(mat, e if s * after > 0 else e[::-1], uv, var=0.45)
    e = [(x + b, y + h, z), (x - b, y + h, z), (x, y + h + b * 0.95, z)]
    f.area(plaster, e if after < 0 else e[::-1])


def chimney(f, x, z, bottom, upper, d=0.34):
    f.casing("rampart", (x, (bottom + upper) / 2, z), (d, (upper - bottom) / 2, d), without="y")
    f.casing("rampart", (x, upper + 0.06, z), (d + 0.08, 0.07, d + 0.08))
    f.casing("russ", (x, upper + 0.14, z), (d * 0.6, 0.02, d * 0.6), without="y")


def house(
    f,
    b,
    t,
    stock=2,
    gable=False,
    plaster="plaster_a",
    brick="brick",
    shutter="shutter_a",
    steep=50,
    before=0.32,
    bottom="plaster",
    seed=1,
    dormers=0,
    hip=0.0,
    fireplace=1,
):
    rng = np.random.default_rng(seed)
    X, Z = b / 2, t / 2
    behind = 0.0
    f.casing("rampart", (0, PLINTH / 2 - 0.7, 0), (X + 0.06, PLINTH / 2 + 0.7, Z + 0.06), without="y")
    y = PLINTH
    for k in range(stock):
        v = before * k
        z0, z1 = -Z - v + before * (stock - 1) * 0.5, Z - before * (stock - 1) * 0.5 + behind
        mat = plaster if bottom == "plaster" or k else bottom
        wood = None if k == 0 and bottom == "rampart" else "beam"
        n = max(int(b / 2.4), 1)
        places = [(i + 0.5) / n for i in range(n)]
        door = None
        if k == 0:
            door = places.pop(rng.integers(len(places))) if n > 1 else None
            if door is None:
                places, door = [], 0.5
        s = seed * 10 + k
        wall(f, (X, z0), (-X, z0), y, y + HIGH, (0, -1), mat, wood, places, door, shutter, seed=s)
        wall(
            f, (-X, z1), (X, z1), y, y + HIGH, (0, 1), mat, wood, places if k else places[:1], None, shutter, seed=s + 1
        )
        for r in (-1, 1):
            m = max(int(t / 3.2), 1)
            q = [(i + 0.5) / m for i in range(m) if rng.random() < 0.6]
            wall(f, (r * X, z0), (r * X, z1), y, y + HIGH, (r, 0), mat, wood, q, None, None, seed=s + 5 + r)
        if k:
            e = [(-X, y, z0), (X, y, z0), (X, y, z0 + before), (-X, y, z0 + before)]
            f.area("beam", e, ao=0.5, var=0.2)
            for i in range(int(b / 0.9) + 1):
                x = -X + 0.15 + i * (b - 0.3) / int(b / 0.9)
                f.casing("beam", (x, y - 0.09, z0 + 0.12), (0.075, 0.09, 0.2), without="Y")
        y += HIGH
    if gable:
        top = roof(f, -X, X, z0, z1, y, steep, brick, first="z", gable=plaster, hip=hip)
        for r in range(dormers):
            pass
    else:
        top = roof(f, -X, X, z0, z1, y, steep, brick, gable=plaster, hip=hip)
        for i in range(dormers):
            x = (i + 0.5) / dormers * b * 0.8 - b * 0.4
            dormer(f, x, y + 0.5, z0 + 0.5 / np.tan(np.radians(steep)) + 0.05, brick, plaster)
    if fireplace:
        x = rng.uniform(0.35, 0.6) * X * rng.choice([-1, 1])
        if gable:
            chimney(f, x, 0.2 * Z, y, y + (X - abs(x)) * np.tan(np.radians(steep)) + 1.3)
        else:
            chimney(f, x, 0.3 * Z, y, top + 0.7)
    return y, top
