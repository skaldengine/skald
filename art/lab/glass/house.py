import os

import numpy as np
from shapes import TARGET, moved, arc, rotate, rotation, cuboid, emit, frugal
from skraw import Part

B, L, PLINTH, WALL, FIRST = 2.6, 4.2, 0.62, 2.25, 3.75
FIELD = 0.70
rng = np.random.default_rng(41)


def stab(mat, a, b, wide, deep, upper=(0, 1, 0), bevel=0.004):
    a, b, o = (np.asarray(v, float) for v in (a, b, upper))
    z = b - a
    l = np.linalg.norm(z)
    z /= l
    x = np.cross(o, z)
    x /= np.linalg.norm(x)
    y = np.cross(z, x)
    return moved(cuboid(mat, (0, 0, 0), (wide / 2, deep / 2, l / 2), bevel), (a + b) / 2, np.stack([x, y, z], 1))


def disc(corners, outside, skewed=0.4):
    p = np.asarray(corners, float)
    n = np.cross(p[1] - p[0], p[2] - p[0])
    n /= np.linalg.norm(n)
    if n @ np.asarray(outside, float) < 0:
        p, n = p[::-1], -n
    m, u = p.mean(0), p[1] - p[0]
    u = u / np.linalg.norm(u)
    v = np.cross(n, u)
    k = np.radians(rng.normal(0, skewed, 2))
    p = p + n * ((p - m) @ u * k[0] + (p - m) @ v * k[1])[:, None]
    n = np.cross(p[1] - p[0], p[2] - p[0])
    n /= np.linalg.norm(n)
    uv = np.stack([(p - m) @ u, (p - m) @ v], 1) + rng.uniform(0, 9, 2)
    return Part("glass_house", p, np.repeat(n[None], 4, 0), np.array([[0, 1, 2], [0, 2, 3]]), uv=uv)


def house():
    t, e = [], "glass_frame"
    zs = np.linspace(-L, L, 13)
    roof = np.array([B, FIRST - WALL, 0]) / np.hypot(B, FIRST - WALL)
    for s in (-1, 1):
        outside, upper = np.array([s, 0, 0]), np.array([s * roof[1], roof[0], 0])
        onto = np.array([-s * roof[0], roof[1], 0])
        t.append(cuboid("glass_brick", (s * B, PLINTH / 2 - 0.1, 0), (0.12, PLINTH / 2 + 0.1, L + 0.12), 0.006))
        t.append(cuboid("glass_stone", (s * B, PLINTH + 0.025, 0), (0.155, 0.028, L + 0.155), 0.008))
        for y, h in ((PLINTH + 0.08, 0.05), (1.45, 0.03), (WALL, 0.07)):
            t.append(stab(e, (s * B, y, -L), (s * B, y, L), 0.045, h))
        t.append(stab(e, (s * (B + 0.05), WALL + 0.03, -L - 0.1), (s * (B + 0.05), WALL + 0.03, L + 0.1), 0.11, 0.07))
        for i, z in enumerate(zs):
            d = 0.055 if i % 3 == 0 else 0.028
            t.append(stab(e, (s * B, PLINTH, z), (s * B, WALL, z), d, d + 0.02, outside))
            a, b = np.array([s * B, WALL, z]), np.array([0, FIRST, z])
            t.append(stab(e, a, b, d, d + 0.02, upper))
        for i in range(12):
            z0, z1 = zs[i] + 0.012, zs[i + 1] - 0.012
            x = s * (B + 0.012)
            for y0, y1 in ((PLINTH + 0.1, 1.44), (1.46, WALL - 0.03)):
                if (s, i, y0 > 1) != (1, 8, True):
                    t.append(disc([(x, y0, z0), (x, y0, z1), (x, y1, z1), (x, y1, z0)], outside))
            l = np.hypot(B, FIRST - WALL)
            a = np.array([s * B, WALL, 0]) + upper * 0.02
            for k in range(3):
                u, v = l * k / 3 - 0.02, l * (k + 1) / 3 + 0.02
                p, q = a + onto * u + upper * 0.007, a + onto * v
                t.append(disc([p + [0, 0, z0], p + [0, 0, z1], q + [0, 0, z1], q + [0, 0, z0]], upper, 0.15))
    t.append(stab(e, (0, FIRST + 0.03, -L - 0.1), (0, FIRST + 0.03, L + 0.1), 0.10, 0.09))
    for s in (-1, 1):
        z, n = s * L, np.array([0, 0, s])
        xs = np.linspace(-B, B, 9)
        roof_y = lambda x: WALL + (FIRST - WALL) * (1 - abs(x) / B)
        door = 0.66 if s > 0 else 0
        for a, b in ((-B, -door), (door, B)) if door else ((-B, B),):
            m, h = (a + b) / 2, (b - a) / 2
            t.append(cuboid("glass_brick", (m, PLINTH / 2 - 0.1, z), (h, PLINTH / 2 + 0.1, 0.12), 0.006))
            t.append(cuboid("glass_stone", (m, PLINTH + 0.025, z), (h, 0.028, 0.155), 0.008))
            t.append(stab(e, (a, PLINTH + 0.08, z), (b, PLINTH + 0.08, z), 0.045, 0.05))
        t.append(stab(e, (-B, WALL, z), (B, WALL, z), 0.05, 0.07))
        for x in xs:
            bottom = WALL if door and abs(x) < door - 0.01 else PLINTH
            t.append(stab(e, (x, bottom, z), (x, roof_y(x) - 0.01, z), 0.035, 0.05, n))
        for x in (-door, door) if door else ():
            t.append(stab(e, (x, -0.02, z), (x, WALL, z), 0.07, 0.08, n))
        zz = z + s * 0.012
        for x0, x1 in zip(xs[:-1] + 0.014, xs[1:] - 0.014):
            if not (door and abs(x0 + x1) / 2 < door):
                t.append(disc([(x0, PLINTH + 0.1, zz), (x1, PLINTH + 0.1, zz), (x1, 1.45, zz), (x0, 1.45, zz)], n))
                t.append(disc([(x0, 1.46, zz), (x1, 1.46, zz), (x1, WALL - 0.03, zz), (x0, WALL - 0.03, zz)], n))
            y0, y1 = roof_y(x0) - 0.03, roof_y(x1) - 0.03
            t.append(disc([(x0, WALL + 0.03, zz), (x1, WALL + 0.03, zz), (x1, y1, zz), (x0, y0, zz)], n))
    emit("house", t)
    w, h, f = 1.26, 2.14, []
    for a, b in (((0, 0, 0), (0, h, 0)), ((w, 0, 0), (w, h, 0))):
        f.append(stab(e, a, b, 0.06, 0.045, (0, 0, 1)))
    for y in (0.03, 0.72, 1.45, h - 0.03):
        f.append(stab(e, (0, y, 0), (w, y, 0), 0.045, 0.06))
    f.append(cuboid(e, (w / 2, 0.38, 0), (w / 2 - 0.02, 0.33, 0.009), 0.002))
    f.append(stab(e, (w / 2, 0.72, 0), (w / 2, h, 0), 0.026, 0.035, (0, 0, 1)))
    for x0, x1 in ((0.03, w / 2 - 0.014), (w / 2 + 0.014, w - 0.03)):
        for y0, y1 in ((0.75, 1.43), (1.47, h - 0.05)):
            f.append(disc([(x0, y0, 0), (x1, y0, 0), (x1, y1, 0), (x0, y1, 0)], (0, 0, 1)))
    emit("frontdoor", f)


def indoors():
    p = [cuboid("glass_earth", (0, -0.10, 0), (26, 0.095, 26))]
    for i, z in enumerate(np.arange(-L + 0.2, L, 0.52)):
        for j, x in enumerate((-0.52, 0.0, 0.52)):
            q = cuboid("glass_stone", (0, 0, 0), (0.25, 0.03, 0.25), 0.012)
            d = rotation(rng.normal(0, 0.5), rng.normal(0, 1.2), rng.normal(0, 0.5))
            p.append(moved(q, (x, 0.012 + rng.normal(0, 0.003), z), d))
    emit("housefloor", p)
    t = []
    for i in range(7):
        t.append(cuboid("glass_wood", (-0.36 + i * 0.12, 0.80, 0), (0.054, 0.016, 1.9), 0.004))
    for z in (-1.75, 0, 1.75):
        t.append(cuboid("glass_wood", (0, 0.752, z), (0.42, 0.034, 0.03), 0.004))
        for x in (-0.36, 0.36):
            t.append(cuboid("glass_wood", (x, 0.36, z), (0.032, 0.36, 0.032), 0.005))
    emit("plantingtable", t)
    for k, (r, h) in enumerate(((0.09, 0.16), (0.14, 0.23))):
        a = [(0, 0.001, 1), (r * 0.68, 0, 1), (r * 0.92, h * 0.78, 1), (r * 1.02, h * 0.79, 1), (r * 1.06, h, 1)]
        a += [(r * 0.95, h, 1), (r * 0.88, h * 0.80, 1), (0, h * 0.84)]
        prof = arc(a, 3)
        pot = rotate("glass_clay", frugal(prof[: 3 * 6 + 1]), 40)
        emit(f"pot{k}", [pot, rotate("glass_earth", prof[3 * 6 :], 40)])


def headlight():
    R = 0.105
    bowl = arc([(0, -0.115), (0.045, -0.105), (0.085, -0.062), (0.104, -0.012), (0.106, 0.012, 1)], 8)
    x = np.linspace(0.013, R - 0.004, 24)
    mirror = np.stack([x, -0.082 + x * x / (4 * 0.034)], 1)
    q = np.linspace(-np.pi / 2, np.pi * 1.5, 25)
    ring = np.stack([R + 0.004 + 0.009 * np.cos(q), 0.016 + 0.012 * np.sin(q)], 1)
    bulb = arc([(0.0085, -0.080), (0.010, -0.072), (0.0135, -0.052), (0.010, -0.038), (0, -0.034)], 6)
    socket = arc([(0, -0.088, 1), (0.012, -0.088, 1), (0.012, -0.074, 1), (0, -0.074, 1)], 2)
    glut = arc([(0, -0.056), (0.0016, -0.055), (0.0016, -0.051), (0, -0.050)], 3)
    pommel = [(0, -0.17, 1), (0.045, -0.17, 1), (0.04, -0.16), (0.012, -0.145), (0.011, -0.095), (0, -0.09)]
    turn = rotation(x=-90)
    parts = [
        rotate("glass_lacquer", frugal(np.r_[bowl, [[0.100, 0.012]], bowl[::-1] * [0.955, 0.955]]), 72),
        rotate("glass_chrome", np.r_[mirror[::-1] - [0, 0.0], mirror + [0.001, -0.0012]][::-1], 72),
        rotate("glass_chrome", ring, 72),
        rotate("glass_bulb", bulb, 32),
        rotate("glass_brass", socket, 24),
        rotate("glass_thread", glut, 12),
        diffuseglass(R),
        moved(rotate("glass_lacquer", arc(pommel, 5), 32), turn=rotation(x=90)),
    ]
    emit("headlight", [moved(t, turn=turn) for t in parts])


def diffuseglass(R):
    nr, nw = 40, 180
    r, w = np.linspace(0, R, nr + 1), np.linspace(0, 2 * np.pi, nw, endpoint=False)
    rr, ww = np.meshgrid(r, w, indexing="ij")
    x, z = rr * np.cos(ww), rr * np.sin(ww)
    dome = 0.016 + 0.020 * (1 - (rr / R) ** 2)
    rand = np.clip((R - rr) / 0.008, 0, 1)
    inside = dome - 0.004 - 0.0016 * (0.5 + 0.5 * np.cos(x / 0.011 * 2 * np.pi)) * rand
    from shapes import edges

    upper, bottom = np.stack([x, dome, z], -1).reshape(-1, 3), np.stack([x, inside, z], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(nr), np.arange(nw), indexing="ij")
    a, b = (i * nw + j).ravel(), (i * nw + (j + 1) % nw).ravel()
    c, d = a + nw, b + nw
    f = np.r_[np.stack([a, d, c], 1), np.stack([a, b, d], 1)]
    n = len(upper)
    e = nr * nw + np.arange(nw)
    g = nr * nw + (np.arange(nw) + 1) % nw
    f = np.r_[f, f[:, ::-1] + n, np.stack([e, g, g + n], 1), np.stack([e, g + n, e + n], 1)]
    p = np.r_[upper, bottom]
    v = p[f]
    f = f[np.linalg.norm(np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0]), axis=1) > 1e-12]
    v = p[f]
    if (np.cross(v[:, 0], v[:, 1]) * v[:, 2]).sum() < 0:
        f = f[:, ::-1]
    return edges("glass_diffuseglass", p, f, 40)


def plants():
    import json
    import struct

    sorts = {"fern0": "fern_02_b", "fern1": "fern_02_c", "herb": "celandine_01_c"}
    sorts |= {f"grass{k}": f"grass_medium_01_mid_{m}" for k, m in enumerate("abc")}
    for new, alt in sorts.items():
        b = open(os.path.join(TARGET, "models", f"geometry_{alt}.skraw"), "rb").read()
        n = struct.unpack("<I", b[4:8])[0]
        h = json.loads(b[8 : 8 + n])
        h["materials"] = ["glass_" + new.rstrip("012") if len(h["materials"]) == 1 else m for m in h["materials"]]
        k = json.dumps(h).encode()
        k += b" " * (-len(k) % 4)
        with open(os.path.join(TARGET, "models", f"glass_{new}.skraw"), "wb") as f:
            f.write(b[:4] + struct.pack("<I", len(k)) + k + b[8 + n :])


def every():
    house()
    indoors()
    headlight()
    plants()
