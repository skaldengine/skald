"""Aus Stein: Zollhaus am Tor, Stadtmauer, Turm, Brücke."""

import numpy as np
from fachwerk import dach
from form import Form


def tor(seed):
    """Stadttor 12 × 8: zwei Türme und ein Bogen, Durchfahrt entlang z"""
    f = Form(seed)
    for s in (-1, 1):
        f.dreher("mauer", [(2.05, -1), (1.95, 0.8), (1.85, 9.6), (2.1, 9.8), (2.1, 11.2)], 16, (s * 4.4, 0, 0))
        f.dreher("schiefer", [(2.5, 11.0), (1.4, 13.2), (0.05, 16.2)], 16, (s * 4.4, 0, 0), False)
        f.dreher("gold", [(0.05, 16.1), (0.12, 16.4), (0.02, 16.9)], 6, (s * 4.4, 0, 0), False)
        for z in (-1, 1):
            f.kasten("tuch_rot", (s * 4.4, 6.6, z * 1.95), (0.5, 1.7, 0.04))
    n = 10
    for z in (-1, 1):
        bogen = [(2.4 * np.cos(np.pi * i / n), 3.2 + 2.4 * np.sin(np.pi * i / n)) for i in range(n + 1)]
        for (x0, y0), (x1, y1) in zip(bogen[:-1], bogen[1:]):
            e = [(x0, y0, z * 1.3), (x0, 8.4, z * 1.3), (x1, 8.4, z * 1.3), (x1, y1, z * 1.3)]
            f.flaeche("mauer", e[::-1] if z > 0 else e)
        for s in (-1, 1):
            e = [(s * 2.4, 0, z * 1.3), (s * 3, 0, z * 1.3), (s * 3, 8.4, z * 1.3), (s * 2.4, 8.4, z * 1.3)]
            f.flaeche("mauer", e if z * s > 0 else e[::-1])
    for i in range(n):
        a, b = np.pi * i / n, np.pi * (i + 1) / n
        e = [(2.4 * np.cos(a), 3.2 + 2.4 * np.sin(a), -1.3), (2.4 * np.cos(a), 3.2 + 2.4 * np.sin(a), 1.3),
             (2.4 * np.cos(b), 3.2 + 2.4 * np.sin(b), 1.3), (2.4 * np.cos(b), 3.2 + 2.4 * np.sin(b), -1.3)]
        f.flaeche("mauer", e, ao=0.6)
    for s in (-1, 1):
        f.kasten("mauer", (s * 2.41, 1.6, 0), (0.01, 1.7, 1.3), ao=0.7)
    dach(f, -3.2, 3.2, -1.3, 1.3, 8.4, 50, "schiefer", (0.35, 0), "x", "mauer", None or "balken")
    return f


def stadtmauer():
    """Ein Stück Mauer, 9 m entlang x, außen ist −z, innen ein Wehrgang aus Holz"""
    f = Form(8)
    f.kasten("mauer", (0, 2.2, 0), (4.55, 3.7, 0.65), ohne="yxX")
    for i in range(4):
        f.kasten("mauer", (-3.4 + i * 2.27, 6.5, -0.45), (0.72, 0.62, 0.2), ohne="y")
    f.kasten("bretter", (0, 5.0, 1.25), (4.55, 0.07, 0.75), ohne="xX")
    for i in range(3):
        x = -3 + i * 3
        f.kasten("balken", (x, 4.6, 1.2), (0.09, 0.35, 0.7))
        f.kasten("balken", (x, 6.3, 1.85), (0.08, 1.35, 0.08), ohne="y")
    f.kasten("balken", (0, 7.65, 1.85), (4.55, 0.09, 0.09), ohne="xX")
    f.kasten("balken", (0, 5.95, 1.88), (4.55, 0.05, 0.04), ohne="xX")
    v, h, u = (7.5, 2.2), (8.7, -0.95), 4.55
    e = [(-u, v[0], v[1]), (u, v[0], v[1]), (u, h[0], h[1]), (-u, h[0], h[1])]
    f.flaeche("ziegel", e, [(-u, 0), (u, 0), (u, 3.4), (-u, 3.4)], var=0.4)
    f.flaeche("bretter", [(a, b - 0.1, c) for a, b, c in e[::-1]], ao=0.6)
    return f


def stadtturm():
    f = Form(9)
    f.dreher("mauer", [(3.1, -1.5), (2.95, 0.6), (2.75, 8.8), (3.05, 9.1), (3.05, 11.0)], 16, deckel=False)
    f.dreher("ziegel", [(3.6, 10.8), (2.0, 13.2), (0.05, 17.4)], 16, deckel=False)
    f.dreher("gold", [(0.05, 17.2), (0.14, 17.6), (0.02, 18.2)], 6, deckel=False)
    for w in range(6):
        a = np.radians(60 * w + 15)
        alt = f.stelle(-np.sin(a) * 2.9, 0, -np.cos(a) * 2.9, 60 * w + 15)
        f.kasten("russ", (0, 6.0, 0), (0.1, 0.55, 0.06)), f.kasten("russ", (0, 10.0, -0.15), (0.3, 0.35, 0.04))
        f.lage = alt
    return f


def bruecke():
    """Ein Stück Brücke, 4 m lang entlang z, 7 m breit, Oberkante bei 0"""
    f = Form(5)
    f.kasten("pflaster", (0, -0.25, 0), (3.5, 0.25, 2.0), ohne="yzZ")
    for s in (-1, 1):
        f.kasten("mauer", (s * 3.65, 0.25, 0), (0.22, 0.8, 2.0), ohne="yzZ")
        f.kasten("stein", (s * 3.65, 1.1, 0), (0.3, 0.08, 2.0), ohne="zZ")
    f.kasten("mauer", (0, -1.0, 0), (3.85, 0.55, 2.0), ohne="YzZ")
    return f


def pfeiler():
    """Pfeiler unter der Brücke, 8 m tief"""
    f = Form(6)
    f.kasten("mauer", (0, -5.2, 0), (4.1, 4.0, 0.95), ohne="y")
    for s in (-1, 1):
        e = [(s * 4.1, -9.2, -0.95), (s * 5.2, -9.2, 0), (s * 5.2, -1.6, 0), (s * 4.1, -1.6, -0.95)]
        g = [(s * 5.2, -9.2, 0), (s * 4.1, -9.2, 0.95), (s * 4.1, -1.6, 0.95), (s * 5.2, -1.6, 0)]
        for q in (e, g):
            f.flaeche("mauer", q[::-1] if s > 0 else q)
        q = [(s * 4.1, -1.6, -0.95), (s * 5.2, -1.6, 0), (s * 4.1, -1.6, 0.95)]
        f.flaeche("stein", q[::-1] if s > 0 else q)
    return f
