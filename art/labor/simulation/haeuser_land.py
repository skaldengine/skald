"""Häuser vor der Stadt: Höfe, Schäfer, Holzfäller, Mühle und ihre Flügel."""

import numpy as np
from bauteile import holzstapel, korn, scheune, zaun
from fachwerk import haus
from form import Form


def hof(seed):
    """Bauernhof 16 × 34: Haus und Scheune vorn, dahinter das Feld"""
    f = Form(seed)
    alt = f.stelle(-3.6, 0, -11.8)
    haus(f, 7.6, 8, 1, False, "putz_" + "abf"[seed % 3], "reet", "laden_c", 50, 0, "putz", seed, 0, 0.35)
    f.lage = alt
    scheune(f, 6, 8.5, 4.4, -9.8, 3.0, "reet", 50, 90 if seed % 2 else 0, seed)
    if seed % 3 == 2:
        for i in range(3):
            korn(f, -7.4 + i * 5.1, -2.7 + i * 5.1, -4.4, 16.4, 0.5, 1.3, "kohl", seed + i)
    else:
        korn(f, -7.5, 7.5, -4.2, 16.5, 0.95, 0.85, "korn", seed)
    zaun(f, [(-7.8, -5), (-7.8, 16.8), (7.8, 16.8), (7.8, -5)])
    return f


def schaefer(seed):
    """Schäferei 16 × 26"""
    f = Form(seed)
    scheune(f, 9, 7, -2.5, -8.4, 2.8, "reet", 46, 0, seed)
    zaun(f, [(-7.6, -4), (-7.6, 12.6), (7.6, 12.6), (7.6, -4), (1.4, -4)])
    r = np.random.default_rng(seed)
    for _ in range(11):
        alt = f.stelle(r.uniform(-6.5, 6.5), 0, r.uniform(-2.5, 11.5), r.uniform(0, 360), r.uniform(0.85, 1.1))
        f.dreher("wolle", [(0.02, 0.32), (0.27, 0.42), (0.33, 0.6), (0.24, 0.8), (0.02, 0.88)], 8, (0, 0, 0.12), False)
        f.dreher("wolle", [(0.02, 0.32), (0.27, 0.42), (0.33, 0.6), (0.24, 0.8), (0.02, 0.88)], 8, (0, 0, -0.22), False)
        f.kasten("russ", (0, 0.78, -0.62), (0.08, 0.1, 0.15))
        for x in (-0.15, 0.15):
            for z in (-0.3, 0.25):
                f.kasten("russ", (x, 0.2, z), (0.035, 0.2, 0.035), ohne="yY")
        f.lage = alt
    f.kasten("bretter", (3, 0.3, 4), (1.2, 0.18, 0.3))
    return f


def holzfaeller(seed):
    f = Form(seed)
    scheune(f, 7, 5.5, -2.8, -3.4, 2.7, "bretter", 38, 0, seed)
    r = np.random.default_rng(seed)
    for k in range(3):
        for i in range(5 - k):
            alt = f.stelle(3.9, 0.35 + k * 0.52, -2.5 + i * 0.62 + k * 0.31, 90)
            f.lage = f.lage @ np.array([[0, 0, 1, 0], [1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 0, 1.0]])
            f.dreher("rinde", [(0.3, -2.4), (0.27, 2.4)], 8, deckel=True)
            f.lage = alt
    holzstapel(f, -2.5, 3.4, 5, 6)
    holzstapel(f, -2.5, 4.4, 5, 5)
    for _ in range(5):
        x, z = r.uniform(0, 5), r.uniform(2, 5)
        f.dreher("rinde", [(0.3, -0.2), (0.25, 0.42)], 8, (x, 0, z))
    return f


def muehle(seed):
    """Windmühle 12 × 12, die Flügel stehen als eigenes Modell davor"""
    f = Form(seed)
    f.dreher("putz_a", [(4.1, -1), (3.9, 0.6), (2.7, 9.2)], 20)
    f.dreher("mauer", [(4.25, -1), (4.2, 0.9), (3.95, 1.0)], 20, deckel=False)
    f.dreher("balken", [(3.25, 5.0), (3.32, 5.0), (3.32, 5.2), (3.2, 5.2)], 20, deckel=False)
    f.dreher("balken", [(2.75, 9.0), (3.0, 9.0), (3.0, 9.25), (2.7, 9.25)], 20, deckel=False)
    f.dreher("schiefer", [(3.05, 9.2), (2.6, 10.6), (1.5, 11.9), (0.05, 12.6)], 20, deckel=False)
    f.kasten("balken", (0, 10.0, -2.4), (0.22, 0.22, 1.5))
    alt = f.stelle(0, 0, -3.92, 0)
    f.kasten("balken", (0, 1.4, 0.12), (0.72, 1.3, 0.12))
    f.kasten("tuer", (0, 1.3, 0.05), (0.6, 1.2, 0.1))
    f.lage = alt
    for w, y in ((50, 3.6), (-60, 6.4), (180, 4.4), (0, 6.6)):
        a = np.radians(w)
        r = 3.9 - (y - 0.6) * 0.14
        alt = f.stelle(-np.sin(a) * r, y, -np.cos(a) * r, w)
        f.kasten("balken", (0, 0, 0.05), (0.42, 0.55, 0.12))
        f.flaeche(
            "fenster", [(0.32, -0.45, -0.08), (-0.32, -0.45, -0.08), (-0.32, 0.45, -0.08), (0.32, 0.45, -0.08)], var=0.8
        )
        f.lage = alt
    for i in range(4):
        f.kasten("sack", (3.2 + (i % 2) * 0.7, 0.35 + (i == 3) * 0.6, -4.6 - (i // 2) * 0.6), (0.3, 0.38, 0.24))
    return f


def fluegel():
    """Vier Flügel um die Achse z, Mitte im Ursprung"""
    f = Form(3)
    f.kasten("balken", (0, 0, 0.1), (0.3, 0.3, 0.35))
    for i in range(4):
        a = np.radians(45 + 90 * i)
        d, q = np.array([np.sin(a), np.cos(a), 0]), np.array([np.cos(a), -np.sin(a), 0])
        n = np.array([0, 0, -1.0])
        for m in (n, -n):
            f.balken("balken", d * 0.2, d * 6.3, 0.2, 0.14, m)
            for k in range(9):
                f.balken("bretter", d * (1.4 + k * 0.6) - q * 0.12, d * (1.4 + k * 0.6) + q * 1.25, 0.07, 0.05, m)
            f.balken("bretter", d * 1.3 + q * 1.2, d * 6.3 + q * 1.2, 0.07, 0.05, m)
            e = [d * 1.4 + q * 0.1, d * 6.2 + q * 0.1, d * 6.2 + q * 1.2, d * 1.4 + q * 1.2]
            e = [p + m * 0.02 for p in e]
            f.flaeche("tuch", e if np.cross(e[1] - e[0], e[2] - e[0]) @ m > 0 else e[::-1])
    return f
