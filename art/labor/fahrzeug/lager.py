"""Was Zuschauer und Mannschaften mitbringen: Fußgängerbrücke, Zelte, Wohnmobile und Lastzug.
Vorn ist -z, der Boden liegt bei 0. `python lager.py`"""


import numpy as np
from bau import Bau, front, turn


def wheel(b, x, y, z, r, wide, g):
    """Rad an der Seite `g` (−1 oder 1 in x)"""
    b.tube("fahrzeug_tyre", (x - wide / 2, y, z), (x + wide / 2, y, z), r, 22)
    b.tube("fahrzeug_tyre", (x + wide / 2, y, z), (x - wide / 2, y, z), r, 22)
    f = x + g * (wide / 2 + 0.004)
    b.tube("fahrzeug_stahl", (f - g * 0.03, y, z), (f + g * 0.012, y, z), r * 0.56, 16)


def both(b, mat, a, c, r, n=8):
    b.tube(mat, a, c, r, n), b.tube(mat, c, a, r, n)


def back(p):
    """Dieselbe Tafel von hinten: um die Hochachse gedreht"""
    return [(-x, y, -z) for x, y, z in p]


def bruecke(W=12.6, H=5.7):
    """Fußgängerbrücke quer über die Straße: Fachwerk, Laufsteg mit Geländer, Treppentürme"""
    b = Bau()
    for z in (-1.15, 1.15):
        for y in (H, H + 1.35):
            b.box("fahrzeug_weiss", (-W - 1, y - 0.08, z - 0.06), (W + 1, y + 0.08, z + 0.06), 0.01)
        n = 14
        for i in range(n + 1):
            x = -W + 2 * W * i / n
            b.box("fahrzeug_weiss", (x - 0.045, H, z - 0.045), (x + 0.045, H + 1.35, z + 0.045), 0.006)
            if i < n:
                x1, up = x + 2 * W / n, i % 2 == 0
                both(b, "fahrzeug_weiss", (x, H + (0 if up else 1.35), z), (x1, H + (1.35 if up else 0), z), 0.03, 6)
    b.box("fahrzeug_stahl", (-W - 1, H - 0.02, -1.1), (W + 1, H + 0.04, 1.1), 0.005)
    for i in range(26):
        x = -W - 0.9 + (2 * W + 1.8) * i / 25
        b.box("fahrzeug_schwarz", (x - 0.04, H - 0.16, -1.15), (x + 0.04, H - 0.02, 1.15), 0.005)
    for s, turned in ((0, False), (1, True)):
        for k in range(3):
            x = -W + 0.9 + k * (2 * W - 1.8) / 3
            p = front(x, x + (2 * W - 1.8) / 3 - 0.12, H + 0.02, H + 1.30, -1.235)
            b.sign(f"band{(k * 2 + s) % 6}", back(p) if turned else p)
    for g in (-1, 1):
        x0 = g * (W + 0.5)
        for x in (x0 - 0.5, x0 + 0.5):
            for z in (-1.1, 1.1):
                b.box("fahrzeug_weiss", (x - 0.09, -1.2, z - 0.09), (x + 0.09, H + 1.4, z + 0.09), 0.012)
        for k in range(4):
            y, f = 0.3 + k * 1.35, 1 if k % 2 else -1
            for z in (-1.1, 1.1):
                both(b, "fahrzeug_weiss", (x0 - 0.5 * f, y, z), (x0 + 0.5 * f, y + 1.35, z), 0.025, 6)
        b.box("fahrzeug_beton", (x0 - 0.9, -1.4, -1.5), (x0 + 0.9, 0.12, 1.5), 0.03)
        # Treppe nach außen, zwei Läufe mit Absatz
        n = 30
        for i in range(n):
            y, x = H - (i + 1) * H / n, x0 + g * (0.7 + i * 0.30)
            b.box("fahrzeug_stahl", (x - 0.16, y, -1.0), (x + 0.16, y + 0.045, 0.1), 0.006)
        end = x0 + g * (0.7 + n * 0.30)
        for z in (-1.02, 0.12):
            for up, r in ((-0.08, 0.05), (0.95, 0.024), (0.5, 0.014)):
                both(b, "fahrzeug_weiss", (x0 + g * 0.5, H + up, z), (end, up, z), r)
            for i in range(0, n + 1, 5):
                x, y = x0 + g * (0.7 + i * 0.30), H * (1 - i / n)
                both(b, "fahrzeug_weiss", (x, y - (0 if i < n else 0.1), z), (x, y + 0.97, z), 0.02, 6)
        mid = x0 + g * (0.7 + n * 0.15)
        for z in (-1.02, 0.12):
            b.box("fahrzeug_weiss", (mid - 0.07, -1.0, z - 0.07), (mid + 0.07, H / 2, z + 0.07), 0.01)
    b.save("bruecke")


def zelt(name, tint, L=3.0, H=2.35, top=1.35):
    """Spitzzelt mit Volant"""
    b = Bau()
    h = L / 2
    for x in (-h, h):
        for z in (-h, h):
            b.tube("fahrzeug_weiss", (x, -0.4, z), (x, H, z), 0.035, 8)
            b.box("fahrzeug_beton", (x - 0.2, 0, z - 0.2), (x + 0.2, 0.18, z + 0.2), 0.02)
    # Dach: vier durchhängende Seiten, von beiden Seiten zu sehen
    n = 7
    prof = [(1 - t, H + top * (t**1.7)) for t in np.linspace(0, 1, n)]
    for k in range(4):
        m = turn("y", 90 * k)
        for (r0, y0), (r1, y1) in zip(prof[:-1], prof[1:]):
            q = [(-h * 1.03 * r0, y0, -h * 1.03 * r0), (h * 1.03 * r0, y0, -h * 1.03 * r0)]
            q += [(h * 1.03 * r1, y1, -h * 1.03 * r1), (-h * 1.03 * r1, y1, -h * 1.03 * r1)]
            q = [m @ np.array(p) for p in q]
            if r1 < 1e-6:
                q = q[:3]
            b.quad(tint, q[::-1]), b.quad(tint, q)
        e = h * 1.035
        v = [m @ np.array(p) for p in ((-e, H - 0.28, -e), (e, H - 0.28, -e), (e, H + 0.01, -e), (-e, H + 0.01, -e))]
        b.quad("fahrzeug_weiss", v[::-1]), b.quad("fahrzeug_weiss", v)
    b.tube("fahrzeug_stahl", (0, H + top - 0.1, 0), (0, H + top + 0.25, 0), 0.02, 6)
    # Tisch und Bank darunter
    b.box("fahrzeug_dach", (-1.0, 0.72, -0.3), (1.0, 0.76, 0.3), 0.008)
    for x in (-0.85, 0.85):
        b.box("fahrzeug_stahl", (x - 0.02, 0, -0.26), (x + 0.02, 0.72, 0.26), 0.004)
    b.box("fahrzeug_dach", (-1.0, 0.42, 0.5), (1.0, 0.46, 0.75), 0.008)
    b.save(name)


def wohnmobil():
    """Kasten mit Alkoven, 6,2 m lang. Fährt nach -z"""
    b, w = Bau(), 1.08
    b.box("fahrzeug_weiss", (-w, 0.55, -1.2), (w, 2.95, 3.1), 0.09)
    b.box("fahrzeug_weiss", (-w, 1.95, -2.35), (w, 2.95, -1.1), 0.16)
    b.box("fahrzeug_weiss", (-0.95, 0.5, -3.1), (0.95, 1.25, -1.1), 0.14)
    b.box("fahrzeug_weiss", (-0.9, 1.2, -2.15), (0.9, 2.0, -1.1), 0.05)
    b.box("fahrzeug_glasdunkel", (-0.82, 1.28, -2.20), (0.82, 1.92, -1.6), 0.05, turn("x", -14))
    b.box("fahrzeug_schwarz", (-0.96, 0.32, -3.16), (0.96, 0.62, -2.9), 0.05)
    b.box("fahrzeug_schwarz", (-0.5, 0.72, -3.12), (0.5, 0.95, -3.09), 0.01)
    for g in (-1, 1):
        x = lambda d: g * (w + d)
        for z0, z1, y0, y1 in ((-0.7, 0.5, 1.55, 2.2), (1.5, 2.7, 1.55, 2.2), (-2.1, -1.5, 2.25, 2.65)):
            b.box("fahrzeug_glasdunkel", (x(-0.02), y0, z0), (x(0.015), y1, z1), 0.01)
        b.box("fahrzeug_glasdunkel", (g * 0.88, 1.28, -1.75), (g * 0.915, 1.85, -1.15), 0.01)
        b.box("fahrzeug_sitz_b", (x(-0.02), 1.12, -1.1), (x(0.006), 1.24, 3.0), 0.003)
        b.box("fahrzeug_sitz_a", (x(-0.02), 1.00, -1.1), (x(0.006), 1.08, 3.0), 0.003)
        b.box("fahrzeug_lens", (g * 0.62 - 0.17, 0.78, -3.13), (g * 0.62 + 0.17, 0.98, -3.06), 0.02)
        for z in (-2.15, 1.9):
            wheel(b, g * 0.88, 0.34, z, 0.34, 0.22, g)
    # Markise
    b.box("fahrzeug_sitz_b", (w, 2.32, -0.9), (w + 2.1, 2.35, 2.9), 0.004, turn("z", -7))
    for z in (-0.85, 2.85):
        b.tube("fahrzeug_stahl", (w + 2.0, 0, z), (w + 2.0, 2.25, z), 0.018, 6)
    b.box("fahrzeug_dach", (-0.5, 2.94, 0.4), (0.3, 3.08, 1.2), 0.03)
    b.save("wohnmobil")


def lastzug():
    """Lastzug einer Mannschaft, 13 m. Fährt nach -z"""
    b, w = Bau(), 1.25
    b.box("fahrzeug_schwarz", (-0.5, 0.75, -6.2), (0.5, 1.05, 6.6), 0.02)
    b.box("fahrzeug_weiss", (-w, 1.1, -3.6), (w, 4.0, 6.8), 0.05)
    b.box("fahrzeug_stahl", (-w - 0.01, 1.02, -3.6), (w + 0.01, 1.14, 6.8), 0.01)
    b.box("fahrzeug_sitz_a", (-1.22, 0.75, -6.3), (1.22, 2.2, -4.1), 0.10)
    b.box("fahrzeug_sitz_a", (-1.18, 2.1, -6.05), (1.18, 3.65, -4.1), 0.18)
    b.box("fahrzeug_glasdunkel", (-1.08, 2.05, -6.16), (1.08, 2.95, -5.6), 0.05, turn("x", -8))
    b.box("fahrzeug_schwarz", (-1.2, 0.38, -6.38), (1.2, 0.95, -6.0), 0.06)
    for k in range(4):
        b.box("fahrzeug_schwarz", (-0.7, 1.15 + k * 0.17, -6.33), (0.7, 1.26 + k * 0.17, -6.28), 0.01)
    for g in (-1, 1):
        b.box("fahrzeug_glasdunkel", (g * 1.16, 2.1, -5.7), (g * 1.20, 2.85, -4.8), 0.01)
        b.box("fahrzeug_lens", (g * 0.95 - 0.2, 1.0, -6.36), (g * 0.95 + 0.2, 1.2, -6.28), 0.03)
        for z in (-5.3, -2.6, 3.4, 4.6, 5.8):
            wheel(b, g * 1.05, 0.5, z, 0.5, 0.32, g)
        m = turn("y", 90 * g)
        for k, n in enumerate((0, 3)):
            p = front(-1.4 + k * 4.4 - 3.2, 1.0 + k * 4.4 - 3.2 + 1.6, 1.9, 3.3, -w - 0.006)
            b.sign(f"band{n}", [tuple(m @ np.array(q) + [0, 0, 1.6]) for q in p])
        b.box("fahrzeug_schwarz", (g * 1.2 - 0.03, 0.55, -1.6), (g * 1.2 + 0.03, 1.0, 2.6), 0.01)
    b.save("lastzug")


if __name__ == "__main__":
    bruecke(), wohnmobil(), lastzug()
    zelt("zelt_weiss", "fahrzeug_weiss"), zelt("zelt_blau", "fahrzeug_sitz_a"), zelt("zelt_gelb", "fahrzeug_sitz_b")
