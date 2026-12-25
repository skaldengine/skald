"""Was auf den Straßen von `lands/fahrzeug_land.toml` fährt und steht: Lieferwagen, Lastwagen, Motorrad, Fahrrad,
Raupe, Ampel und Mittelstrich. Vorn ist -z, der Boden liegt bei 0, die Mitte zwischen den Achsen. Braucht nur numpy.
"""

import numpy as np

from bau import Bau, turn
from raupe import raupe


def grid(b, mat, p, closed=False):
    """Fläche aus einem Raster von Punkten (n, m, 3), glatt schattiert"""
    p = np.asarray(p, float)
    du = np.gradient(p, axis=0)
    dv = (np.roll(p, -1, 1) - np.roll(p, 1, 1)) if closed else np.gradient(p, axis=1)
    n = np.cross(du, dv)
    n /= np.linalg.norm(n, axis=2, keepdims=True).clip(1e-9)
    m = p.shape[1]
    for i in range(p.shape[0] - 1):
        for j in range(m if closed else m - 1):
            k = [(i, j), (i + 1, j), (i + 1, (j + 1) % m), (i, (j + 1) % m)]
            b.v.setdefault(mat, []).append((np.array([p[q] for q in k]), np.array([n[q] for q in k]), [(0, 0)] * 4))


def hull(b, mat, rows, e=5.0, n=40):
    """Karosserie aus Querschnitten (z, halbe Breite, unten, oben), von vorn nach hinten. `e`: wie kantig"""
    t = np.linspace(0, 2 * np.pi, n, endpoint=False)
    c, s = np.cos(t), np.sin(t)
    x, y = np.sign(c) * abs(c) ** (2 / e), np.sign(s) * abs(s) ** (2 / e)
    z = np.interp(np.linspace(0, len(rows) - 1, len(rows) * 5), range(len(rows)), [r[0] for r in rows])
    w, lo, hi = (np.interp(z, [r[0] for r in rows], [r[k] for r in rows]) for k in (1, 2, 3))
    p = np.stack([np.outer(w, x), (lo + hi)[:, None] / 2 + np.outer((hi - lo) / 2, y), np.repeat(z[:, None], n, 1)], -1)
    grid(b, mat, p[:, ::-1], True)
    for ring, g in ((p[0], -1), (p[-1], 1)):
        mid = ring.mean(0)
        for j in range(n):
            q = [mid, ring[j], ring[(j + 1) % n]]
            b.quad(mat, q if g > 0 else q[::-1])


def torus(b, mat, x, R, r, n=48, m=12):
    """Reifen um die x-Achse"""
    u, v = np.linspace(0, 2 * np.pi, n + 1), np.linspace(0, 2 * np.pi, m, endpoint=False)
    ring = R + r * np.cos(v)
    p = np.stack([np.tile(x + r * np.sin(v), (n + 1, 1)), np.outer(np.cos(u), ring), np.outer(np.sin(u), ring)], -1)
    grid(b, mat, p, True)


def pipe(b, mat, pts, r, n=8):
    for a, c in zip(pts[:-1], pts[1:]):
        b.tube(mat, a, c, r, n), b.tube(mat, c, a, r * 0.999, n)


def tyre(b, r, wide, rim, at=(0, 0, 0), side=1):
    """Rad: Achse längs x, außen ist +x"""
    x, y, z = at
    for a, c in ((-1, 1), (1, -1)):
        b.tube("fahrzeug_tyre", (x + a * wide / 2, y, z), (x + c * wide / 2, y, z), r, 40)
    f = x + side * wide / 2
    b.tube("fahrzeug_rim", (f - side * 0.02, y, z), (f + side * 0.006, y, z), r * rim, 32)
    b.tube("fahrzeug_dach", (f, y, z), (f + side * 0.022, y, z), r * rim * 0.42, 20)
    for k in range(6):
        t = k * np.pi / 3
        c = np.array([f + side * 0.02, y + r * rim * 0.68 * np.sin(t), z + r * rim * 0.68 * np.cos(t)])
        b.tube("fahrzeug_schwarz", c - [side * 0.01, 0, 0], c, r * rim * 0.16, 12)


def dressed(name, body, wheels, r, wide, rim):
    """Der Wagen ohne Räder, sein Rad, und alles in einem Stück für die Ferne"""
    b = Bau()
    body(b), b.save(name)
    for x, z in wheels:
        for g in (-1, 1):
            tyre(b, r, wide, rim, (g * x, r, z), g)
    b.save(name + "_fern")
    b = Bau()
    tyre(b, r, wide, rim), b.save(name + "_rad")


def arches(b, w, r, zs):
    for g in (-1, 1):
        for z in zs:
            b.tube("fahrzeug_schwarz", (g * (w - 0.3), r + 0.04, z), (g * (w + 0.004), r + 0.04, z), r + 0.03, 32)


def lieferwagen(b):
    w = 0.98
    rows = [(-2.92, 0.80, 0.42, 0.86), (-2.80, 0.90, 0.32, 1.08), (-2.30, 0.96, 0.26, 1.26), (-2.05, w, 0.25, 1.44)]
    rows += [(-1.25, w, 0.25, 2.34), (-0.95, w, 0.25, 2.48), (2.75, w, 0.25, 2.50), (2.92, 0.93, 0.30, 2.38)]
    hull(b, "fahrzeug_lack", rows, 9)
    b.box("fahrzeug_glasdunkel", (-0.84, -0.03, -0.60), (0.84, 0.0, 0.60), 0.01, turn("x", 48))
    # Frontscheibe an ihren Platz: das eben gelegte Stück verschieben
    shift(b, "fahrzeug_glasdunkel", (0, 1.93, -1.71))
    for g in (-1, 1):
        b.box("fahrzeug_glasdunkel", (g * 0.95, 1.42, -1.42), (g * 0.992, 2.02, -0.55), 0.01)
        b.box("fahrzeug_trim", (g * 0.95, 0.62, -1.4), (g * 1.00, 0.76, 2.6), 0.015)
        b.box("fahrzeug_schwarz", (g * 0.972, 1.02, -0.42), (g * 0.99, 1.06, -0.25), 0.004)
        b.box("fahrzeug_schwarz", (g * 0.98, 0.4, 0.55), (g * 0.985, 2.3, 0.562), 0.002)
        b.box("fahrzeug_schwarz", (g * 1.0, 1.35, -1.5), (g * 1.2, 1.68, -1.38), 0.03)
        b.box("fahrzeug_lens", (g * 0.60, 0.84, -2.90), (g * 0.90, 1.06, -2.60), 0.04)
        b.box("fahrzeug_lamp_red", (g * 0.80, 0.95, 2.86), (g * 0.93, 1.6, 2.93), 0.02)
        b.box("fahrzeug_glasdunkel", (g * 0.08, 1.45, 2.88), (g * 0.74, 2.05, 2.93), 0.02)
    b.box("fahrzeug_trim", (-0.90, 0.30, -2.98), (0.90, 0.62, -2.72), 0.05)
    b.box("fahrzeug_trim", (-0.92, 0.32, 2.80), (0.92, 0.58, 2.99), 0.04)
    for k in range(4):
        b.box("fahrzeug_schwarz", (-0.55, 0.68 + k * 0.06, -2.93), (0.55, 0.71 + k * 0.06, -2.80), 0.006)
    b.box("fahrzeug_schwarz", (-0.005, 0.6, 2.90), (0.005, 2.3, 2.926), 0.002)
    b.box("fahrzeug_weiss", (-0.26, 0.64, 2.90), (0.26, 0.75, 2.935), 0.005)
    b.box("fahrzeug_weiss", (-0.26, 0.42, -2.995), (0.26, 0.53, -2.96), 0.005)
    arches(b, w, 0.35, (-1.83, 1.83))


def lastwagen(b):
    w = 1.25
    b.box("fahrzeug_schwarz", (-0.46, 0.62, -3.3), (0.46, 0.92, 4.5), 0.02)
    hull(
        b,
        "fahrzeug_lack",
        [(-3.72, 1.14, 0.55, 2.4), (-3.62, 1.2, 0.45, 3.0), (-3.3, w, 0.42, 3.28), (-1.75, w, 0.6, 3.34)],
        10,
    )
    b.box("fahrzeug_glasdunkel", (-1.08, 1.82, -3.76), (1.08, 2.66, -3.6), 0.06)
    for g in (-1, 1):
        b.box("fahrzeug_glasdunkel", (g * 1.2, 1.85, -3.2), (g * 1.258, 2.62, -2.3), 0.02)
        b.box("fahrzeug_schwarz", (g * 1.26, 1.75, -3.55), (g * 1.52, 2.6, -3.42), 0.04)
        b.box("fahrzeug_lens", (g * 0.72, 0.78, -3.80), (g * 1.1, 1.0, -3.6), 0.03)
        b.box("fahrzeug_lamp_red", (g * 0.8, 0.72, 4.5), (g * 1.18, 0.88, 4.62), 0.02)
        b.box("fahrzeug_stahl", (g * 1.12, 0.45, -1.0), (g * 1.18, 0.95, 1.1), 0.02)
        b.box("fahrzeug_schwarz", (g * 0.62, 0.5, -1.5), (g * 1.15, 0.98, -0.9), 0.05)
    for k in range(4):
        b.box("fahrzeug_schwarz", (-0.75, 1.12 + k * 0.14, -3.80), (0.75, 1.21 + k * 0.14, -3.66), 0.012)
    b.box("fahrzeug_trim", (-1.22, 0.38, -3.84), (1.22, 0.74, -3.5), 0.06)
    # Koffer mit Leisten
    b.box("fahrzeug_weiss", (-w, 1.02, -1.5), (w, 3.55, 4.6), 0.03)
    for g in (-1, 1):
        for z in np.arange(-1.45, 4.7, 1.0):
            b.box("fahrzeug_stahl", (g * w, 1.0, z), (g * (w + 0.012), 3.57, z + 0.05), 0.004)
        b.box("fahrzeug_stahl", (g * 0.02, 1.1, 4.6), (g * 1.2, 3.45, 4.625), 0.006)
        b.box("fahrzeug_schwarz", (g * 0.3, 1.0, 4.62), (g * 0.34, 3.5, 4.66), 0.01)
    b.box("fahrzeug_stahl", (-w - 0.01, 0.95, -1.52), (w + 0.01, 1.05, 4.63), 0.01)
    b.box("fahrzeug_schwarz", (-1.1, 0.42, 4.5), (1.1, 0.56, 4.6), 0.02)


def shift(b, mat, by, last=18):
    """Die zuletzt gelegten Flächen verschieben: ein Quader hat 6 + 12"""
    v = b.v[mat]
    for k in range(len(v) - last, len(v)):
        v[k] = (v[k][0] + np.asarray(by, float), v[k][1], v[k][2])


def motorrad():
    b = Bau()
    hull(
        b,
        "fahrzeug_lack",
        [(-0.42, 0.10, 0.80, 0.98), (-0.30, 0.17, 0.76, 1.06), (-0.05, 0.16, 0.78, 1.04), (0.16, 0.10, 0.80, 0.92)],
        3,
    )
    hull(
        b,
        "fahrzeug_trim",
        [(0.12, 0.11, 0.80, 0.88), (0.35, 0.15, 0.80, 0.87), (0.62, 0.13, 0.86, 0.95), (0.86, 0.06, 0.93, 0.98)],
        3,
    )
    hull(b, "fahrzeug_lack", [(0.40, 0.10, 0.74, 0.84), (0.70, 0.09, 0.80, 0.92), (0.95, 0.03, 0.92, 0.96)], 3)
    b.box("fahrzeug_stahl", (-0.17, 0.30, -0.28), (0.17, 0.52, 0.20), 0.04)
    b.box("fahrzeug_rim", (-0.15, 0.50, -0.32), (0.15, 0.76, -0.04), 0.03, turn("x", 14))
    for k in range(5):
        b.box(
            "fahrzeug_stahl", (-0.17, 0.53 + k * 0.045, -0.33), (0.17, 0.545 + k * 0.045, -0.03), 0.004, turn("x", 14)
        )
    b.box("fahrzeug_schwarz", (-0.15, 0.40, -0.42), (0.15, 0.72, -0.37), 0.01, turn("x", 10))
    for g in (-1, 1):
        x = g * 0.10
        pipe(b, "fahrzeug_schwarz", [(g * 0.04, 0.98, -0.50), (g * 0.15, 0.72, -0.10), (g * 0.14, 0.45, 0.22)], 0.018)
        pipe(b, "fahrzeug_schwarz", [(g * 0.12, 0.74, 0.12), (g * 0.08, 0.84, 0.74)], 0.014)
        # Gabel, Lenker, Schwinge, Rasten
        pipe(b, "fahrzeug_chrome", [(x, 0.30, -0.72), (x, 0.66, -0.58)], 0.022, 12)
        pipe(b, "fahrzeug_caliper", [(x, 0.66, -0.58), (x, 1.00, -0.46)], 0.028, 12)
        pipe(b, "fahrzeug_schwarz", [(0, 1.04, -0.46), (g * 0.18, 1.08, -0.44), (g * 0.30, 1.07, -0.34)], 0.012)
        pipe(b, "fahrzeug_tyre", [(g * 0.30, 1.07, -0.34), (g * 0.40, 1.055, -0.28)], 0.018, 12)
        pipe(b, "fahrzeug_stahl", [(g * 0.12, 0.42, 0.20), (g * 0.13, 0.315, 0.72)], 0.028)
        pipe(b, "fahrzeug_stahl", [(g * 0.12, 0.38, 0.24), (g * 0.25, 0.38, 0.24)], 0.011)
        pipe(b, "fahrzeug_schwarz", [(g * 0.20, 1.09, -0.42), (g * 0.30, 1.20, -0.42)], 0.006)
        b.box("fahrzeug_mirror", (g * 0.27, 1.18, -0.44), (g * 0.38, 1.25, -0.42), 0.01)
    pipe(
        b,
        "fahrzeug_dach",
        [(0.10, 0.60, -0.34), (0.12, 0.34, -0.40), (0.15, 0.24, -0.10), (0.18, 0.30, 0.30)],
        0.022,
        10,
    )
    pipe(b, "fahrzeug_dach", [(0.18, 0.30, 0.30), (0.20, 0.44, 0.78)], 0.052, 16)
    b.tube("fahrzeug_schwarz", (0, 0.90, -0.52), (0, 0.90, -0.66), 0.095, 24)
    b.tube("fahrzeug_lens", (0, 0.90, -0.65), (0, 0.90, -0.675), 0.085, 24)
    b.box("fahrzeug_lamp_red", (-0.05, 0.90, 0.93), (0.05, 0.95, 0.97), 0.01)
    b.box("fahrzeug_screen", (-0.07, 1.06, -0.54), (0.07, 1.12, -0.50), 0.01, turn("x", -30))
    b.save("motorrad")
    for name, r, wide in (("motorrad_vorn", 0.30, 0.058), ("motorrad_hinten", 0.315, 0.086)):
        b = Bau()
        torus(b, "fahrzeug_tyre", 0, r - wide, wide)
        torus(b, "fahrzeug_rim", 0, r - wide * 1.95, 0.016)
        pipe(b, "fahrzeug_rim", [(-0.07, 0, 0), (0.07, 0, 0)], 0.035, 16)
        for k in range(10):
            t = k * np.pi / 5
            pipe(
                b,
                "fahrzeug_rim",
                [(0, 0, 0), (0, (r - wide * 1.95) * np.sin(t), (r - wide * 1.95) * np.cos(t))],
                0.012,
                6,
            )
        for g in (-1, 1):
            b.tube("fahrzeug_disc", (g * 0.058, 0, 0), (g * 0.064, 0, 0), r * 0.5, 32)
        b.save(name)


def fahrrad():
    b, y = Bau(), 0.34
    F, R = (0, y, -0.51), (0, y, 0.51)
    crank, saddle, head, low = (0, 0.28, 0.10), (0, 0.80, 0.27), (0, 0.86, -0.34), (0, 0.72, -0.37)
    for a, c, r in (
        (saddle, head, 0.015),
        (crank, low, 0.018),
        (crank, (0, 0.95, 0.31), 0.015),
        (low, (0, 0.98, -0.31), 0.018),
    ):
        pipe(b, "fahrzeug_lack", [a, c], r, 12)
    for g in (-1, 1):
        x = g * 0.05
        pipe(b, "fahrzeug_lack", [(g * 0.015, 0.28, 0.10), (x, *R[1:])], 0.009)
        pipe(b, "fahrzeug_lack", [(g * 0.012, 0.79, 0.265), (x, *R[1:])], 0.007)
        pipe(b, "fahrzeug_lack", [(x, 0.72, -0.37), (x, 0.55, -0.43), (x, *F[1:])], 0.010)
        pipe(b, "fahrzeug_schwarz", [(0, 1.02, -0.32), (g * 0.24, 1.03, -0.31)], 0.012)
        pipe(b, "fahrzeug_tyre", [(g * 0.22, 1.03, -0.31), (g * 0.33, 1.02, -0.27)], 0.016, 12)
    b.box("fahrzeug_lack", (-0.06, 0.70, -0.39), (0.06, 0.74, -0.35), 0.01)
    hull(
        b,
        "fahrzeug_trim",
        [(0.18, 0.02, 0.96, 0.99), (0.30, 0.04, 0.95, 1.0), (0.42, 0.075, 0.95, 1.01), (0.46, 0.05, 0.96, 1.0)],
        3,
    )
    # Kette
    for h, d in ((0.375, 0.045), (0.185, -0.045)):
        pipe(b, "fahrzeug_nut", [(0.045, h, 0.10), (0.045, y + d, 0.51)], 0.004, 5)
    b.save("fahrrad")
    b = Bau()
    torus(b, "fahrzeug_tyre", 0, 0.322, 0.018), torus(b, "fahrzeug_dach", 0, 0.302, 0.010)
    pipe(b, "fahrzeug_dach", [(-0.045, 0, 0), (0.045, 0, 0)], 0.016, 12)
    for k in range(28):
        t, u = k * np.pi / 14, k * np.pi / 14 + (0.35 if k % 4 < 2 else -0.35)
        x = 0.035 if k % 2 else -0.035
        a, c = (x, 0.016 * np.sin(u), 0.016 * np.cos(u)), (0, 0.302 * np.sin(t), 0.302 * np.cos(t))
        pipe(b, "fahrzeug_chrome", [a, c], 0.0011, 4)
    b.tube("fahrzeug_nut", (0.040, 0, 0), (0.050, 0, 0), 0.045, 20)
    b.save("fahrrad_rad")
    b = Bau()
    pipe(b, "fahrzeug_dach", [(-0.07, 0, 0), (0.07, 0, 0)], 0.014, 10)
    b.tube("fahrzeug_nut", (0.040, 0, 0), (0.050, 0, 0), 0.095, 32), b.tube(
        "fahrzeug_nut", (0.050, 0, 0), (0.040, 0, 0), 0.095, 32
    )
    for g in (-1, 1):
        pipe(b, "fahrzeug_dach", [(g * 0.07, 0, 0), (g * 0.08, g * 0.17, 0)], 0.010)
        b.box("fahrzeug_tyre", (g * 0.09, g * 0.17 - 0.012, -0.045), (g * 0.18, g * 0.17 + 0.012, 0.045), 0.005)
    b.save("fahrrad_kurbel")


def ampel():
    """Mast mit Ausleger-losem Kasten. Die Lampen schauen nach -z, alle haben den Ursprung des Masts"""
    b = Bau()
    b.tube("fahrzeug_stahl", (0, -0.4, 0), (0, 3.35, 0), 0.055, 16)
    b.box("fahrzeug_beton", (-0.16, -0.4, -0.16), (0.16, 0.06, 0.16), 0.02)
    b.box("fahrzeug_schwarz", (-0.16, 2.35, -0.20), (0.16, 3.30, 0.02), 0.03)
    b.box("fahrzeug_schwarz", (-0.26, 2.25, 0.02), (0.26, 3.40, 0.04), 0.01)
    for k in range(3):
        y = 3.12 - k * 0.30
        b.tube("fahrzeug_glasdunkel", (0, y, -0.19), (0, y, -0.203), 0.105, 24)
        t = np.linspace(-0.25, np.pi + 0.25, 13)
        for r in (0.118, 0.122):
            q = np.array([[(r * np.cos(a), y + r * np.sin(a), z) for a in t] for z in (-0.20, -0.36)])
            grid(b, "fahrzeug_schwarz", q if r < 0.12 else q[::-1])
    b.save("ampel")
    for k, name in enumerate(("rot", "gelb", "gruen")):
        b, y = Bau(), 3.12 - k * 0.30
        b.tube(f"fahrzeug_ampel_{name}", (0, y, -0.20), (0, y, -0.212), 0.098, 24)
        b.save("ampel_" + name)


if __name__ == "__main__":
    dressed("lieferwagen", lieferwagen, [(0.86, -1.83), (0.86, 1.83)], 0.35, 0.235, 0.66)
    dressed("lastwagen", lastwagen, [(1.06, -2.4), (0.98, 2.4)], 0.50, 0.32, 0.6)
    motorrad(), fahrrad(), ampel(), raupe()
    b = Bau()
    b.quad("track_line", [(0.06, 0.012, 1.5), (0.06, 0.012, -1.5), (-0.06, 0.012, -1.5), (-0.06, 0.012, 1.5)])
    b.save("strich")
