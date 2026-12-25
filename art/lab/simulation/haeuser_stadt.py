"""Häuser mit Aufgabe in der Stadt: Bäcker, Brauer, Weber, Markt, Wirt, Schule, Heiler, Wache, Kirche."""

import numpy as np
from bauteile import fass, korn, schild, zaun
from fachwerk import dach, haus, schornstein, wand
from form import Form


def baecker(seed):
    f = Form(seed)
    haus(f, 9.2, 8.4, 2, seed % 2 == 0, "putz_" + "ce"[seed % 2], "ziegel", "laden_b", 50, 0.3, "mauer", seed, 0, 0)
    f.dreher("mauer", [(1.5, -0.6), (1.5, 1.1), (1.25, 1.8), (0.7, 2.2), (0.05, 2.35)], 12, (3.4, 0, 4.6), False)
    schornstein(f, 3.4, 4.9, 1.8, 6.0, 0.36)
    schild(f, -3.4, 3.0, -4.35)
    f.kasten("bretter", (2.2, 0.85, -4.6), (1.1, 0.05, 0.35))
    for i in range(5):
        f.dreher("brot", [(0.17, 0), (0.18, 0.07), (0.1, 0.15), (0.01, 0.17)], 7, (1.4 + i * 0.4, 0.9, -4.6), False)
    return f


def brauer(seed):
    f = Form(seed)
    haus(f, 11, 9.6, 2, False, "putz_b", "ziegel", "laden_a", 48, 0.25, "mauer", seed, 0, 0.4, 2)
    for i in range(7):
        fass(f, -4 + (i % 4) * 0.85, -5.5 - (i // 4) * 0.8, 0, 1.1)
    f.dreher("kupfer", [(0.9, 0), (1.0, 0.6), (0.8, 1.3), (0.2, 1.8), (0.12, 2.6)], 14, (4.3, 0, -5.4))
    schild(f, 1.0, 3.1, -4.9, "kupfer")
    return f


def weber(seed):
    f = Form(seed)
    haus(f, 9, 8.4, 2, True, "putz_" + "fd"[seed % 2], "ziegel", "laden_c", 52, 0.3, "putz", seed)
    for i, m in enumerate(("tuch_rot", "tuch_blau", "tuch", "tuch_gold")):
        x = -3 + i * 2
        for s in (-1, 1):
            f.kasten("balken", (x + s * 0.85, 1.1, 5.2), (0.05, 1.25, 0.05))
        f.kasten("balken", (x, 2.3, 5.2), (0.95, 0.05, 0.05))
        f.kasten(m, (x, 1.45, 5.2), (0.72, 0.82, 0.025))
    return f


def markt(seed):
    """Marktplatz 20 × 16: Buden mit gestreiften Dächern"""
    f = Form(seed)
    r = np.random.default_rng(seed)
    farben = ["tuch_rot", "tuch_blau", "tuch_gold", "tuch_rot", "tuch_gruen", "tuch_blau"]
    for i in range(6):
        x, z = -6.4 + (i % 3) * 6.4, -3.9 + (i // 3) * 8.2
        alt = f.stelle(x, 0, z, 180 * (i // 3) + r.uniform(-6, 6))
        B, T = 1.7, 1.15
        for sx in (-1, 1):
            f.kasten("balken", (sx * B, 1.1, -T), (0.05, 1.25, 0.05))
            f.kasten("balken", (sx * B, 1.3, T), (0.05, 1.4, 0.05))
        n = 8
        for k in range(n):
            a, b = -B - 0.25 + (2 * B + 0.5) * k / n, -B - 0.25 + (2 * B + 0.5) * (k + 1) / n
            m = farben[i] if k % 2 == 0 else "tuch"
            v, h = (2.2, -T - 0.55), (2.85, T + 0.2)
            e = [(a, v[0], v[1]), (a, h[0], h[1]), (b, h[0], h[1]), (b, v[0], v[1])]
            f.flaeche(m, e), f.flaeche(m, e[::-1], ao=0.7)
            e = [(a, v[0] - 0.28, v[1]), (a, v[0], v[1]), (b, v[0], v[1]), (b, v[0] - 0.28, v[1])]
            f.flaeche(m, e), f.flaeche(m, e[::-1])
        f.kasten("bretter", (0, 0.88, -T + 0.35), (B, 0.05, 0.5))
        f.kasten("bretter", (0, 0.44, -T + 0.3), (B - 0.1, 0.42, 0.4), ohne="yY")
        for k in range(9):
            q, w = -B + 0.3 + k * (2 * B - 0.6) / 8, k % 3
            ware = ["brot", "apfel", "kohl", "wolle", "sack"][(i + w) % 5]
            f.dreher(
                ware, [(0.14, 0), (0.17, 0.08), (0.1, 0.17), (0.01, 0.2)], 6, (q, 0.93, -T + 0.2 + 0.3 * (k % 2)), False
            )
        fass(f, B * 0.7, T - 0.1, 0, 0.8)
        f.kasten("bretter", (-B * 0.5, 0.25, T), (0.35, 0.25, 0.28), ohne="y")
        f.lage = alt
    return f


def brunnen(seed):
    f = Form(seed)
    f.dreher("mauer", [(1.5, -0.4), (1.5, 0.85), (1.15, 0.85), (1.15, 0.2)], 16, deckel=False)
    f.dreher("wasser_dunkel", [(1.16, 0.3), (1.15, 0.31)], 16)
    for s in (-1, 1):
        f.kasten("balken", (s * 1.3, 1.6, 0), (0.09, 1.7, 0.09))
    dach(f, -1.7, 1.7, -1.1, 1.1, 3.0, 45, "ziegel", (0.2, 0.15), "x", "bretter", "balken")
    f.kasten("bretter", (0, 2.4, 0), (1.3, 0.08, 0.08))
    f.kasten("sack", (0.2, 1.8, 0), (0.02, 0.55, 0.02))
    f.dreher("bretter", [(0.16, 1.05), (0.2, 1.35)], 8, (0.2, 0, 0))
    return f


def wirtshaus(seed):
    """Gasthaus 14 × 12 mit Tischen davor"""
    f = Form(seed)
    alt = f.stelle(0, 0, 1.4)
    haus(
        f, 12.6, 8.6, 3, seed % 2 == 1, "putz_" + "db"[seed % 2], "ziegel", "laden_b", 50, 0.32, "mauer", seed, 3, 0, 2
    )
    f.lage = alt
    schild(f, 0.9, 3.1, -3.3)
    for i in range(3):
        x = -4.2 + i * 4.2
        f.kasten("bretter", (x, 0.76, -4.9), (0.95, 0.04, 0.42))
        for s in (-1, 1):
            f.kasten("bretter", (x + s * 0.7, 0.37, -4.9), (0.05, 0.37, 0.35))
            f.kasten("bretter", (x, 0.45, -4.9 + s * 0.75), (0.95, 0.035, 0.15))
            f.kasten("bretter", (x + 0.7, 0.21, -4.9 + s * 0.75), (0.05, 0.21, 0.12))
            f.kasten("bretter", (x - 0.7, 0.21, -4.9 + s * 0.75), (0.05, 0.21, 0.12))
        for k in range(3):
            f.dreher("bretter", [(0.05, 0), (0.05, 0.14)], 6, (x - 0.6 + k * 0.6, 0.8, -4.9 + 0.2 * (-1) ** k))
    fass(f, 6.1, -3.6), fass(f, 6.1, -4.5), fass(f, 6.1, -4.05, 0.93)
    return f


def schule(seed):
    f = Form(seed)
    haus(f, 14.6, 9, 2, False, "putz_b", "schiefer", "laden_a", 46, 0.25, "mauer", seed, 3, 0.4)
    alt = f.stelle(0, 11.2, 0)
    f.kasten("bretter", (0, 0.6, 0), (0.8, 1.3, 0.8))
    f.kasten("gold", (0, 0.9, 0), (0.3, 0.3, 0.82))
    dach(f, -0.9, 0.9, -0.9, 0.9, 1.9, 62, "schiefer", (0.2, 0.2), "x", "bretter", "balken", 0.99)
    f.lage = alt
    return f


def heiler(seed):
    f = Form(seed)
    alt = f.stelle(-1.2, 0, 1.3)
    haus(f, 7.6, 7.4, 2, True, "putz_a", "reet", "laden_c", 54, 0.3, "putz", seed)
    f.lage = alt
    for i in range(4):
        korn(
            f, -4.4 + i * 2.3, -2.6 + i * 2.3, -5.3, -3.4, 0.45, 0.6, ("kohl", "kraut", "kohl", "lavendel")[i], seed + i
        )
    zaun(f, [(-4.8, -3.2), (-4.8, -5.6), (-0.7, -5.6)], 0.7), zaun(f, [(0.7, -5.6), (4.8, -5.6), (4.8, -3.2)], 0.7)
    return f


def wache(seed):
    """Wachturm 9 × 9"""
    f = Form(seed)
    f.kasten("mauer", (0, 4.6, 0), (2.9, 5.6, 2.9), ohne="yY")
    f.kasten("mauer", (0, 10.0, 0), (3.2, 0.2, 3.2))
    for a, b, n in (
        ((3.3, -3.3), (-3.3, -3.3), (0, -1)),
        ((-3.3, 3.3), (3.3, 3.3), (0, 1)),
        ((-3.3, -3.3), (-3.3, 3.3), (-1, 0)),
        ((3.3, 3.3), (3.3, -3.3), (1, 0)),
    ):
        wand(f, a, b, 10.2, 12.8, n, "putz_a", "balken", (0.28, 0.72), None, None, True, 1.4, seed)
    f.flaeche("balken", [(-3.3, 10.2, -3.3), (3.3, 10.2, -3.3), (3.3, 10.2, 3.3), (-3.3, 10.2, 3.3)], ao=0.5)
    dach(f, -3.3, 3.3, -3.3, 3.3, 12.8, 58, "ziegel", (0.5, 0.5), "x", "putz_a", "balken", 0.99)
    f.kasten("balken", (0, 1.3, -2.92), (0.8, 1.4, 0.08)), f.kasten("tuer", (0, 1.2, -2.96), (0.65, 1.25, 0.08))
    for y in (4.2, 7.2):
        for x, z in ((0, -2.91), (0, 2.91), (-2.91, 0), (2.91, 0)):
            f.kasten("russ", (x, y, z), (0.12 if not x else 0.02, 0.5, 0.12 if not z else 0.02))
    f.kasten("tuch_rot", (1.6, 6.6, -2.98), (0.55, 1.6, 0.03))
    return f


def kirche(seed):
    """Kirche 18 × 32, Turm zur Straße"""
    f = Form(seed)
    f.kasten("mauer", (0, 3.4, 4.5), (6.2, 4.6, 10.5), ohne="yY")
    dach(f, -6.2, 6.2, -6, 15, 8.0, 52, "schiefer", (0.5, 0.3), "z", "mauer")
    f.kasten("mauer", (0, 9.5, -10), (3.4, 10.5, 3.4), ohne="yY")
    for y in (7.2, 13.6, 19.8):
        f.kasten("stein", (0, y, -10), (3.6, 0.2, 3.6))
    f.dreher("schiefer", [(5.0, 20.0), (3.0, 23.5), (1.4, 29), (0.05, 38)], 8, (0, 0, -10), False)
    f.dreher("gold", [(0.05, 37.6), (0.3, 38.1), (0.05, 38.6)], 8, (0, 0, -10), False)
    f.kasten("gold", (0, 39.3, -10), (0.05, 0.9, 0.05)), f.kasten("gold", (0, 39.5, -10), (0.45, 0.05, 0.05))
    for w in range(4):
        a = np.radians(90 * w)
        alt = f.stelle(-np.sin(a) * 3.4, 0, -10 - np.cos(a) * 3.4, 90 * w)
        bogenfenster(f, -1.1, 15.2, 0.7, 3.0, "russ"), bogenfenster(f, 1.1, 15.2, 0.7, 3.0, "russ")
        f.kasten("gold", (0, 11.2, -0.03), (1.0, 1.0, 0.03)), f.kasten("putz_a", (0, 11.2, -0.05), (0.85, 0.85, 0.03))
        f.kasten("russ", (0, 11.45, -0.09), (0.05, 0.35, 0.02)), f.kasten(
            "russ", (0.25, 11.2, -0.09), (0.25, 0.05, 0.02)
        )
        f.lage = alt
    alt = f.stelle(0, 0, -13.4)
    bogenfenster(f, 0, 0.1, 1.2, 3.6, "tuer")
    f.lage = alt
    for s in (-1, 1):
        for i in range(5):
            z = -3.4 + i * 4.2
            f.kasten("mauer", (s * 6.6, 2.6, z - 2.1), (0.55, 3.8, 0.45), ohne="y")
            alt = f.stelle(s * 6.2, 0, z, 90 if s < 0 else -90)
            bogenfenster(f, 0, 2.2, 0.75, 4.2, "fenster")
            f.lage = alt
    f.dreher("mauer", [(4.4, -1), (4.4, 7.2)], 10, (0, 0, 15), False, 180)
    f.dreher("schiefer", [(4.8, 7.0), (0.05, 11.4)], 10, (0, 0, 15), False, 180)
    return f


def bogenfenster(f, x, y, b, h, mat):
    """Spitzbogen vor einer Wand, die nach −z schaut"""
    for m, k, o in (("stein", 1.25, 0.05), (mat, 1.0, 0.09)):
        w, q = b * k, h * (1 + (k - 1) * 0.4)
        e = [(x + w, y, -o), (x - w, y, -o), (x - w, y + q * 0.68, -o), (x - w * 0.62, y + q * 0.88, -o),
             (x, y + q, -o), (x + w * 0.62, y + q * 0.88, -o), (x + w, y + q * 0.68, -o)]
        f.flaeche(m, e, var=0.9)
