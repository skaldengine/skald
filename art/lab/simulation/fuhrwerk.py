"""Pferd, Wagen und Fuhrmann als Posen."""

import numpy as np
from figur import Pose, dreh_x, figur, schlauch
from form import Form


def pferd(f, phase):
    """Zugpferd, Schulter 1,45 m, Kopf nach −z"""
    w = 2 * np.pi * phase
    auf = 0.02 * np.sin(2 * w)
    Y = 1.12 + auf
    schlauch(
        f,
        "pferd",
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
    schlauch(
        f,
        "pferd",
        [(0, Y + 0.08, -0.62), (0, Y + 0.38, -0.88), (0, Y + 0.62 + nick, -1.08)],
        [(0.14, 0.24), (0.1, 0.17), (0.085, 0.12)],
        8,
    )
    k = np.array([0, Y + 0.66 + nick, -1.1])
    schlauch(
        f,
        "pferd",
        [k + [0, 0.03, 0.06], k + [0, -0.06, -0.12], k + [0, -0.22, -0.32], k + [0, -0.29, -0.42]],
        [(0.08, 0.1), (0.09, 0.12), (0.06, 0.075), (0.055, 0.05)],
        8,
    )
    for s in (-1, 1):
        schlauch(f, "pferd", [k + [s * 0.05, 0.06, 0.02], k + [s * 0.06, 0.17, 0.0]], [0.03, 0.008], 5)
    schlauch(
        f,
        "maehne",
        [(0, Y + 0.3, -0.52), (0, Y + 0.6, -0.8), k + [0, 0.12, 0.02]],
        [(0.03, 0.09), (0.035, 0.1), (0.03, 0.05)],
        6,
    )
    schlauch(
        f,
        "maehne",
        [(0, Y + 0.1, 0.78), (0, Y - 0.15, 0.92), (0, Y - 0.6, 0.9 + 0.05 * np.sin(w))],
        [0.05, 0.07, 0.02],
        6,
    )
    for vorn, z, versatz in ((True, -0.55, 0.0), (False, 0.58, 0.25)):
        for i, s in enumerate((-1, 1)):
            a = w + np.pi * i + 2 * np.pi * versatz
            o = 21 * np.sin(a)
            b = (42 if vorn else 30) * max(np.sin(a + 1.1), 0) ** 1.4 + 3
            p0 = np.array([s * 0.15, Y - 0.1, z])
            if vorn:
                p1 = p0 + dreh_x((0, -0.52, 0), o)
                p2 = p1 + dreh_x((0, -0.42, 0), o - b)
            else:
                p1 = p0 + dreh_x((0, -0.5, 0.12), o)
                p2 = p1 + dreh_x((0, -0.46, -0.04), o - b * 0.8)
            p2[1] = max(p2[1], 0.06)
            schlauch(
                f,
                "pferd",
                [p0, (p0 + p1) / 2, p1, (p1 + p2) / 2, p2],
                [(0.1, 0.13), (0.075, 0.09), (0.05, 0.055), (0.035, 0.04), (0.045, 0.045)],
                7,
            )
            schlauch(f, "russ", [p2 - [0, 0.055, 0.01], p2 + [0, 0.03, 0]], [0.065, 0.05], 7)


def rad(f, x, z, r, phase, speichen=10):
    w = -phase * 2 * np.pi
    n = 14
    for i in range(n):
        a, b = 2 * np.pi * i / n, 2 * np.pi * (i + 1) / n
        A, B = np.array([x, r + np.cos(a) * (r - 0.04), z + np.sin(a) * (r - 0.04)]), np.array(
            [x, r + np.cos(b) * (r - 0.04), z + np.sin(b) * (r - 0.04)]
        )
        m = np.array([0, np.cos((a + b) / 2), np.sin((a + b) / 2)])
        d = (B - A) / np.linalg.norm(B - A)
        f.kasten(
            "bretter",
            (A + B) / 2,
            (0.04, 0.045, np.linalg.norm(B - A) / 2 + 0.01),
            np.stack([[1, 0, 0], m, d], 1) if np.cross([1, 0, 0], m) @ d > 0 else np.stack([[-1, 0, 0], m, d], 1),
            ohne="zZ",
            var=0.3,
        )
    for i in range(speichen):
        a = w + 2 * np.pi * i / speichen
        m, d = np.array([0, np.cos(a), np.sin(a)]), np.array([0, -np.sin(a), np.cos(a)])
        f.kasten(
            "bretter",
            [x, r + m[1] * r / 2, z + m[2] * r / 2],
            (0.02, r / 2 - 0.05, 0.025),
            np.stack([[1, 0, 0], m, d], 1),
            ohne="yY",
            var=0.6,
        )
    f.kasten("balken", (x, r, z), (0.1, 0.09, 0.09))


def fuhrwerk(phase, voll):
    """5,4 m lang, Mitte in der Mitte. Eine Phase = 1,8 m"""
    f = Form(4)
    alt = f.stelle(0, 0, -1.55)
    pferd(f, phase)
    schlauch(f, "leder", [(0, 1.24, -0.62), (0, 1.14, -0.5)], [(0.29, 0.36), (0.28, 0.35)], 10, zu=(False, False))
    f.lage = alt
    for s in (-1, 1):
        f.balken("bretter", (s * 0.42, 0.98, 1.1), (s * 0.42, 1.1, -2.2), 0.08, 0.08, (s, 0, 0))
        f.balken("bretter", (s * 0.42, 0.98, 1.1), (s * 0.42, 1.1, -2.2), 0.08, 0.08, (-s, 0, 0))
        r = 0.55
        rad(f, s * 0.95, 1.5, r, phase * 1.8 / (2 * np.pi * r) * 1.92 / 1.0)
        f.kasten("bretter", (s * 0.72, 1.12, 1.55), (0.03, 0.26, 1.15))
        for z in (0.55, 1.5, 2.5):
            f.kasten("balken", (s * 0.76, 1.1, z), (0.035, 0.34, 0.05))
    f.kasten("bretter", (0, 0.84, 1.55), (0.76, 0.04, 1.2))
    for z in (0.42, 2.68):
        f.kasten("bretter", (0, 1.05, z), (0.7, 0.2, 0.03))
    f.kasten("balken", (0, 0.55, 1.5), (0.95, 0.05, 0.05))
    # Kutscher sitzt vorn
    if voll:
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
            schlauch(
                f,
                "sack",
                [m + q - [0, 0.24, 0], m + q, m + q + [0, 0.2, 0], m + q + [0, 0.27, 0]],
                [(0.15, 0.2), (0.2, 0.26), (0.13, 0.17), (0.05, 0.06)],
                7,
                var=r.random(),
            )
        for x in (-0.35, 0.35):
            alt = f.stelle(x, 0.88, 2.35)
            p = [(0.24, 0), (0.3, 0.25), (0.31, 0.42), (0.3, 0.6), (0.24, 0.85)]
            f.dreher("balken", p, 9)
            f.lage = alt
    alt = f.stelle(0, 0.62, 0.45)
    p = Pose(None)
    # Sitzend: Beine nach vorn
    p.bein = [
        (h, h + [0, -0.05, -0.42], h + [0, -0.42, -0.5], h + [0, -0.47, -0.66], h + [0, -0.48, -0.46])
        for h, *_ in p.bein
    ]
    v = p.huefte[1] - 0.72
    for n in ("huefte", "taille", "brust", "hals", "kopf"):
        setattr(p, n, getattr(p, n) - [0, v, 0])
    p.bein = [tuple(q - [0, v, 0] for q in b) for b in p.bein]
    p.arm = [(s0 - [0, v, 0], s0 - [0, v + 0.24, 0.12], s0 + [-s0[0] * 0.5, -v - 0.28, -0.36]) for s0, *_ in p.arm]
    figur(f, p, "mann", "stoff_braun", "stoff_grau", "stroh")
    f.kasten("bretter", (0, 0.6, 0.05), (0.6, 0.035, 0.18))
    f.lage = alt
    return f
