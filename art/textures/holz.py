"""Rinde, Holz, Zweige, Nadeln, trockenes Gras"""

import numpy as np

from .muster import Tile, lerp, rng01, st
from .speichern import save


def bark():
    T = Tile(4096, 8)
    u, v = T.warp(5, 0.035)
    f1, f2, c = T.worley(15, 5, seed=1, u=u, v=v)
    e = f2 - f1
    plate = st(0.02, 0.26, e)
    g1, g2, gc = T.worley(44, 18, seed=2, u=u, v=v)
    flake = st(0, 0.16, g2 - g1)
    fib = T.fbm((160, 14), 5, 0.6, 3, "ridge", u, v)
    n = T.fbm(20, 7, 0.62, 4)
    h = rng01(0.70 * plate * (0.62 + 0.38 * c) + 0.12 * plate * flake * (0.5 + 0.5 * gc) + 0.08 * fib + 0.09 * n)
    col = lerp((0.045, 0.026, 0.016), (0.200, 0.130, 0.084), rng01(n + 0.6 * fib))
    col = lerp(col, (0.27, 0.205, 0.150), 0.55 * plate * gc * flake)
    col = lerp(col, (0.012, 0.007, 0.005), st(0.32, 0.02, h))
    li = st(0.10, 0.22, T.fbm(10, 8, 0.7, 9)) * plate
    col = lerp(col, (0.24, 0.27, 0.185), 0.7 * li)
    save("bark", T, col, h, np.clip(0.88 - 0.12 * plate * gc + 0.05 * li, 0, 1), size=0.7, depth=0.028)


def wood():
    """gespaltenes Holz, Faser entlang V"""
    T = Tile(2048, 9)
    u, v = T.warp((3, 2), 0.035)
    ring = T.fbm((14, 1), 5, 0.62, 1, None, u, v)
    fib = T.fbm((240, 5), 4, 0.62, 2, "ridge", u, v)
    fine = T.fbm((420, 16), 2, 0.6, 3)
    sp = st(0.40, 0.75, T.fbm((60, 3), 4, 0.6, 4, "ridge", u, v))
    line = np.sin((u * 26 + ring * 5) * 2 * np.pi) * 0.5 + 0.5
    h = rng01(0.45 * fib + 0.35 * ring + 0.15 * fine - 0.55 * sp + 0.15 * line)
    col = lerp((0.205, 0.115, 0.055), (0.520, 0.355, 0.205), rng01(0.8 * ring + 0.35 * fib + 0.5 * line))
    col = lerp(col, (0.095, 0.052, 0.026), sp * 0.75)
    grey = st(0.0, 0.5, T.fbm((8, 3), 5, 0.6, 8))
    col = lerp(col, (0.26, 0.235, 0.205), grey * 0.45)
    save("wood", T, col, h, np.clip(0.72 + 0.1 * fine - 0.08 * line, 0, 1), size=0.5, depth=0.006)


def wood_end():
    """Stirnholz: Jahresringe um die Bildmitte (nicht kachelnd)"""
    T = Tile(2048, 10)
    x = T.u - 0.5
    y = T.v - 0.5
    th = np.arctan2(y, x)
    r = np.hypot(x, y) * (1 + 0.05 * T.fbm(3, 4, seed=1) + 0.02 * np.sin(3 * th + 1))
    k = r * 62 + 1.1 * T.fbm(5, 4, seed=2)
    ring = np.modf(k)[0]
    late = st(0.35, 0.98, ring) * st(1.0, 0.97, ring)
    var = np.random.RandomState(3).uniform(0.4, 1, 90)[np.clip(k.astype(int), 0, 89)]
    ray = np.clip(T.fbm(260, 2, seed=4), -1, 1)
    crack = 0 * x
    rs = np.random.RandomState(6)
    for i in range(9):
        a = rs.uniform(-np.pi, np.pi)
        L = rs.uniform(0.15, 0.46)
        d = np.abs(np.angle(np.exp(1j * (th - a - 0.35 * np.sin(r * 9 + i) * 0.4)))) * r
        crack = np.maximum(crack, st(0.0045 * (1.2 - r / L), 0.001, d) * st(L, L * 0.8, r) * st(0.02, 0.06, r))
    saw = T.fbm((6, 300), 3, 0.6, 7)
    col = lerp((0.58, 0.41, 0.245), (0.27, 0.155, 0.075), late * var)
    col = lerp(col, (0.185, 0.090, 0.045), st(0.075, 0.02, r))
    col = lerp(col, (0.14, 0.10, 0.075), 0.55 * st(0.05, 0.5, T.fbm(6, 6, 0.65, 9)))
    col = lerp(col, (0.012, 0.008, 0.006), crack)
    h = rng01(0.6 - 0.16 * late + 0.10 * ray + 0.12 * saw - 0.9 * crack)
    save("wood_end", T, col, h, 0.80, size=0.3, depth=0.006)


# ------------------------------------------------------------------ Kleinzeug
def twig():
    T = Tile(1024, 21)
    n = T.fbm((40, 10), 6, 0.62, 1)
    col = lerp((0.022, 0.014, 0.010), (0.120, 0.078, 0.052), rng01(n))
    save("twig", T, col, rng01(n), 0.8, size=0.1, depth=0.002)


def needle():
    T = Tile(1024, 22)
    n = T.fbm(12, 6, 0.6, 1)
    b = T.fbm(5, 4, seed=2)
    col = lerp((0.012, 0.030, 0.016), (0.052, 0.088, 0.032), rng01(n))
    col = lerp(col, (0.115, 0.066, 0.026), st(0.25, 0.5, b) * 0.6)
    save("needle", T, col, rng01(n), 0.52, size=0.3, depth=0.0005)


def drygrass():
    T = Tile(1024, 23)
    n = T.fbm((60, 6), 5, 0.6, 1)
    save("drygrass", T, lerp((0.19, 0.12, 0.05), (0.45, 0.33, 0.17), rng01(n)), rng01(n), 0.7, size=0.1, depth=0.0006)
