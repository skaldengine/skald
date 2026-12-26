import numpy as np
from person import Pose, turn_x, figure, hose
from form import Form


def horse(f, phase):
    w = 2 * np.pi * phase
    onto = 0.02 * np.sin(2 * w)
    Y = 1.12 + onto
    hose(
        f,
        "horse",
        [
            (0, Y + 0.02, 0.78),
            (0, Y + 0.05, 0.62),
            (0, Y, 0.25),
            (0, Y - 0.02, -0.2),
            (0, Y + 0.04, -0.6),
            (0, Y + 0.05, -0.78),
        ],
        [(0.12, 0.14), (0.27, 0.29), (0.29, 0.31), (0.27, 0.31), (0.24, 0.29), (0.12, 0.16)],
        10,
    )
    nick = 0.04 * np.sin(2 * w + 0.6)
    hose(
        f,
        "horse",
        [(0, Y + 0.08, -0.62), (0, Y + 0.38, -0.88), (0, Y + 0.62 + nick, -1.08)],
        [(0.14, 0.24), (0.1, 0.17), (0.085, 0.12)],
        8,
    )
    k = np.array([0, Y + 0.66 + nick, -1.1])
    hose(
        f,
        "horse",
        [k + [0, 0.03, 0.06], k + [0, -0.06, -0.12], k + [0, -0.22, -0.32], k + [0, -0.29, -0.42]],
        [(0.08, 0.1), (0.09, 0.12), (0.06, 0.075), (0.055, 0.05)],
        8,
    )
    for s in (-1, 1):
        hose(f, "horse", [k + [s * 0.05, 0.06, 0.02], k + [s * 0.06, 0.17, 0.0]], [0.03, 0.008], 5)
    hose(
        f,
        "mane",
        [(0, Y + 0.3, -0.52), (0, Y + 0.6, -0.8), k + [0, 0.12, 0.02]],
        [(0.03, 0.09), (0.035, 0.1), (0.03, 0.05)],
        6,
    )
    hose(
        f,
        "mane",
        [(0, Y + 0.1, 0.78), (0, Y - 0.15, 0.92), (0, Y - 0.6, 0.9 + 0.05 * np.sin(w))],
        [0.05, 0.07, 0.02],
        6,
    )
    for front, z, offset in ((True, -0.55, 0.0), (False, 0.58, 0.25)):
        for i, s in enumerate((-1, 1)):
            a = w + np.pi * i + 2 * np.pi * offset
            o = 21 * np.sin(a)
            b = (42 if front else 30) * max(np.sin(a + 1.1), 0) ** 1.4 + 3
            p0 = np.array([s * 0.15, Y - 0.1, z])
            if front:
                p1 = p0 + turn_x((0, -0.52, 0), o)
                p2 = p1 + turn_x((0, -0.42, 0), o - b)
            else:
                p1 = p0 + turn_x((0, -0.5, 0.12), o)
                p2 = p1 + turn_x((0, -0.46, -0.04), o - b * 0.8)
            p2[1] = max(p2[1], 0.06)
            hose(
                f,
                "horse",
                [p0, (p0 + p1) / 2, p1, (p1 + p2) / 2, p2],
                [(0.1, 0.13), (0.075, 0.09), (0.05, 0.055), (0.035, 0.04), (0.045, 0.045)],
                7,
            )
            hose(f, "russ", [p2 - [0, 0.055, 0.01], p2 + [0, 0.03, 0]], [0.065, 0.05], 7)


def wheel(f, x, z, r, phase, spokes=10):
    w = -phase * 2 * np.pi
    n = 14
    for i in range(n):
        a, b = 2 * np.pi * i / n, 2 * np.pi * (i + 1) / n
        A, B = np.array([x, r + np.cos(a) * (r - 0.04), z + np.sin(a) * (r - 0.04)]), np.array(
            [x, r + np.cos(b) * (r - 0.04), z + np.sin(b) * (r - 0.04)]
        )
        m = np.array([0, np.cos((a + b) / 2), np.sin((a + b) / 2)])
        d = (B - A) / np.linalg.norm(B - A)
        f.casing(
            "boards",
            (A + B) / 2,
            (0.04, 0.045, np.linalg.norm(B - A) / 2 + 0.01),
            np.stack([[1, 0, 0], m, d], 1) if np.cross([1, 0, 0], m) @ d > 0 else np.stack([[-1, 0, 0], m, d], 1),
            without="zZ",
            var=0.3,
        )
    for i in range(spokes):
        a = w + 2 * np.pi * i / spokes
        m, d = np.array([0, np.cos(a), np.sin(a)]), np.array([0, -np.sin(a), np.cos(a)])
        f.casing(
            "boards",
            [x, r + m[1] * r / 2, z + m[2] * r / 2],
            (0.02, r / 2 - 0.05, 0.025),
            np.stack([[1, 0, 0], m, d], 1),
            without="yY",
            var=0.6,
        )
    f.casing("beam", (x, r, z), (0.1, 0.09, 0.09))


def cartwork(phase, filled):
    f = Form(4)
    alt = f.spot(0, 0, -1.55)
    horse(f, phase)
    hose(f, "leather", [(0, 1.24, -0.62), (0, 1.14, -0.5)], [(0.29, 0.36), (0.28, 0.35)], 10, shut=(False, False))
    f.pose = alt
    for s in (-1, 1):
        f.beam("boards", (s * 0.42, 0.98, 1.1), (s * 0.42, 1.1, -2.2), 0.08, 0.08, (s, 0, 0))
        f.beam("boards", (s * 0.42, 0.98, 1.1), (s * 0.42, 1.1, -2.2), 0.08, 0.08, (-s, 0, 0))
        r = 0.55
        wheel(f, s * 0.95, 1.5, r, phase * 1.8 / (2 * np.pi * r) * 1.92 / 1.0)
        f.casing("boards", (s * 0.72, 1.12, 1.55), (0.03, 0.26, 1.15))
        for z in (0.55, 1.5, 2.5):
            f.casing("beam", (s * 0.76, 1.1, z), (0.035, 0.34, 0.05))
    f.casing("boards", (0, 0.84, 1.55), (0.76, 0.04, 1.2))
    for z in (0.42, 2.68):
        f.casing("boards", (0, 1.05, z), (0.7, 0.2, 0.03))
    f.casing("beam", (0, 0.55, 1.5), (0.95, 0.05, 0.05))
    if filled:
        r = np.random.default_rng(3)
        for i in range(9):
            m = np.array(
                [
                    -0.45 + (i % 3) * 0.45,
                    1.12 + (i > 5) * 0.0 + 0.4 * (i >= 6),
                    0.95 + (i // 3 % 2) * 0.7 + 0.3 * (i >= 6),
                ]
            )
            q = r.normal(0, 0.03, 3)
            hose(
                f,
                "sack",
                [m + q - [0, 0.24, 0], m + q, m + q + [0, 0.2, 0], m + q + [0, 0.27, 0]],
                [(0.15, 0.2), (0.2, 0.26), (0.13, 0.17), (0.05, 0.06)],
                7,
                var=r.random(),
            )
        for x in (-0.35, 0.35):
            alt = f.spot(x, 0.88, 2.35)
            p = [(0.24, 0), (0.3, 0.25), (0.31, 0.42), (0.3, 0.6), (0.24, 0.85)]
            f.turner("beam", p, 9)
            f.pose = alt
    alt = f.spot(0, 0.62, 0.45)
    p = Pose(None)
    p.leg = [
        (h, h + [0, -0.05, -0.42], h + [0, -0.42, -0.5], h + [0, -0.47, -0.66], h + [0, -0.48, -0.46])
        for h, *_ in p.leg
    ]
    v = p.hip[1] - 0.72
    for n in ("hip", "waist", "chest", "neck", "head"):
        setattr(p, n, getattr(p, n) - [0, v, 0])
    p.leg = [tuple(q - [0, v, 0] for q in b) for b in p.leg]
    p.arm = [(s0 - [0, v, 0], s0 - [0, v + 0.24, 0.12], s0 + [-s0[0] * 0.5, -v - 0.28, -0.36]) for s0, *_ in p.arm]
    figure(f, p, "man", "textile_brown", "textile_grey", "straw")
    f.casing("boards", (0, 0.6, 0.05), (0.6, 0.035, 0.18))
    f.pose = alt
    return f
