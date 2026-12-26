import numpy as np
from shapes import moved, arc, rotate, rotation, cuboid, emit
from house import disc as board
from house import stab
from wagon import grid, pipe

WIDE, STOREY, SOIL = 12.0, 3.3, 4.2


def window(t, rng, x, y, w, h, light, rungs=True):
    e = "glass_frame"
    for s in (-1, 1):
        t.append(cuboid("glass_plaster", (x + s * (w / 2 + 0.02), y + h / 2, -0.12), (0.02, h / 2, 0.12)))
        t.append(cuboid(e, (x + s * (w / 2 - 0.035), y + h / 2, -0.14), (0.035, h / 2, 0.03), 0.006))
        t.append(cuboid("glass_stone", (x + s * (w / 2 + 0.09), y + h / 2, 0.015), (0.07, h / 2 + 0.05, 0.03), 0.006))
    t.append(cuboid("glass_stone", (x, y - 0.05, 0.05), (w / 2 + 0.2, 0.045, 0.11), 0.01))
    t.append(cuboid("glass_stone", (x, y + h + 0.09, 0.03), (w / 2 + 0.22, 0.09, 0.055), 0.01))
    for q in (0.035, h - 0.035):
        t.append(cuboid(e, (x, y + q, -0.14), (w / 2, 0.035, 0.03), 0.006))
    parts = [(-w / 4, w / 2), (w / 4, w / 2)] if rungs else [(0, w)]
    rows = [(0, h * 0.7), (h * 0.7, h)] if rungs else [(0, h)]
    if rungs:
        t.append(cuboid(e, (x, y + h / 2, -0.135), (0.032, h / 2, 0.032), 0.006))
        t.append(cuboid(e, (x, y + h * 0.7, -0.135), (w / 2, 0.028, 0.032), 0.006))
    for m, b in parts:
        for u, o in rows:
            k = [(x + m - b / 2, y + u, -0.15), (x + m + b / 2, y + u, -0.15), (x + m + b / 2, y + o, -0.15)]
            p = board(k + [(x + m - b / 2, y + o, -0.15)], (0, 0, 1), 0.5)
            p.mat = "glass_town"
            t.append(p)
    T, B, H = 3.0, w / 2 + 0.5, h + 0.75
    wall = "glass_chamber" if light else "glass_dark"
    u = y - 0.55
    for c, a in (
        ((x, u + H / 2, -0.25 - T), (B, H / 2, 0.02)),
        ((x - B, u + H / 2, -0.25 - T / 2), (0.02, H / 2, T / 2)),
        ((x + B, u + H / 2, -0.25 - T / 2), (0.02, H / 2, T / 2)),
        ((x, u, -0.25 - T / 2), (B, 0.02, T / 2)),
        ((x, u + H, -0.25 - T / 2), (B, 0.02, T / 2)),
    ):
        t.append(cuboid(wall, c, a))
    if not light:
        return
    t.append(cuboid("glass_wood", (x + rng.uniform(-0.4, 0.4), u + 0.9, -T), (0.5, 0.9, 0.2), 0.01))
    t.append(cuboid("glass_binding0", (x + rng.uniform(-0.5, 0.5), u + 1.75, -T - 0.19), (0.3, 0.22, 0.015), 0.005))
    lamp = (x + rng.uniform(-0.3, 0.3), u + H - 0.75, -0.25 - T * 0.5)
    shade = arc([(0.20, 0, 1), (0.13, 0.15), (0.03, 0.19, 1)], 5)
    t.append(moved(rotate(light, np.r_[shade, shade[::-1] * [0.96, 1]], 24), lamp))
    t.append(moved(rotate("glass_bulblight", arc([(0, -0.02), (0.05, 0.03), (0, 0.09)], 5), 12), lamp))
    t.append(cuboid("glass_rubber", (lamp[0], u + H - 0.28, lamp[2]), (0.004, 0.28, 0.004)))
    if rungs:
        for s in (-1, 1):
            q = np.linspace(0, 1, 26)
            reach = rng.uniform(0.20, 0.42) * w
            vx = x + s * (w / 2 + 0.05 - q * reach)
            vz = -0.30 + 0.035 * np.sin(q * reach / 0.035 + rng.uniform(0, 6))
            P = np.stack(
                [np.stack([vx, np.full(26, yy), vz * (1 + 0.03 * (yy - y))], 1) for yy in (y - 0.3, y + h + 0.05)]
            )
            for f in (P, P[::-1]):
                t.append(grid("glass_curtain", f + np.array([0, 0, 0.002 if f is P else 0]), 60))


def wall(t, holes, x0, x1, y0, y1, mat):
    xs = sorted({x0, x1} | {q for x, y, w, h in holes for q in (x - w / 2, x + w / 2)})
    ys = sorted({y0, y1} | {q for x, y, w, h in holes for q in (y, y + h) if y0 < q < y1})
    for a, b in zip(xs[:-1], xs[1:]):
        for c, d in zip(ys[:-1], ys[1:]):
            m = ((a + b) / 2, (c + d) / 2)
            if any(abs(m[0] - x) < w / 2 and y < m[1] < y + h for x, y, w, h in holes):
                continue
            t.append(cuboid(mat, (m[0], m[1], -0.12), ((b - a) / 2, (d - c) / 2, 0.12)))


def facade(number, seed, stock, mat, shop):
    r = np.random.default_rng(seed)
    t, lo = [], []
    n = 4 if number != 1 else 3
    xs = (np.arange(n) - (n - 1) / 2) * WIDE / n
    for g in range(stock):
        y = SOIL + g * STOREY + 0.75
        for x in xs:
            w, h = 1.25, 1.85
            lo.append((x, y, w, h))
            l = r.choice(["glass_shade0", "glass_shade1", ""], p=[0.3, 0.12, 0.58])
            window(t, r, x, y, w, h, l or None)
    if shop:
        for x, w in ((-3.6, 3.4), (3.6, 3.4)):
            lo.append((x, 0.7, w, 2.6))
            window(t, r, x, 0.7, w, 2.6, "glass_shade0", rungs=False)
    else:
        for x in (-4.0, 4.0):
            lo.append((x, 1.2, 1.4, 2.0))
            window(t, r, x, 1.2, 1.4, 2.0, "glass_shade1" if x > 0 else None)
    lo.append((0.0, 0.0, 1.5, 2.9))
    high = SOIL + stock * STOREY + 0.3
    wall(t, lo, -WIDE / 2, WIDE / 2, 0, high, mat)
    t.append(cuboid("glass_wood", (0, 1.1, -0.2), (0.72, 1.1, 0.03), 0.01))
    for s in (-1, 1):
        for y, h in ((0.5, 0.35), (1.5, 0.5)):
            t.append(cuboid("glass_wood", (s * 0.34, y, -0.165), (0.24, h, 0.012), 0.008))
    k = board([(-0.72, 2.25, -0.18), (0.72, 2.25, -0.18), (0.72, 2.85, -0.18), (-0.72, 2.85, -0.18)], (0, 0, 1))
    k.mat = "glass_town"
    t.append(k)
    t.append(cuboid("glass_chamber", (0, 2.55, -0.9), (0.9, 0.5, 0.02)))
    t.append(cuboid("glass_stone", (0, 0.06, 0.18), (1.0, 0.06, 0.34), 0.012))
    for y, h, d in ((0.3, 0.3, 0.05), (SOIL - 0.05, 0.10, 0.10), (high, 0.16, 0.26), (high - 0.25, 0.07, 0.14)):
        if y > 1:
            t.append(cuboid("glass_stone", (0, y, d / 2), (WIDE / 2, h, d / 2 + 0.02), 0.012))
    pipe_x = WIDE / 2 - 0.14
    t.append(
        pipe(
            "glass_lacquer", [(pipe_x, y, 0.09) for y in np.linspace(0.1, high - 0.3, 8)], 0.09, 0.09, 12, 2, (0, 0, 1)
        )
    )
    t.append(cuboid("glass_roof", (0, high + 0.9, -1.4), (WIDE / 2, 0.8, 1.2), 0.3))
    emit(f"facade{number}", t)


def lantern():
    m = [(0, y, 0) for y in np.linspace(0, 6.6, 12)]
    a = np.linspace(0, np.pi / 2, 12)[1:]
    m += [(0, 6.6 + 0.9 * np.sin(q), 1.5 * (1 - np.cos(q))) for q in a]
    d = np.r_[np.linspace(0.17, 0.11, 12), np.linspace(0.11, 0.075, 11)]
    t = [pipe("glass_mast", m, d, d, 16, 2, (1, 0, 0))]
    t.append(rotate("glass_mast", arc([(0.16, 0, 1), (0.16, 0.7), (0.12, 0.85), (0.08, 0.9)], 4), 24))
    k = arc([(0, 0.13), (0.10, 0.11), (0.17, 0.02), (0.17, 0, 1), (0.16, 0, 1), (0.09, 0.09), (0, 0.11)], 5)[::-1]
    s = np.diag([1.0, 1.0, 2.1])
    for p in (
        rotate("glass_mast", k, 40),
        rotate(
            "glass_lampglass",
            arc([(0, -0.085), (0.10, -0.065), (0.158, 0, 1), (0.150, 0, 1), (0.095, -0.058), (0, -0.077)], 6),
            40,
        ),
    ):
        q = moved(p, (0, 7.46, 1.85), s)
        t.append(q)
    b = rotate("glass_natrium", arc([(0, -0.10), (0.028, -0.07), (0.028, 0.07), (0, 0.10)], 5), 16)
    t.append(moved(b, (0, 7.47, 1.85), rotation(x=90)))
    emit("lantern", t)


def lane():
    L = 20.0
    x = np.r_[np.linspace(-3.6, 3.6, 25)]
    y = 0.075 * (1 - (x / 3.6) ** 2)
    z = np.array([L / 2, -L / 2])
    P = np.stack([np.stack([x, y, np.full_like(x, q)], 1) for q in z])
    t = [grid("glass_asphalt", P[::-1], uv=np.stack(np.meshgrid(x, z[::-1]), -1))]
    for s in (-1, 1):
        t.append(cuboid("glass_paving", (s * 3.75, -0.05, 0), (0.15, 0.055, L / 2), 0.005))
        for k in range(20):
            c = (s * 3.98, 0.03, -L / 2 + 0.5 + k)
            t.append(cuboid("glass_stone", c, (0.085, 0.11, 0.494), 0.014))
        t.append(cuboid("glass_pavement", (s * 5.55, 0.02, 0), (1.49, 0.11, L / 2)))
    for k in range(4):
        t.append(cuboid("glass_stroke", (0, 0.0765, -L / 2 + 2.5 + 5 * k), (0.06, 0.002, 1.25)))
    emit("street", t)


def every():
    import wagon

    wagon.disc()
    wagon.cabin()
    wagon.steeringwheel()
    wagon.wiper()
    wagon.stern()
    facade(0, 3, 3, "glass_plaster", True)
    facade(1, 8, 4, "glass_brick", False)
    facade(2, 21, 3, "glass_plaster2", True)
    lantern()
    lane()
