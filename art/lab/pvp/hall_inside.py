import numpy as np

from block import Build, turn_y
from hall_plan import AXES, EAVES, ZR


def gallery(b):
    y, z0, z1, xe = 3.6, ZR + 0.05, -9.7, 10.4
    b.firm("metal", (-xe, y - 0.12, z0), (xe, y, z1))
    b.casing("pvp_grid", (-xe, y - 0.035, z0), (xe, y, z1), 0.004)
    for z in (z0 + 0.25, (z0 + z1) / 2, z1 - 0.08):
        b.girder("pvp_steel", (-xe, y - 0.15, z), (xe, y - 0.15, z), 0.12, 0.22, 0.012)
    for x in np.arange(-xe + 0.1, xe, 1.3):
        b.beam("pvp_steel", (x, y - 0.09, z0), (x, y - 0.09, z1), 0.06, 0.10, 0.003)
    for x in (-10.25, -5.5, 0, 5.5, 10.25):
        b.girder("pvp_steel", (x, 0, z1 - 0.12), (x, y - 0.2, z1 - 0.12), 0.18, 0.18, 0.014, (1, 0, 0))
        b.casing("pvp_steel", (x - 0.17, 0, z1 - 0.29), (x + 0.17, 0.02, z1 + 0.05), 0.003)
        b.firm("metal", (x - 0.1, 0, z1 - 0.22), (x + 0.1, y, z1 - 0.02))
        for m in (-1, 1):
            if abs(x + m * 0.8) < xe:
                b.beam("pvp_steel", (x, y - 1.0, z1 - 0.12), (x + m * 0.8, y - 0.26, z1 - 0.12), 0.06, 0.06, 0.003)

    def railing(p, q, boards=()):
        p, q = np.asarray(p, float), np.asarray(q, float)
        l = np.linalg.norm(q - p)
        k = max(2, int(np.ceil(l / 1.3)) + 1)
        for t in np.linspace(0, 1, k):
            f = p + (q - p) * t
            b.beam("pvp_railing", f, f + [0, 1.08, 0], 0.045, 0.045, 0.004)
        for h in (1.08, 0.72, 0.38):
            b.pipe("pvp_railing", [p + [0, h, 0], q + [0, h, 0]], 0.021 if h > 1 else 0.014, 8)
        b.beam("pvp_railing", p + [0, 0.07, 0], q + [0, 0.07, 0], 0.006, 0.13, 0.001)

    railing((-xe, y, z1 + 0.0), (xe, y, z1 + 0.0))
    b.firm("metal", (-xe, y, z1 - 0.03), (xe, y + 0.12, z1 + 0.03))
    b.firm("metal", (-xe, y + 1.03, z1 - 0.03), (xe, y + 1.10, z1 + 0.03))
    for m in (-1, 1):
        for x0, x1 in ((2.4, 5.2), (7.4, 9.4)):
            b.both("pvp_metal", "metal", (m * x0, y + 0.10, z1 - 0.045), (m * x1, y + 1.0, z1 - 0.030), 0.003)
        railing((m * xe, y, -10.9), (m * xe, y, z1))
        b.firm("metal", (m * xe - 0.03, y, -10.9), (m * xe + 0.03, y + 1.1, z1))
        n, x0, x1, za, zb = 18, 10.4, 15.6, -12.5, -11.0
        for i in range(n):
            h = y * (i + 1) / (n + 0)
            xa = x1 - (x1 - x0) * i / n
            xb = xa - (x1 - x0) / n - 0.03
            b.casing("pvp_grid", (m * xb, h - 0.04, za), (m * xa, h, zb), 0.004)
            b.casing(
                "pvp_yellow", (m * (xa - 0.04), h - 0.042, za + 0.01), (m * (xa + 0.003), h + 0.002, zb - 0.01), 0.002
            )
            b.firm("metal", (m * xb, h - 0.2, za), (m * xa, h, zb))
        for z in (za, zb):
            b.beam("pvp_steel", (m * (x1 + 0.1), 0.02, z), (m * x0, y - 0.05, z), 0.014, 0.26, 0.003)
        for z in (zb,):
            for i in range(0, n + 1, 4):
                xa, h = x1 - (x1 - x0) * i / n, y * i / n
                b.beam("pvp_railing", (m * xa, h, z), (m * xa, h + 1.1, z), 0.04, 0.04, 0.004)
            for h in (1.1, 0.6):
                b.pipe("pvp_railing", [(m * x1, h, z), (m * x0, y + h, z)], 0.02, 8)


def pipes(b):
    r = np.random.default_rng(3)
    for y, wheel, st in ((3.05, 0.055, "pvp_pipe"), (2.85, 0.035, "pvp_pipe"), (2.72, 0.022, "pvp_steel")):
        p = [(x, y + 0.01 * np.sin(x), ZR + 0.42) for x in np.arange(-16.8, 16.9, 1.2)]
        b.pipe(st, p, wheel, 14)
    for x in (-13.6, -3.1, 4.4, 14.2):
        b.pipe("pvp_pipe", [(x, 0.0, ZR + 0.2), (x, 2.0, ZR + 0.2), (x, 4.8, ZR + 0.2), (x, 8.5, ZR + 0.2)], 0.06, 14)
        for y in (0.9, 2.3, 4.2, 6.4):
            b.casing("pvp_steel", (x - 0.09, y, ZR), (x + 0.09, y + 0.05, ZR + 0.28), 0.006)
    for k in range(9):
        x0, x1 = sorted(r.choice(AXES, 2, replace=False))
        z = -11 + 18 * r.random()
        t = np.linspace(0, 1, 24)
        h = 0.3 + 0.8 * r.random()
        p = np.stack([x0 + (x1 - x0) * t, EAVES - 0.1 - h * 4 * t * (1 - t), z + 0.4 * np.sin(t * 5)], 1)
        b.pipe("pvp_cable", p, 0.012, 6)
    for x in (-8.3, 2.7, 8.3):
        p = [(x, EAVES - 0.1 - s, -1.8 + 0.1 * np.sin(s * 3)) for s in np.linspace(0, 2.6, 12)]
        b.pipe("pvp_cable", p, 0.01, 6)


def container(name, colour):
    b = Build()
    L, B, H = 3.03, 1.22, 2.59
    for x in (-1, 1):
        for z in (-1, 1):
            b.casing(colour, (x * (L - 0.09), 0.0, z * (B - 0.09)), (x * L, H, z * B), 0.012)
            for y in (0, H - 0.12):
                b.casing(
                    "pvp_steel",
                    (x * (L - 0.17), y, z * (B - 0.165)),
                    (x * (L + 0.004), y + 0.12, z * (B + 0.004)),
                    0.01,
                )
        b.casing(colour, (x * (L - 0.08), H - 0.12, -B), (x * L, H, B), 0.01)
        b.casing(colour, (x * (L - 0.08), 0, -B), (x * L, 0.10, B), 0.01)
    for z in (-1, 1):
        b.casing(colour, (-L, H - 0.07, z * (B - 0.06)), (L, H, z * B), 0.008)
        b.casing(colour, (-L, 0, z * (B - 0.05)), (L, 0.16, z * B), 0.008)
        n = 22
        for i in range(n):
            xa = -L + 0.09 + (2 * L - 0.18) * i / n
            w = (2 * L - 0.18) / n
            a = z * (B - 0.035)
            c = z * (B - 0.070)
            f = [(xa, a), (xa + 0.40 * w, a), (xa + 0.5 * w, c), (xa + 0.9 * w, c), (xa + w, a)]
            for (x0, z0), (x1, z1) in zip(f[:-1], f[1:]):
                n1 = np.array([-(z1 - z0), 0, x1 - x0])
                n1 = n1 / np.linalg.norm(n1) * np.sign(z)
                P = np.array([[x0, 0.15, z0], [x1, 0.15, z1], [x1, H - 0.06, z1], [x0, H - 0.06, z0]])
                q = np.array([[0, 1, 2], [0, 2, 3]])
                if np.cross(P[1] - P[0], P[2] - P[0]) @ n1 < 0:
                    q = q[:, ::-1]
                b.mesh(colour, P, np.tile(n1, (4, 1)), q)
                b.mesh(colour, P - n1 * 0.002, np.tile(-n1, (4, 1)), q[:, ::-1])
        b.firm("metal", (-L, 0, z * (B - 0.07)), (L, H, z * B))
    b.grid("pvp_floorboards", (-L + 0.05, 0.13, B - 0.05), (2 * L - 0.1, 0, 0), (0, 0, -2 * B + 0.1), (0, 1, 0), 0.4)
    b.grid(colour, (-L, H - 0.02, B), (2 * L, 0, 0), (0, 0, -2 * B), (0, 1, 0), 0.5)
    b.grid(colour, (-L, H - 0.06, -B), (2 * L, 0, 0), (0, 0, 2 * B), (0, -1, 0), 0.5)
    b.firm("wood", (-L, 0, -B), (L, 0.13, B))
    b.firm("metal", (-L, H - 0.08, -B), (L, H, B))
    for x in (-1, 1):
        for z, w in ((-1, 8), (1, 14)):
            R = turn_y(x * z * w)
            about = np.array([x * L, 0, z * B])
            b.casing(colour, (x * (L - 1.18), 0.12, z * (B + 0.02)), (x * L, H - 0.1, z * (B + 0.07)), 0.01, R, about)
            for k in (0.25, 0.75):
                xs = x * (L - 1.18 * k)
                b.casing(
                    "pvp_steel",
                    (xs - 0.015, 0.1, z * (B + 0.07)),
                    (xs + 0.015, H - 0.08, z * (B + 0.10)),
                    0.006,
                    R,
                    about,
                )
                b.casing(
                    "pvp_steel", (xs - 0.05, 1.0, z * (B + 0.09)), (xs + 0.12, 1.05, z * (B + 0.115)), 0.004, R, about
                )
            b.firm("metal", (x * (L - 1.18), 0.12, z * (B + 0.02)), (x * L, H - 0.1, z * (B + 0.08)), R, about)
    b.emit(name)
    return b
