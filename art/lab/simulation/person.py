import numpy as np
import clothes

FRONT = (35, 145)


def hose(f, mat, points, radii, sides=8, across=None, shut=(True, True), arc=(0, 360), folds=None, **kw):
    p = np.asarray(points, float)
    r = np.array([(q, q) if np.isscalar(q) else q for q in radii], float)
    across = np.array([1.0, 0, 0] if across is None else across)
    w = np.radians(np.linspace(*arc, sides + 1))
    wave = np.ones_like(w)
    if folds:
        sides = max(sides, round(4 * folds[0] * (arc[1] - arc[0]) / 360))
        w = np.radians(np.linspace(*arc, sides + 1))
        wave = np.abs(np.cos(folds[0] * w / 2)) * (0.8 + 0.2 * np.sin(3 * w + 1))
    depth = np.zeros(len(p)) if folds is None else np.asarray(folds[1], float)
    pos, n = [], len(p)
    for i in range(n):
        t = p[min(i + 1, n - 1)] - p[max(i - 1, 0)]
        t = t / max(np.linalg.norm(t), 1e-9)
        b = across - t * (across @ t)
        b = b / max(np.linalg.norm(b), 1e-9)
        c = np.cross(t, b)
        a = 1 + depth[i] * (wave - 0.65)
        pos.append(p[i] + np.outer(np.cos(w) * r[i, 0] * a, b) + np.outer(np.sin(w) * r[i, 1] * a, c))
    pos = np.array(pos)
    du = np.roll(pos[:, :-1], -1, 1) - np.roll(pos[:, :-1], 1, 1)
    du = np.concatenate([du, du[:, :1]], 1)
    if arc != (0, 360):
        du = np.gradient(pos, axis=1)
    dv = np.gradient(pos, axis=0) if n > 1 else pos
    nr = np.cross(du, dv)
    nr /= np.linalg.norm(nr, axis=2, keepdims=True).clip(1e-9)
    k = sides + 1
    tri = [
        q
        for i in range(n - 1)
        for j in range(sides)
        for q in ([i * k + j, i * k + j + 1, (i + 1) * k + j + 1], [i * k + j, (i + 1) * k + j + 1, (i + 1) * k + j])
    ]
    kw.setdefault("var", 0.5)
    f.mesh(mat, pos, nr, tri, ao=(1 - np.outer(np.minimum(depth * 5, 0.6), 1 - wave)).ravel(), **kw)
    for i, on in ((0, shut[0]), (n - 1, shut[1])):
        if on:
            e = pos[i][:-1]
            f.area(mat, e[::-1] if i == 0 else e, **kw)


def turn_x(v, degree):
    a = np.radians(degree)
    x, y, z = v
    return np.array([x, y * np.cos(a) - z * np.sin(a), y * np.sin(a) + z * np.cos(a)])


STEPS = 8
STAND = 4


class Pose:
    def __init__(s, phase=None, carries=False, stands=0.0):
        walks = phase is not None
        w = 2 * np.pi * (phase or 0)
        s.cradle = 0.018 * np.sin(w) if walks else 0.03 * np.sin(2 * np.pi * stands)
        s.leg, s.arm = [], []
        slope = 4 if walks else 1
        deepest = []
        for k, side in enumerate((-1, 1)):
            a = w + np.pi * k
            thigh = 25 * np.sin(a) + 3 if walks else (3 if k else -2)
            knee = 6 + 52 * max(np.sin(a + 0.95), 0) ** 1.5 if walks else 5
            foot = 12 * np.sin(a) + (18 * max(-np.sin(a - 0.5), 0) if walks else 0)
            hip = np.array([side * 0.095, 0.0, 0.0])
            kn = hip + turn_x((0, -0.43, 0), thigh)
            kno = kn + turn_x((0, -0.42, 0), thigh - knee)
            ze = kno + turn_x((0, -0.055, -0.15), thigh - knee * 0.9 + foot * 0.4 - (0 if walks else 0))
            ha = kno + turn_x((0, -0.06, 0.05), thigh - knee * 0.9)
            s.leg.append((hip, kn, kno, ze, ha))
            deepest += [ze[1], ha[1]]
        high = -min(deepest) + 0.02
        s.hip = np.array([s.cradle, high, 0])
        s.leg = [tuple(q + s.hip for q in b) for b in s.leg]
        L = lambda x, y, z=0.0: s.hip + turn_x((x, y, z), slope)
        s.waist, s.chest, s.neck, s.head = L(0, 0.17), L(0, 0.42), L(0, 0.57), L(0, 0.71, -0.03)
        turn = 9 * np.sin(w) if walks else 4 * np.sin(2 * np.pi * stands + 1)
        for k, side in enumerate((-1, 1)):
            a = w + np.pi * k
            swing = -24 * np.sin(a) if walks else (-4 + 6 * np.sin(2 * np.pi * stands + k))
            bend = 18 + 14 * max(-np.sin(a), 0) if walks else 14 + 8 * k
            if carries:
                swing, bend = 22, 78
            sch = L(side * 0.2, 0.5) + np.array([0, 0, side * np.sin(np.radians(turn)) * 0.2])
            el = sch + turn_x((side * 0.055, -0.29, 0), swing)
            ha = el + turn_x((-side * (0.02 if not carries else 0.05), -0.25, 0), swing + bend)
            s.arm.append((sch, el, ha))


def figure(f, p, art, colour, second, hut, carries=False, extra=(), build=(1.0, 1.0)):
    h = p.hip
    thick = lambda wheel: [(a * build[0], b * build[1]) for a, b in wheel]
    for b in p.leg:
        hu, kn, kno, ze, ha = b
        if art != "woman":
            hose(f, second, [hu, (hu + kn) / 2, kn, (kn + kno) / 2, kno], [0.085, 0.078, 0.058, 0.055, 0.042], 7)
        hose(f, "leather", [kno + [0, 0.1, 0], kno, (kno + ha) / 2 + [0, 0.0, 0]], [0.055, 0.05, 0.05], 6)
        m = (ha + ze) / 2
        hose(
            f,
            "leather",
            [ha + [0, 0.03, 0.02], m + [0, 0.03, 0], ze + [0, 0.02, 0]],
            [(0.042, 0.04), (0.048, 0.042), (0.04, 0.025)],
            6,
        )
    filled = 1.06 if art == "woman" else 1.0
    hose(
        f,
        colour,
        [h - [0, 0.06, 0], h + [0, 0.05, 0], p.waist, p.chest, p.chest * 0.35 + p.neck * 0.65, p.neck],
        thick([(0.155, 0.115), (0.16, 0.12), (0.135 * filled, 0.105), (0.175, 0.125), (0.15, 0.1), (0.055, 0.055)]),
        folds=(6, [0, 0, 0.05, 0.02, 0, 0]),
    )
    hose(f, "linen", [p.neck - [0, 0.025, 0], p.neck + [0, 0.02, 0.004]], [0.068, 0.06], 9, shut=(False, True))
    knee = [b[1] for b in p.leg]
    foot = [b[2] for b in p.leg]
    if art == "woman":
        mk, mf = (knee[0] + knee[1]) / 2, (foot[0] + foot[1]) / 2
        wk, wf = abs(knee[0][2] - knee[1][2]) / 2, abs(foot[0][2] - foot[1][2]) / 2
        bottom = np.array([mf[0], 0.1, mf[2] * 0.45])
        row = [p.waist, h, mk * 0.5 + h * 0.5, mk, bottom]
        wheel = [
            (0.14, 0.108),
            (0.185, 0.15),
            (0.205, 0.18 + wk * 0.4),
            (0.23, 0.2 + wk * 0.8),
            (0.27, 0.23 + wf * 0.75),
        ]
        wheel = thick(wheel)
        hem = [bottom - [0, 0.004, 0]] + row[::-1]
        inside = [tuple(0.93 * q for q in wheel[-1])] + wheel[::-1]
        hose(f, colour, hem, inside, shut=(False, False), var=0.45, folds=(9, [0.13, 0.13, 0.12, 0.09, 0.05, 0.015]))
        far = [(r[0] + 0.014, r[1] + 0.014) for r in wheel]
        if "apron" in extra:
            hose(
                f,
                second,
                row[3::-1],
                far[3::-1],
                shut=(False, False),
                arc=FRONT,
                var=0.6,
                folds=(10, [0.05, 0.05, 0.04, 0.015]),
            )
            clothes.band(f, second, p.waist - [0, 0.01, 0], far[0], 0.022)
    else:
        mk = (knee[0] + knee[1]) / 2
        wk = abs(knee[0][2] - knee[1][2]) / 2
        bottom = h * 0.35 + mk * 0.65
        long = thick([(0.21, 0.19 + wk * 0.65), (0.183, 0.158 + wk * 0.2), (0.144, 0.114)])
        hose(
            f,
            colour,
            [bottom - [0, 0.004, 0], bottom, h - [0, 0.05, 0], p.waist],
            [tuple(0.92 * q for q in long[0])] + long,
            shut=(False, False),
            folds=(8, [0.13, 0.13, 0.09, 0.02]),
        )
        clothes.belt(f, p, thick([(0.156, 0.126)])[0], "bag" in extra)
    for sch, el, ha in p.arm:
        hose(
            f,
            colour,
            [
                sch + (p.neck - sch) * 0.25,
                sch,
                (sch + el) / 2,
                el * 0.85 + sch * 0.15,
                el,
                el * 0.8 + ha * 0.2,
                el * 0.35 + ha * 0.65,
            ],
            [0.06, 0.066, 0.056, 0.058, 0.047, 0.055, 0.058 if art == "woman" else 0.047],
            8,
        )
        hose(f, "linen", [el * 0.38 + ha * 0.62, el * 0.25 + ha * 0.75], [0.044, 0.04], 7, shut=(False, True))
        hose(f, "skin", [el * 0.35 + ha * 0.65, ha, ha + (ha - el) * 0.3], [0.03, 0.034, 0.018], 6)
    d = p.head
    hose(f, "skin", [p.neck - [0, 0.03, 0], d - [0, 0.07, 0]], [0.052, 0.05], 7)
    ring = [(-0.115, 0.03), (-0.09, 0.062), (-0.02, 0.083), (0.05, 0.084), (0.1, 0.06), (0.125, 0.02)]
    hose(f, "skin", [d + [0, y, 0.0] for y, _ in ring], [(r, r * 1.12) for _, r in ring], 9)
    f.casing("skin", d + [0, -0.015, -0.1], (0.012, 0.022, 0.016), without="Z")
    hair(f, d, hut, art)
    clothes.extra(f, p, d, extra, second, thick)
    if carries:
        m = (p.arm[0][2] + p.arm[1][2]) / 2 + [0, 0.05, -0.1]
        hose(
            f,
            "basket",
            [m - [0, 0.12, 0], m, m + [0, 0.08, 0]],
            [(0.17, 0.12), (0.22, 0.15), (0.23, 0.16)],
            9,
            shut=(True, False),
        )
        for i in range(5):
            q = m + [-0.14 + i * 0.07, 0.07 + 0.02 * (i % 2), 0.04 * (-1) ** i]
            hose(
                f, ("bread", "apple", "cabbage")[i % 3], [q - [0, 0.05, 0], q, q + [0, 0.05, 0]], [0.03, 0.06, 0.03], 6
            )


def hair(f, d, hut, art):
    if hut == "straw":
        ring = [(0.02, 0.24), (0.045, 0.235), (0.06, 0.1), (0.15, 0.085), (0.165, 0.03)]
        hose(f, "straw", [d + [0, y, 0.01] for y, _ in ring], [r for _, r in ring], 11)
    elif hut == "felt":
        ring = [(0.03, 0.15), (0.05, 0.145), (0.065, 0.1), (0.17, 0.07), (0.19, 0.02)]
        hose(f, "felt", [d + [0, y, 0.01] for y, _ in ring], [r for _, r in ring], 10)
    if hut in ("straw", "felt", "hair"):
        ring = [(-0.06, 0.05), (0.0, 0.088), (0.06, 0.094), (0.115, 0.07), (0.14, 0.02)]
        hose(f, "hair", [d + [0, y, 0.022] for y, _ in ring], [(r, r) for _, r in ring], 9)
    if hut == "braid":
        hair(f, d, "hair", art)
        hose(f, "hair", [d + [0, 0.03, 0.1], d + [0, -0.1, 0.13], d + [0, -0.3, 0.13]], [0.035, 0.03, 0.012], 6)
    if hut in ("hood", "cowl"):
        m = "linen" if hut == "hood" else "felt"
        ring = [(-0.13, 0.085), (-0.08, 0.095), (0.0, 0.1), (0.07, 0.1), (0.125, 0.075), (0.15, 0.02)]
        hose(
            f, m, [d + [0, y, 0.03] for y, _ in ring], [(r, r * (0.95 if hut == "hood" else 1.05)) for _, r in ring], 9
        )
        if hut == "cowl":
            hose(
                f,
                m,
                [d + [0, -0.24, 0.02], d + [0, -0.15, 0.02], d + [0, -0.1, 0.02]],
                [(0.19, 0.14), (0.13, 0.115), (0.09, 0.09)],
                9,
                shut=(False, False),
            )
