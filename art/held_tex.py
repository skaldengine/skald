"""Oberflächen des Helden: gekachelte Sätze (Eisen, Bronze, Leder, Wolle, Leinen, Borte, Brokat, Schnur, Haar, Schlamm),
der Lamellenatlas und das Backen einmaliger Sätze für Maske, Brust und Tierköpfe. Aufruf: python art/held_tex.py [name
…]"""

import os

os.environ.setdefault("LAUT", "1")
from held_form import *
import textures as X
from textures import Tile, st, lerp, rng01, save, srgb


# ---------------------------------------------------------------- Gekachelt
def h_eisen():
    """Geschwärztes Schmiedeeisen: flache Hammerschläge, Brünierung, wenig Rost, blanke Schrammen"""
    T = Tile(2048, 101)
    u, v = T.warp(7, 0.02)
    ham, _, hc = T.worley(9, seed=1, u=u, v=v)
    ham = np.clip(ham, 0, 1)
    f = T.fbm(16, 7, 0.6, 2)
    big = T.fbm(3, 5, 0.6, 3)
    rost = st(0.16, 0.46, T.fbm(6, 8, 0.66, 4) + 0.12 * big)
    narbe = st(0.22, 0.5, T.fbm(64, 5, 0.62, 5)) * (0.25 + 0.75 * rost)
    tief = T.scratches(70, 0.11, 1.6, 6)
    fein = T.scratches(1500, 0.045, 0.8, 7)
    h = np.clip(0.55 + 0.30 * ham**2 + 0.05 * f - 0.20 * tief - 0.03 * fein - 0.25 * narbe + 0.04 * rost, 0, 1)
    c = lerp((0.052, 0.054, 0.060), (0.135, 0.132, 0.130), rng01(f + 0.5 * big + 0.3 * hc))
    c = lerp(c, (0.36, 0.345, 0.325), np.clip(tief * 0.6 + fein * 0.30, 0, 1))
    c = lerp(c, lerp((0.050, 0.022, 0.012), (0.175, 0.078, 0.034), T.fbm(40, 5, 0.6, 12) * 0.5 + 0.5), rost * 0.62)
    c = lerp(c, (0.022, 0.017, 0.014), narbe * 0.7)
    save(
        "h_eisen",
        T,
        c,
        h,
        np.clip(0.44 + 0.30 * rost + 0.2 * narbe - 0.12 * tief - 0.05 * fein + 0.09 * f + 0.07 * big, 0.1, 1),
        np.clip(1 - 0.75 * rost - 0.3 * narbe, 0, 1),
        size=0.30,
        depth=0.0016,
        ao=0.7,
    )


def h_bronze():
    """Gealterte Bronze: braune Haut, Reste von Glanz, Gusskorn, feine Schrammen"""
    T = Tile(2048, 102)
    big = T.fbm(3, 6, 0.6, 1)
    f = T.fbm(14, 7, 0.62, 2)
    korn = T.fbm(120, 4, 0.6, 3)
    fleck = st(0.02, 0.42, T.fbm(7, 7, 0.64, 4))
    pore, _, pc = T.worley(110, seed=5)
    gr = np.clip((pc - 0.50) * 2, 0, 1) ** 1.6
    pore = st(0.40, 0.10, (pore + 0.16 * korn + 0.10 * f) / (gr + 0.05)) * st(-0.10, 0.35, T.fbm(9, 5, 0.6, 12))
    tief = T.scratches(70, 0.09, 1.5, 6)
    fein = T.scratches(1700, 0.04, 0.8, 7)
    h = np.clip(0.6 + 0.08 * f + 0.05 * korn - 0.30 * pore - 0.18 * tief - 0.03 * fein, 0, 1)
    c = lerp((0.115, 0.066, 0.034), (0.300, 0.172, 0.078), rng01(f + 0.8 * big))
    c = lerp(
        c, (0.62, 0.40, 0.19), np.clip(0.55 * tief + 0.32 * fein + 0.35 * st(0.62, 0.95, rng01(big + 0.4 * f)), 0, 1)
    )
    c = lerp(c, (0.062, 0.040, 0.026), fleck * 0.62)
    c = lerp(c, (0.030, 0.021, 0.014), pore * 0.6)
    save(
        "h_bronze",
        T,
        c,
        h,
        np.clip(0.36 + 0.22 * fleck + 0.3 * pore + 0.10 * f - 0.06 * fein + 0.06 * korn, 0.12, 1),
        np.clip(1 - 0.30 * fleck - 0.6 * pore, 0, 1),
        size=0.22,
        depth=0.0009,
        ao=0.6,
    )


def h_patina():
    """Dunkler Belag in den Vertiefungen: Ruß, Erde, ein Hauch Grünspan"""
    T = Tile(1024, 103)
    f = T.fbm(12, 7, 0.64, 1)
    g = st(0.05, 0.5, T.fbm(8, 7, 0.66, 2))
    k = T.fbm(110, 4, 0.62, 3)
    h = rng01(0.6 * f + 0.4 * k)
    c = lerp((0.018, 0.015, 0.012), (0.062, 0.048, 0.034), h)
    c = lerp(c, lerp((0.035, 0.052, 0.042), (0.115, 0.165, 0.130), h), g * 0.75)
    save("h_patina", T, c, h, 0.82 + 0.1 * k, 0.0, size=0.2, depth=0.0016)


def h_leder():
    """Dunkles, benutztes Leder: Narben ohne Zellmuster, Knickfalten, blanke und trockene Stellen"""
    T = Tile(2048, 104)
    u, v = T.warp(9, 0.03)
    u2, v2 = T.warp(23, 0.010, 7)
    narb = T.fbm(105, 5, 0.62, 1, "billow", u2, v2)
    g1, g2, gc = T.worley(150, 118, seed=2, u=u2, v=v2)
    zell = st(0.0, 0.34, g2 - g1)
    knick = st(0.62, 0.97, T.fbm((7, 10), 6, 0.60, 3, "ridge", u, v))
    fein = st(0.55, 0.95, T.fbm((26, 32), 4, 0.6, 4, "ridge", u2, v2))
    big = T.fbm(4, 6, 0.6, 5)
    sc = T.scratches(260, 0.05, 1.1, 6)
    ab = st(0.08, 0.5, T.fbm(6, 7, 0.64, 8))
    h = rng01(0.34 * rng01(narb) + 0.16 * zell * (0.6 + 0.4 * gc) - 0.42 * knick - 0.20 * fein - 0.14 * sc + 0.12 * big)
    c = lerp((0.022, 0.013, 0.009), (0.092, 0.050, 0.030), rng01(h + 0.5 * big))
    c = lerp(c, (0.185, 0.108, 0.064), ab * 0.42 * h)
    c = lerp(c, (0.21, 0.135, 0.085), sc * 0.45)
    c = lerp(c, (0.012, 0.008, 0.006), knick * 0.55)
    save(
        "h_leder",
        T,
        c,
        h,
        np.clip(0.60 - 0.16 * (1 - ab) * h + 0.14 * ab + 0.12 * knick, 0.2, 1),
        size=0.26,
        depth=0.0020,
    )


def stoff(name, seed, dunkel, hell, nx, size, koeper=False, tiefe=0.0011, noppen=0.5, rauh=0.90):
    """Gewebe: Leinwand oder Köper mit ungleichen, gedrehten Fäden, Noppen, Pillingflusen"""
    T = Tile(2048, seed)
    r = np.random.RandomState(seed)
    wx, wy = T.fbm(14, 4, 0.55, 1) * 0.45, T.fbm(14, 4, 0.55, 2) * 0.45
    x = T.u * nx + wx
    y = T.v * nx + wy
    ix, iy = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - ix - 0.5, y - iy - 0.5
    if koeper:
        ph = (ix + iy) % 4
        over = ph < 2
        k = np.where(over, np.where(ph == 0, fy - 0.5 + 0.0, fy + 0.5), np.where(ph == 2, fx - 0.5, fx + 0.5)) * 0.5
    else:
        over = ((ix + iy) % 2) > 0
        k = np.where(over, fy, fx)
    dick = 0.40 + 0.10 * r.rand(nx + 3)[ix % nx], 0.40 + 0.10 * r.rand(nx + 3)[iy % nx]
    q = lambda a, w: np.sqrt(np.clip(1 - (a / w) ** 2, 0, 1))
    hx, hy = q(fx, dick[0]), q(fy, dick[1])
    wel = np.cos(k * np.pi)
    h = np.where(over, np.maximum(hx * (0.55 + 0.45 * wel), hy * 0.35), np.maximum(hy * (0.55 + 0.45 * wel), hx * 0.35))
    dreh = np.where(over, np.sin((fy * 2.2 + fx * 1.6) * 2 * np.pi), np.sin((fx * 2.2 + fy * 1.6) * 2 * np.pi))
    ton = np.where(over, r.rand(nx + 3)[ix % nx], r.rand(nx + 3)[iy % nx]).astype(F)
    fus = T.fbm((180, 120), 3, 0.6, 5)
    flu = T.scratches(1500, 0.016, 0.8, 9)
    big = T.fbm(4, 6, 0.6, 6)
    aus = st(0.05, 0.5, T.fbm(5, 6, 0.62, 7))
    no = st(0.36, 0.14, T.worley(26, seed=8)[0]) * (T.worley(26, seed=8)[2] > 0.86)
    h = np.clip(0.14 + 0.60 * h + 0.06 * dreh * (h > 0.2) + 0.10 * fus + 0.10 * flu + 0.18 * noppen * no, 0, 1)
    c = lerp(dunkel, hell, np.clip(0.30 * ton + 0.50 * h + 0.14 * fus + 0.16 * big + 0.05, 0, 1))
    c = lerp(c, np.asarray(hell) * 1.35, 0.30 * aus * h)
    c = lerp(c, np.asarray(hell) * 1.2, flu * 0.35)
    save(name, T, c, h, np.clip(rauh - 0.06 * h, 0, 1), size=size, depth=tiefe, ao=0.8)


def h_wolle():
    stoff("h_wolle", 105, (0.040, 0.006, 0.005), (0.215, 0.028, 0.020), 112, 0.20, True, 0.0012, 0.8)


def h_leinen():
    stoff("h_leinen", 106, (0.028, 0.024, 0.021), (0.125, 0.108, 0.090), 128, 0.17, False, 0.0009, 0.5)


def h_steppe():
    stoff("h_steppe", 107, (0.050, 0.020, 0.014), (0.200, 0.082, 0.050), 120, 0.16, False, 0.0009, 0.3)


def muster(n, wieder, seed=0):
    """Ranken- und Wolkenmuster als Abstandsfeld in [0,1]², kachelt in u; wieder = Höhe/Breite"""
    a, b = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(int(n * wieder)) + 0.5) / n)
    D = np.full(a.shape, 9.0, F)

    def zug(q, r):
        nonlocal D
        q = np.asarray(q, float)
        q = spline(np.c_[q, np.broadcast_to(np.asarray(r, float), len(q))], max(len(q) * 6, 12))
        for o in (-1, 0, 1):
            for p0, p1 in zip(q[:-1], q[1:]):
                x0, x1 = min(p0[0], p1[0]) + o - 0.05, max(p0[0], p1[0]) + o + 0.05
                y0, y1 = min(p0[1], p1[1]) - 0.05, max(p0[1], p1[1]) + 0.05
                i0, i1, j0, j1 = [
                    int(np.clip(k * n, 0, l)) for k, l in ((x0, n), (x1, n), (y0, a.shape[0]), (y1, a.shape[0]))
                ]
                if i1 <= i0 or j1 <= j0:
                    continue
                X_, Y_ = a[j0:j1, i0:i1] - o, b[j0:j1, i0:i1]
                d = p1[:2] - p0[:2]
                t = np.clip(((X_ - p0[0]) * d[0] + (Y_ - p0[1]) * d[1]) / (d @ d + 1e-12), 0, 1)
                e = np.hypot(X_ - p0[0] - t * d[0], Y_ - p0[1] - t * d[1]) - (p0[2] + (p1[2] - p0[2]) * t)
                D[j0:j1, i0:i1] = np.minimum(D[j0:j1, i0:i1], e)

    return zug, lambda: D


def h_borte():
    """Brokatborte: 24 cm Rapport, 12 cm breit; Goldfaden auf dunklem Grund, abgewetzt. v = 0 innen, 1 außen am Saum"""
    n = 2048
    zug, fertig = muster(n, 0.5)
    W = 0.5
    for k in range(2):
        x = 0.25 + 0.5 * k
        s = 1 if k == 0 else -1
        m = 0.25
        for sx in (-1, 1):
            q = spirale((x + sx * 0.075, m + s * 0.030), 0.062, 0.010, 90 if s > 0 else -90, 1.45 * sx * s, 22)
            zug(q[::-1], np.linspace(0.0052, 0.0095, 22))
            zug(
                [(x + sx * 0.137 * 0 + sx * 0.075, m + s * 0.092), (x + sx * 0.03, m + s * 0.110), (x, m + s * 0.085)],
                [0.009, 0.008, 0.004],
            )
            zug(
                [
                    (x + sx * 0.137, m + s * 0.03),
                    (x + sx * 0.16, m - s * 0.05),
                    (x + sx * 0.215, m - s * 0.09),
                    (x + sx * 0.25, m - s * 0.06),
                ],
                [0.0085, 0.009, 0.0075, 0.004],
            )
            zug(
                [
                    (x + sx * 0.165, m - s * 0.055),
                    (x + sx * 0.14, m - s * 0.10),
                    (x + sx * 0.10, m - s * 0.105),
                    (x + sx * 0.085, m - s * 0.075),
                    (x + sx * 0.11, m - s * 0.06),
                ],
                [0.008, 0.008, 0.007, 0.006, 0.004],
            )
        for a in range(5):
            g = np.pi * (0.5 + a / 5 * 2)
            zug(
                [
                    (x + np.cos(g) * 0.010, m - s * 0.035 + np.sin(g) * 0.010),
                    (x + np.cos(g) * 0.030, m - s * 0.035 + np.sin(g) * 0.030),
                ],
                [0.007, 0.014],
            )
    D = fertig()
    a, b = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n // 2) + 0.5) / n)
    T = Tile(2048, 108)
    r = lambda y0, w: np.abs(b - y0) - w
    mae = np.minimum(np.abs(((a * 24) % 1) - 0.5) / 24 * 1.1, 9)
    zick = np.abs(b - (0.452 + 0.012 * np.abs(((a * 24) % 1) * 2 - 1))) - 0.0042
    zick2 = np.abs(b - (0.048 - 0.012 * np.abs(((a * 24) % 1) * 2 - 1))) - 0.0042
    D = np.minimum.reduce([D, r(0.415, 0.0055), r(0.085, 0.0055), r(0.483, 0.006), r(0.017, 0.006), zick, zick2])
    half = lambda q: q[: n // 2]
    T2 = Tile(n, 109)
    fa = 180
    sch = np.sin(T2.v * fa * 2 * np.pi) * 0.5 + 0.5
    ket = np.sin(T2.u * fa * 1.2 * 2 * np.pi) * 0.5 + 0.5
    stich = np.abs(((T2.u * fa * 0.6 + np.floor(T2.v * fa) * 0.37) % 1) - 0.5) * 2
    wear = half(st(0.02, 0.42, T2.fbm(5, 7, 0.62, 6)))
    fein = half(T2.fbm(260, 2, 0.6, 7))
    gold = st(0.0022, -0.0010, D + 0.0016 * half(T2.fbm(70, 3, 0.6, 3))) * (
        1 - 0.55 * wear * half(st(-0.1, 0.4, T2.fbm(26, 5, 0.6, 8)))
    )
    hg = 0.55 + 0.25 * half(sch) * half(st(0.05, 0.3, stich))
    hb = 0.20 + 0.14 * half(ket) * half(sch)
    h = hb + (hg - hb) * gold + 0.05 * fein
    c0 = lerp((0.022, 0.008, 0.010), (0.085, 0.020, 0.022), half(ket) * 0.5 + 0.4 * half(rng01(T2.fbm(6, 5, seed=11))))
    c1 = lerp(
        (0.155, 0.088, 0.030), (0.52, 0.335, 0.125), half(sch) * 0.6 + 0.4 * half(T2.fbm(30, 4, seed=12) * 0.5 + 0.5)
    )
    c = lerp(c0, c1, gold)
    c = lerp(c, (0.075, 0.050, 0.034), wear * 0.45)
    platt("h_borte", c, h, np.clip(0.88 - 0.36 * gold + 0.2 * wear, 0, 1), 0.55 * gold * (1 - wear * 0.7), 0.24, 0.0011)


def h_brokat():
    """Brokat für den Schurz: Wolkenrauten in stumpfem Ocker auf dunklem Rot, kachelt in beiden Richtungen"""
    n = 2048
    zug, fertig = muster(n, 1.0)
    for cx, cy in ((0.25, 0.25), (0.75, 0.75)):
        for sx in (-1, 1):
            for sy in (-1, 1):
                q = spirale((cx + sx * 0.085, cy + sy * 0.060), 0.058, 0.010, 0 if sx < 0 else 180, 1.35 * sx * sy, 20)
                zug(q[::-1], np.linspace(0.005, 0.0095, 20))
                zug(
                    [(cx + sx * 0.03, cy + sy * 0.06), (cx + sx * 0.015, cy + sy * 0.12), (cx, cy + sy * 0.175)],
                    [0.009, 0.008, 0.003],
                )
                zug(
                    [(cx + sx * 0.143, cy + sy * 0.05), (cx + sx * 0.185, cy + sy * 0.02), (cx + sx * 0.225, cy)],
                    [0.008, 0.007, 0.003],
                )
        for a in range(6):
            g = np.pi * a / 3
            zug(
                [(cx + np.cos(g) * 0.008, cy + np.sin(g) * 0.008), (cx + np.cos(g) * 0.024, cy + np.sin(g) * 0.024)],
                [0.005, 0.009],
            )
    for k in range(4):
        for s in (-1, 1):
            p = np.array([(0.0, 0.5 * (k % 2)), (0.25, 0.5 * (k % 2) + 0.25 * s), (0.5, 0.5 * (k % 2))]) + [
                0.5 * (k // 2),
                0,
            ]
            [zug(p + [0, o], 0.0032) for o in (-1, 0, 1)]
    D = fertig()
    T = Tile(n, 110)
    fa = 190
    sch = np.sin(T.v * fa * 2 * np.pi) * 0.5 + 0.5
    ket = np.sin(T.u * fa * 2 * np.pi) * 0.5 + 0.5
    stich = np.abs(((T.u * fa * 0.5 + np.floor(T.v * fa) * 0.37) % 1) - 0.5) * 2
    wear = st(0.02, 0.42, T.fbm(5, 7, 0.62, 6))
    gold = st(0.0020, -0.0008, D + 0.0015 * T.fbm(70, 3, 0.6, 3)) * (
        1 - 0.5 * wear * st(-0.1, 0.4, T.fbm(26, 5, 0.6, 8))
    )
    h = np.clip(
        0.22 + 0.13 * ket * sch + (0.30 + 0.22 * sch * st(0.05, 0.3, stich)) * gold + 0.05 * T.fbm(250, 2), 0, 1
    )
    c = lerp((0.038, 0.008, 0.008), (0.140, 0.026, 0.022), 0.5 * ket + 0.4 * rng01(T.fbm(5, 5, seed=11)))
    c = lerp(
        c,
        lerp((0.120, 0.070, 0.026), (0.40, 0.255, 0.100), 0.6 * sch + 0.4 * (T.fbm(30, 4, seed=12) * 0.5 + 0.5)),
        gold,
    )
    c = lerp(c, (0.070, 0.048, 0.034), wear * 0.42)
    platt(
        "h_brokat", c, h, np.clip(0.90 - 0.32 * gold + 0.2 * wear, 0, 1), 0.45 * gold * (1 - wear * 0.7), 0.16, 0.0021
    )


def h_schnur():
    """Gedrehte Seidenschnur: u rundherum (0..1), v längs"""
    T = Tile(1024, 111)
    s = (T.u * 3 + T.v * 8) % 1
    st_ = np.sqrt(np.clip(1 - ((s - 0.5) * 2.05) ** 2, 0, 1))
    f = np.sin((T.u * 3 * 7 - T.v * 30) * 2 * np.pi) * 0.5 + 0.5
    n = T.fbm(60, 4, 0.6, 1)
    wear = st(0.0, 0.45, T.fbm(5, 6, 0.6, 2))
    h = np.clip(0.1 + 0.7 * st_ + 0.10 * f * st_ + 0.08 * n, 0, 1)
    c = lerp((0.050, 0.009, 0.008), (0.300, 0.060, 0.042), h * 0.7 + 0.25 * n)
    c = lerp(c, (0.19, 0.105, 0.066), wear * 0.45 * h)
    save("h_schnur", T, c, h, 0.82, size=0.02, depth=0.0020)


def h_haar():
    """Haarbüschel, Strähnen entlang v"""
    T = Tile(1024, 112)
    a = T.fbm((90, 5), 4, 0.62, 1, "ridge")
    b = T.fbm((210, 8), 3, 0.6, 2)
    h = rng01(0.7 * a + 0.4 * b)
    save(
        "h_haar",
        T,
        lerp((0.30, 0.27, 0.24), (0.72, 0.68, 0.62), h),
        h,
        0.62 + 0.12 * (1 - h),
        size=0.05,
        depth=0.0012,
        ao=0.7,
    )


def h_schlamm():
    T = Tile(2048, 113)
    u, v = T.warp(8, 0.03)
    f = T.fbm(9, 7, 0.6, 1, "billow", u, v)
    g1, g2, gc = T.worley(15, seed=2, u=u, v=v)
    riss = st(0.07, 0.0, g2 - g1) * st(-0.05, 0.3, T.fbm(4, 4, seed=3))
    k = T.fbm(120, 4, 0.62, 4)
    s1, _, sc = T.worley(60, seed=5)
    korn = st(0.35, 0.1, s1) * (sc > 0.8)
    h = rng01(0.5 * f + 0.16 * k + 0.25 * korn - 0.55 * riss)
    c = lerp((0.070, 0.050, 0.034), (0.255, 0.195, 0.138), rng01(f + 0.6 * k))
    c = lerp(c, (0.032, 0.022, 0.015), riss * 0.8)
    c = lerp(c, (0.30, 0.27, 0.235), korn * 0.4)
    save("h_schlamm", T, c, h, 0.92, size=0.25, depth=0.004)


def platt(name, c, h, rough, metal, size, depth, ao=0.7, N=None, mask=None):
    """Satz mit beliebigem Seitenverhältnis speichern. N = fertige Tangentennormalen (h, b, 2) statt Ableitung"""
    from PIL import Image
    from scipy.ndimage import gaussian_filter as gf

    H, B = h.shape
    os.makedirs(X.OUT, exist_ok=True)
    k = depth / size * B / 2
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
    nx, ny = -gx, -gy
    if N is not None:
        nx, ny = nx + N[..., 0], ny + N[..., 1]
    l = 1 / np.sqrt(nx * nx + ny * ny + 1)
    o = 0
    for r, w in ((3, 0.8), (10, 0.9), (28, 0.6)):
        o = o + w * np.clip((gf(h, r, mode="wrap") - h) * depth / size * B / (r * 1.6), 0, 1)
    o = np.clip(1 - o * 0.75 * ao, 0.12, 1)
    f = lambda a: np.broadcast_to(np.asarray(a, F), (H, B))
    b8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    P = lambda s: os.path.join(X.OUT, name + "_" + s + ".png")
    d = np.random.RandomState(1).uniform(-0.5, 0.5, (H, B, 1)) / 255
    Image.fromarray(b8(srgb(c) + d)).save(P("base"), compress_level=1)
    Image.fromarray(b8(np.stack([nx * l * 0.5 + 0.5, ny * l * 0.5 + 0.5, np.ones_like(nx)], -1))).save(
        P("norm"), compress_level=1
    )
    Image.fromarray(b8(np.stack([o, f(rough), f(metal)], -1))).save(P("orm"), compress_level=1)
    Image.fromarray(b8(h)).save(P("height"), compress_level=1)
    if mask is not None:
        Image.fromarray(b8(f(mask))).save(P("mask"), compress_level=1)


def h_lamelle():
    """Atlas mit 4 × 4 verschiedenen Lamellen: schwarzer Lack auf Eisen, an Kanten blank, um die Löcher Rost, unter der
    Schnur dunkel. Jede Zelle eine Platte, v = 0 oben"""
    n = 2048
    T = Tile(n, 114)
    g = 4
    a = T.u * g
    b = T.v * g
    ix, iy = np.floor(a).astype(int), np.floor(b).astype(int)
    x = (a - ix - 0.5) * 2 / 0.92
    y = (b - iy - 0.5) * 2 / 0.92
    r = np.random.RandomState(8)
    z = lambda lo, hi: r.uniform(lo, hi, (g, g))[iy, ix]
    kante = np.minimum(1 - np.abs(x), 1 - np.abs(y)) * 0.92
    f = T.fbm(22, 7, 0.62, 1)
    f2 = T.fbm(60, 5, 0.62, 2)
    big = T.fbm(8, 5, 0.6, 3)
    fein = T.scratches(2600, 0.025, 0.8, 4)
    tief = T.scratches(160, 0.05, 1.6, 5)
    blank = st(0.060, 0.004, kante + 0.09 * f + 0.04 * f2) * z(0.35, 1.0)
    ab = st(0.30, 0.62, 0.5 * f + 0.5 * big + 0.5 + z(-0.28, 0.08))
    platz = st(0.62, 0.70, ab)
    loch = np.zeros_like(x)
    for lx in (-0.52, 0.52):
        for ly in (-0.80, -0.52, 0.60):
            loch = np.maximum(loch, st(0.105, 0.075, np.hypot(x - lx, (y - ly) * 1.6)))
    hof = np.zeros_like(x)
    for lx in (-0.52, 0.52):
        for ly in (-0.80, -0.52, 0.60):
            hof = np.maximum(hof, st(0.30, 0.06, np.hypot(x - lx, (y - ly) * 1.3)))
    beule = np.zeros_like(x)
    for i in range(3):
        bx, by, bs = (
            r.uniform(-0.8, 0.8, (g, g))[iy, ix],
            r.uniform(-0.8, 0.8, (g, g))[iy, ix],
            r.uniform(0.12, 0.34, (g, g))[iy, ix],
        )
        beule += np.exp(-((x - bx) ** 2 + (y - by) ** 2) / bs**2) * r.uniform(-0.2, 1, (g, g))[iy, ix]
    rost = np.clip(
        hof * 0.7 + platz * 0.7 * st(0.05, 0.5, f) + 0.55 * st(0.22, 0.5, T.fbm(12, 6, 0.65, 9) + z(-0.25, 0.08)), 0, 1
    )
    h = np.clip(
        0.62 - 0.55 * loch + 0.06 * f + 0.03 * f2 - 0.10 * platz - 0.16 * tief - 0.03 * fein - 0.22 * beule, 0, 1
    )
    lack = lerp(
        lerp((0.010, 0.010, 0.011), (0.026, 0.023, 0.022), rng01(f + big)),
        (0.060, 0.018, 0.012),
        st(0.55, 0.95, z(0, 1)) * 0.8,
    )
    c = lerp(lack, (0.105, 0.100, 0.098), platz)
    c = lerp(c, lerp((0.040, 0.018, 0.010), (0.125, 0.050, 0.021), rng01(f2 + f)), rost * 0.70)
    c = lerp(c, (0.52, 0.49, 0.45), np.clip(blank * 0.9 + tief * 0.6 + fein * 0.10, 0, 1))
    c = lerp(c, (0.008, 0.007, 0.006), loch)
    dreck = st(0.05, 0.45, T.fbm(10, 6, 0.62, 13) + 0.35 * st(0.0, -1.0, y))
    c = lerp(c, (0.050, 0.037, 0.026), dreck * 0.30)
    m = np.clip(np.maximum(platz * 0.85, blank) + 0.3 * tief - 0.6 * rost, 0, 1) * (1 - loch) * (1 - dreck * 0.7)
    ro = np.clip(
        0.26 + 0.14 * rng01(f) + 0.36 * rost - 0.02 * blank + 0.28 * dreck + 0.16 * platz + 0.5 * loch, 0.12, 1
    )
    platt("h_lamelle", c, h, ro, m, 0.18, 0.0011, 0.5)


GEKACHELT = [
    h_eisen,
    h_bronze,
    h_patina,
    h_leder,
    h_wolle,
    h_leinen,
    h_steppe,
    h_borte,
    h_brokat,
    h_schnur,
    h_haar,
    h_schlamm,
    h_lamelle,
]
if __name__ == "__main__":
    import time

    for f in GEKACHELT:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]:
            t = time.time()
            f()
            print(f.__name__, "%.1f s" % (time.time() - t), flush=True)
