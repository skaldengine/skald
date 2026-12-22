"""Bronzedrache und Siegel im Arenaboden: gezeichnet als Relief, gebacken zu zwei Textursätzen (hoehle_ring 8192×1024
rund um den Kreis, hoehle_siegel 1024²).
s = Weg am Kreis mit Halbmesser 12.25 m, y = Abstand davon nach außen. Kopf bei s 0…7, Schwanz läuft auf ihn zu"""

import os, sys, numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, gaussian_filter, map_coordinates, zoom
from scipy.interpolate import splprep, splev
from sdf import st, noise

Image.MAX_IMAGE_PIXELS = None
RM, R0, R1 = 12.25, 9.25, 15.35
UM = 2 * np.pi * RM
TEX = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + "/games/hoehle/textures/"
SR = 3.2


def kurve(P, zu=False, n=120):
    P = np.array(list(P) + [P[0]] if zu else P, float)
    t, _ = splprep(P.T, s=0, per=zu, k=min(3, len(P) - 1))
    return np.stack(splev(np.linspace(0, 1, n), t), 1)


class Tafel:
    """H = Höhe 0…1, L = 0 in Fugen und Ritzen"""

    def __init__(t, b, h, k, x0, y0, rund=False):
        t.H, t.L = np.zeros((h, b), "f4"), np.ones((h, b), "f4")
        t.k, t.x0, t.y0, t.rund = k, x0, y0, rund

    def fenster(t, P, rand):
        q = (np.asarray(P) - [t.x0, t.y0]) * t.k
        lo = np.floor(q.min(0) - rand * t.k).astype(int)
        hi = np.ceil(q.max(0) + rand * t.k).astype(int)
        h, b = t.H.shape
        y = np.arange(max(lo[1], 0), min(hi[1], h))
        x = np.arange(lo[0], hi[0])
        x = x % b if t.rund else x[(x >= 0) & (x < b)]
        x0 = lo[0] if t.rund else max(lo[0], 0)
        return np.ix_(y, x), (len(x), len(y)), [tuple(p) for p in q - [x0, max(lo[1], 0)]]

    def flaeche(t, P, hoch=0.6, weich=0.2, luecke=0.04):
        i, g, q = t.fenster(P, luecke + 0.02)
        if min(g) < 1:
            return
        b = Image.new("L", g)
        ImageDraw.Draw(b).polygon(q, fill=255)
        m = np.asarray(b) > 0
        e = distance_transform_edt(m) / t.k
        a = distance_transform_edt(~m) / t.k
        t.L[i] = np.where(m, 1, np.where(a < luecke, 0, t.L[i]))
        t.H[i] = np.where(
            m, hoch * np.sqrt(np.clip(1 - (1 - np.clip(e / weich, 0, 1)) ** 2, 0, 1)), t.H[i] * (a > luecke * 0.8)
        )

    def strang(t, P, b0, b1, hoch=0.6, spitz=6, luecke=0.035):
        C = kurve(P)
        u = np.linspace(0, 1, len(C))
        d = np.gradient(C, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        n = np.stack([-d[:, 1], d[:, 0]], 1)
        w = (b0 + (b1 - b0) * u) * np.sqrt(np.clip(u * 12 + 0.1, 0, 1)) * (1 - u**spitz)
        t.flaeche(np.vstack([C + n * w[:, None], (C - n * w[:, None])[::-1]]), hoch, max(b0 * 0.8, 0.04), luecke)

    def ritz(t, P, b=0.05, tief=0.4, glatt=True):
        C = kurve(P) if glatt else np.asarray(P, float)
        i, g, q = t.fenster(C, b)
        if min(g) < 1:
            return
        k = Image.new("L", g)
        ImageDraw.Draw(k).line(q, fill=255, width=max(int(b * t.k), 1), joint="curve")
        m = np.asarray(k) > 0
        t.L[i] = np.where(m, 0, t.L[i])
        t.H[i] = np.where(m, t.H[i] * tief, t.H[i])


def mitte(s):
    a = s / RM
    k = a / (2 * np.pi) % 1
    return 0.75 * np.sin(a * 9) * np.clip(np.minimum(k * 9, (1 - k) * 7), 0, 1)


def breite(s):
    return np.interp(
        s / UM % 1, [0, 0.035, 0.075, 0.11, 0.35, 0.7, 0.93, 1], [0.2, 0.95, 1.12, 1.0, 1.12, 0.92, 0.42, 0.10]
    )


def kopf(t):
    for i, (y0, y1, x1) in enumerate(
        (
            (-1.35, -2.25, 8.2),
            (-1.0, -1.85, 9.2),
            (1.0, 1.75, 9.4),
            (0.75, 1.2, 9.0),
            (-0.65, -1.25, 8.9),
            (0.45, 0.62, 8.7),
            (-0.3, -0.55, 8.7),
            (0.1, 0.05, 8.4),
        )
    ):
        P = [(5.3, y0), (6.4, y0 * 1.25), (7.5, y1 + 0.18 * (-1) ** i), (x1, y1)]
        t.strang(P, 0.30, 0.03, 0.55)
        t.ritz([(x - 0.1, y + 0.05) for x, y in P[1:]], 0.03, 0.7)
    t.strang([(5.2, 1.25), (6.2, 1.95), (7.4, 1.9), (8.9, 2.32)], 0.19, 0.03, 0.75)
    t.strang([(6.5, 1.98), (7.0, 2.25), (7.7, 2.36)], 0.11, 0.02, 0.7)
    t.strang([(4.9, 1.3), (5.5, 1.85), (6.0, 2.36)], 0.13, 0.02, 0.7)
    t.strang([(5.6, 0.75), (6.2, 1.15), (6.9, 1.2)], 0.20, 0.02, 0.75)
    for x in np.arange(5.7, 8.2, 0.22):
        y = np.interp(x, [5.2, 6.2, 7.4, 8.9], [1.25, 1.93, 1.93, 2.3])
        t.ritz([(x, y - 0.12), (x + 0.05, y + 0.12)], 0.025, 0.75, False)
    t.flaeche(
        kurve(
            [
                (4.9, -0.25),
                (4.1, -0.52),
                (3.0, -0.92),
                (2.0, -1.12),
                (1.35, -0.86),
                (1.12, -1.05),
                (1.5, -1.48),
                (2.8, -1.62),
                (4.3, -1.42),
                (5.6, -1.15),
                (6.0, -0.5),
            ],
            True,
        ),
        0.75,
        0.35,
    )
    t.strang([(4.2, -0.42), (3.0, -0.62), (1.9, -0.55), (0.9, -0.75), (0.4, -0.45)], 0.13, 0.02, 0.5)
    t.ritz([(1.7, -1.32), (2.9, -1.42), (4.4, -1.18), (5.3, -0.9)], 0.035)
    for x, y in ((1.75, -1.0), (2.25, -1.02), (2.75, -0.93), (3.25, -0.78)):
        t.flaeche([(x - 0.13, y - 0.08), (x + 0.13, y - 0.06), (x - 0.04, y + 0.40)], 0.8, 0.08, 0.03)
    for i in range(5):
        t.strang(
            [(3.0 + i * 0.5, -1.45 + i * 0.07), (3.3 + i * 0.5, -1.8 + i * 0.05), (3.9 + i * 0.5, -1.95 + i * 0.03)],
            0.10,
            0.01,
            0.5,
        )  # Bart am Kiefer
    t.flaeche(
        kurve(
            [
                (7.0, 0.35),
                (5.9, 1.25),
                (4.95, 1.55),
                (4.3, 1.28),
                (3.5, 0.92),
                (2.6, 0.88),
                (1.75, 1.22),
                (1.15, 1.12),
                (0.85, 0.72),
                (1.05, 0.36),
                (1.8, 0.30),
                (2.9, 0.12),
                (3.9, -0.10),
                (4.7, -0.45),
                (5.6, -1.0),
                (6.6, -1.35),
                (7.2, -0.6),
            ],
            True,
            240,
        ),
        0.95,
        0.55,
    )
    for x, y, l in (
        (1.3, 0.36, 0.62),
        (1.8, 0.32, 0.40),
        (2.25, 0.24, 0.42),
        (2.7, 0.17, 0.36),
        (3.15, 0.07, 0.32),
        (3.55, 0, 0.26),
    ):
        t.flaeche([(x - 0.14, y + 0.05), (x + 0.13, y + 0.02), (x - 0.02, y - l)], 0.8, 0.08, 0.03)
    u = np.linspace(0, 2 * np.pi, 40)
    t.ritz([(1.15, 0.84), (1.35, 0.98), (1.62, 0.90), (1.55, 0.74)], 0.07)
    t.ritz([(3.95, 0.72), (4.35, 0.98), (4.85, 0.92), (5.1, 0.66), (4.6, 0.56), (3.95, 0.72)], 0.06)
    t.flaeche(np.stack([4.5 + 0.15 * np.cos(u), 0.77 + 0.13 * np.sin(u)], 1), 1, 0.1, 0.02)
    t.ritz([(3.6, 0.80), (4.2, 1.18), (4.9, 1.22), (5.5, 0.92)], 0.06)
    t.ritz([(3.5, 0.98), (4.2, 1.33), (4.9, 1.38), (5.6, 1.05)], 0.03, 0.7)
    for k in range(4):
        t.ritz(
            [(5.2 + k * 0.42, 0.42 - k * 0.02), (5.6 + k * 0.42, -0.1 - k * 0.04), (5.4 + k * 0.42, -0.65 - k * 0.1)],
            0.045,
        )
    t.ritz([(4.9, -0.02), (4.0, 0.22), (3.0, 0.42), (2.0, 0.60)], 0.05)
    t.ritz([(5.0, -0.2), (4.0, 0.08), (3.0, 0.28), (2.0, 0.44)], 0.025, 0.7)
    for x in (2.2, 2.6, 3.0):
        t.ritz([(x, 0.84), (x + 0.12, 0.68), (x + 0.05, 0.56)], 0.045)
    t.strang([(1.35, 0.55), (0.5, 1.1), (-0.1, 2.0), (-1.2, 2.1), (-1.7, 1.6)], 0.075, 0.02, 0.7)
    t.strang([(1.6, -1.4), (1.0, -1.9), (0, -1.9), (-0.9, -2.25)], 0.065, 0.02, 0.6)


def bein(t, s, j):
    """Bein auf der freien Seite: Schenkel nach hinten, Unterschenkel nach vorn, Klauen greifen"""
    m = float(mitte(s))
    q = lambda P: [(s + x * 1.25, m + j * y * 1.25) for x, y in P]
    for k in range(4):
        t.strang(
            q([(0.75, 0.95 + k * 0.10), (1.25, 1.0 + k * 0.22), (1.9, 1.0 + k * 0.2), (2.4, 1.25 + k * 0.17)]),
            0.11,
            0.01,
            0.45,
        )
    t.strang(q([(0.35, 1.45), (-0.2, 1.75), (-0.65, 1.72)]), 0.24, 0.17, 0.7, 30)
    for w, l in ((1.2, 0.75), (1.62, 0.95), (2.05, 0.8), (2.35, 0.45)):
        t.strang(
            q(
                [
                    (-0.55, 1.72),
                    (-0.55 - l * 0.55, (w + 1.72) / 2 + 0.13),
                    (-0.55 - l * 0.95, w),
                    (-0.55 - l * 1.05, w - 0.18),
                ]
            ),
            0.105,
            0.02,
            0.8,
        )
    t.strang(q([(-0.5, 1.75), (-0.2, 2.1), (0.12, 2.12)]), 0.09, 0.02, 0.8)
    t.strang(q([(-0.45, 0.25), (0.2, 0.75), (0.75, 1.15), (0.4, 1.5), (-0.15, 1.72)]), 0.40, 0.15, 0.85, 30)
    for k in range(7):
        x, y = np.interp(k, [0, 3, 6], [0.05, 0.72, 0.15]), np.interp(k, [0, 3, 6], [0.72, 1.15, 1.62])
        t.ritz(q([(x - 0.17, y - 0.10), (x + 0.02, y + 0.02), (x + 0.12, y + 0.18)]), 0.03, 0.75)


def wolke(t, x, y, g, j):
    """Glückswolke: drei Spiralen auf einem Schweif"""
    sp = lambda cx, cy, r, d: [
        (cx + r * (1 - w / 9.5) * np.cos(w + 2.2) * d, cy + r * (1 - w / 9.5) * np.sin(w + 2.2))
        for w in np.linspace(8.2, 0, 16)
    ]
    for cx, cy, r, d in ((0, 0, 0.42, 1), (0.62, -0.16, 0.30, 1), (-0.52, -0.18, 0.27, -1)):
        t.strang([(x + a * g * j, y + b * g) for a, b in sp(cx, cy, r, d)], 0.062 * g, 0.05 * g, 0.42, 40, 0.02)
    t.strang(
        [(x + a * g * j, y + b * g) for a, b in ((-0.7, -0.40), (0, -0.36), (0.8, -0.46), (1.5, -0.30), (2.2, -0.42))],
        0.06 * g,
        0.015,
        0.42,
        6,
        0.02,
    )


def leib(t):
    """Schuppen liegen von vorn nach hinten übereinander, am Bauch breite Schienen"""
    h, b = t.H.shape
    for x0 in range(0, b, 1024):
        s, y = np.meshgrid((np.arange(x0, min(x0 + 1024, b)) + 0.5) / t.k, t.y0 + (np.arange(h) + 0.5) / t.k)
        B = breite(s)
        d = (y - mitte(s)) / B
        an = (np.abs(d) < 1) & (s > 6.2) & (s < UM - 1.0)
        rand = (1 - np.abs(d)) * B
        p, q = s * 3.1 / np.interp(s / UM, [0, 0.7, 1], [1, 0.95, 0.6]), d * 3.6
        H = np.zeros_like(d)
        L = np.ones_like(d)
        offen = np.ones(d.shape, bool)
        for k in (-1, 0, 1):
            r = np.floor(p) + k
            f = q - 0.5 * (r % 2)
            c = np.round(f)
            dx, dy = p - r, (f - c) * 1.25
            e = 1.06 - np.hypot(dx, dy)
            m = offen & (e > 0) & (dx > -0.3)
            offen &= ~m
            w = np.arctan2(dy, dx + 0.35)
            h_ = (
                0.06
                + 0.20 * np.clip(dx, 0, 1)
                - 0.05 * (np.abs(e - 0.24) < 0.035)
                - 0.05 * (np.abs(np.sin(w * 7)) < 0.13) * (e > 0.27) * (dx > 0.15)
            )
            H = np.where(m, h_, H)
            L = np.where(m, st(0.03, 0.085, e), L)
        bauch = d < -0.42
        z = (s * 1.75 + 0.35 * (d + 0.7) ** 2 * 3) % 1
        H = np.where(bauch, 0.10 + 0.10 * z - 0.05 * (np.abs(z - 0.5) < 0.05), H)
        L = np.where(bauch, st(0.03, 0.08, np.minimum(z, 1 - z)), L)
        L = np.where(np.abs(d + 0.42) < 0.035, 0, L)
        L = np.where(rand < 0.035, 0, L)
        i = np.s_[:, x0 : x0 + 1024]
        H = 0.70 * np.sqrt(np.clip(1 - d * d, 0, 1)) + H
        H = H * (0.45 + 0.55 * L)
        nah = (rand > -0.05) & (s > 6.2) & (s < UM - 1.0)
        alt, al = t.H[i], t.L[i]
        t.H[i] = np.where(an, H, np.where(nah, 0, alt))
        t.L[i] = np.where(an, L, np.where(nah, 0, al))


def rahmen(t):
    h, b = t.H.shape
    s = (np.arange(b) + 0.5) / t.k
    y = t.y0 + (np.arange(h) + 0.5) / t.k
    for R, w in ((9.62, 0.20), (14.98, 0.20)):
        z = np.abs(y + RM - R) < w + 0.06
        Y, S = np.meshgrid(y[z] + RM - R, s, indexing="ij")
        n = np.round(UM * 2.6)
        p = ((S / UM * n) % 1 - 0.5) / n * UM * R / RM
        H = 0.5 * st(w, w - 0.03, np.abs(Y))
        r = np.hypot(p, Y)
        H = np.where(np.abs(Y) < w - 0.055, 0.22, H)
        H = np.maximum(H, 0.75 * np.sqrt(np.clip(1 - (r / 0.115) ** 2, 0, 1)))
        L = np.where((np.abs(Y) > w) | (np.abs(np.abs(Y) - (w - 0.055)) < 0.012) | (np.abs(r - 0.125) < 0.012), 0, 1)
        t.H[z] = H
        t.L[z] = L


def ringbild(k=UM and 16384 / UM):
    t = Tafel(16384, int(round((R1 - R0) * k)), k, 0, R0 - RM, True)
    r_ = np.random.default_rng(5)
    # Wolken überall, wo der Leib Platz lässt
    for s in np.arange(1.0, UM - 0.5, 0.92):
        for j in (-1, 1):
            g = r_.uniform(0.55, 1.0)
            y = j * r_.uniform(1.3, 2.15)
            s_ = s + r_.uniform(-0.4, 0.4)
            if abs(y - mitte(s_)) > breite(s_) + 0.25 + 0.35 * g or s_ < 4 and abs(y) > 1.6:
                wolke(t, s_, np.clip(y, -2.62 + 0.45 * g, 2.6 - 0.45 * g), g, r_.choice((-1, 1)))
    for s in np.arange(8.6, UM - 3.5, 0.62):
        m, b = float(mitte(s)), float(breite(s))
        t.strang([(s - 0.25, m + b * 0.8), (s + 0.05, m + b * 1.16), (s + 0.50, m + b * 1.42 + 0.05)], 0.23, 0.02, 0.6)
    for y in (-0.45, -0.2, 0.05, 0.3, 0.5):
        t.strang(
            [
                (UM - 2.6, float(mitte(UM - 2.6)) + y * 0.3),
                (UM - 1.5, y * 0.8),
                (UM - 0.6, y * 1.6),
                (UM + 0.15, y * 1.9 + 0.15),
            ],
            0.13,
            0.015,
            0.55,
        )
    leib(t)
    for k_, j in ((5, 1), (6, -1), (11, 1), (12, -1)):
        bein(t, RM * (np.pi / 2 + np.pi * k_) / 9, j)
    kopf(t)
    rahmen(t)
    return t


def siegelbild(n=2048):
    t = Tafel(n, n, n / (2 * SR), -SR, -SR)
    pol = lambda P, w: [(r * np.cos(w + a), r * np.sin(w + a)) for r, a in P]
    blatt = lambda f, g: [
        (1.12, -0.02),
        (1.45, -0.27 * f),
        (1.95, -0.30 * f),
        (2.25, -0.17 * f),
        (2.48 * g, 0),
        (2.25, 0.17 * f),
        (1.95, 0.30 * f),
        (1.45, 0.27 * f),
        (1.12, 0.02),
    ]
    for q, g, h in ((np.pi / 8, 1.0, 0.45), (0, 0.985, 0.75)):
        for i in range(8):
            w = i * np.pi / 4 + q
            t.flaeche(kurve(pol(blatt(1.05, g), w), False), h, 0.16, 0.03)
            t.ritz(
                pol(
                    [(1.25, -0.02)]
                    + [(1.12 + (r - 1.12) * 0.86, a * 0.72) for r, a in blatt(1.05, g)[1:-1]]
                    + [(1.25, 0.02)],
                    w,
                ),
                0.022,
                0.75,
            )
            for a in (-0.10, 0, 0.10):
                t.ritz(pol([(1.3, a * 0.5), (1.7, a), (2.08 - abs(a), a * 0.9)], w), 0.02, 0.8)
    u = np.linspace(0, 2 * np.pi, 90)
    t.flaeche(np.stack([1.10 * np.cos(u), 1.10 * np.sin(u)], 1), 0.5, 0.06, 0.03)
    for i in range(28):
        w = i * 2 * np.pi / 28
        v = u[::6]
        t.flaeche(
            np.stack([1.0 * np.cos(w) + 0.075 * np.cos(v), 1.0 * np.sin(w) + 0.075 * np.sin(v)], 1), 0.8, 0.07, 0.02
        )
    t.flaeche(np.stack([0.88 * np.cos(u), 0.88 * np.sin(u)], 1), 0.12, 0.03, 0.02)
    X, Y = np.meshgrid(*[(np.arange(n) + 0.5) / n * 2 * SR - SR] * 2)
    r, a = np.hypot(X, Y), np.arctan2(Y, X)
    for i in range(3):
        w = i * 2 * np.pi / 3
        t.strang(
            pol([(0.50, 0), (0.62, 0.55), (0.66, 1.2), (0.60, 1.8), (0.45, 2.4), (0.2, 2.9), (0.06, 3.0)], w),
            0.21,
            0.03,
            0.8,
            8,
            0.025,
        )
        t.ritz(pol([(0.56, 0.5), (0.6, 1.2), (0.52, 1.8), (0.36, 2.4)], w), 0.022, 0.75)
    ring = (r > 2.52) & (r < 3.03)
    t.H[ring] = 0.2
    t.L[ring] = 1
    for q in (2.52, 2.60, 2.95, 3.03):
        m = np.abs(r - q) < 0.014
        t.L[m] = 0
        t.H[m] *= 0.4
    t.H[((r > 2.53) & (r < 2.59)) | ((r > 2.96) & (r < 3.02))] = 0.6
    N = 28
    for i in range(N):
        P = [(0, 0), (0, 1), (0.82, 1), (0.82, 0.25), (0.32, 0.25), (0.32, 0.62), (0.55, 0.62)]
        t.ritz(
            [
                (ro * np.cos(w), ro * np.sin(w))
                for x, y in P
                for ro, w in [(2.66 + 0.23 * y, (i + x + 0.06) * 2 * np.pi / N)]
            ],
            0.030,
            3.2,
            False,
        )
    m = (r > 2.62) & (r < 2.93)
    t.L[m] = 1 - t.L[m] * 0.999
    t.H[m] = np.where(t.L[m] > 0.5, 0.6, 0.05)
    return t


def puetz(x, z):
    rn = lambda f, o, s: noise(np.stack([x, 0 * x + s, z], -1).reshape(-1, 3).astype("f4"), f, o).reshape(np.shape(x))
    return 0.55 * rn(0.16, 3, 2) + 0.45 * rn(0.7, 3, 3)


def backen():
    """Relief → Farbe, Normale, Rauheit und Metall. Poliert, wo Füße gehen, Grünspan und Ruß im Grund, Stein
    dazwischen"""
    lin = lambda c: np.where(c < 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    srgb = lambda c: np.where(c < 0.0031308, c * 12.92, 1.055 * np.clip(c, 1e-6, 1) ** (1 / 2.4) - 0.055)
    lade = lambda n, m: np.asarray(Image.open(TEX + f"hoehle_rock_2_{n}.png").convert(m), "f4") / 255
    sb, sh = lin(lade("base", "RGB")), lade("height", "L")
    for name, t, ziel in (("ring", ringbild(), (8192, 1024)), ("siegel", siegelbild(), (1024, 1024))):
        h, b = t.H.shape
        rund = name == "ring"
        grob = lambda f: zoom(f, (h / f.shape[0], b / f.shape[1]), order=1, grid_mode=True, mode="nearest")[
            :h, :b
        ].astype("f4")
        np.save(
            TEX + f"../../../cache/{name}_relief.npy",
            gaussian_filter(t.H, 0.05 * t.k, mode="nearest" if not rund else ("nearest", "wrap"))[::4, ::4].astype(
                "f4"
            ),
        )

        def netz(n):
            return np.meshgrid((np.arange(b // n) + 0.5) * n / t.k + t.x0, (np.arange(h // n) + 0.5) * n / t.k + t.y0)

        def welt(n):
            x, y = netz(n)
            return ((RM + y) * np.cos(x / RM - np.pi / 2), (RM + y) * np.sin(x / RM - np.pi / 2)) if rund else (x, y)

        def rau(n, f, o, s):
            x, z = welt(n)
            return grob(noise(np.stack([x, 0 * x + s, z], -1).reshape(-1, 3).astype("f4"), f, o).reshape(x.shape))

        x, z = welt(1)
        n = sb.shape[0]
        holen = lambda B, w, g: B[
            ((x * np.sin(w) + z * np.cos(w)) / g * n).astype(int) % n,
            ((x * np.cos(w) - z * np.sin(w)) / g * n).astype(int) % n,
        ]
        wahl = st(-0.12, 0.12, rau(4, 0.9, 3, 21))
        stein = holen(sb, 0.4, 2.2) * wahl[..., None] + holen(sb, 2.1, 1.7) * (1 - wahl[..., None])
        sth = holen(sh, 0.4, 2.2) * wahl + holen(sh, 2.1, 1.7) * (1 - wahl)
        del x, z
        gr, fl, fein = rau(4, 0.55, 4, 12), rau(4, 1.7, 4, 31), rau(2, 9.0, 4, 32)
        H, L = t.H, gaussian_filter(t.L, 0.7)
        weg = st(
            0.63,
            0.69,
            0.5
            + 0.42 * fl
            + 0.40 * gr
            + 0.10 * fein
            - (0.12 * np.exp(-(((netz(1)[0] - 4.2) / 3.2) ** 4)) if rund else 0),
        )
        metall = st(0.06, 0.13, H) * st(0.35, 0.7, L) * (1 - weg)
        weich = gaussian_filter(H, 0.045 * t.k)
        tal = np.clip((weich - H) * 3.2, 0, 1)
        grat = np.clip((H - weich) * 4, 0, 1)
        # Kratzer von Sohlen und Klingen
        k = Image.new("L", (b, h))
        D = ImageDraw.Draw(k)
        r_ = np.random.default_rng(8)
        for _ in range(5200 if rund else 700):
            q = r_.uniform(0, [b, h])
            w = r_.uniform(0, 2 * np.pi)
            l = r_.exponential(0.22) * t.k
            D.line([tuple(q), tuple(q + l * np.array([np.cos(w), np.sin(w)]))], fill=int(r_.uniform(60, 220)))
        kr = np.asarray(k, "f4") / 255
        glanz = np.clip(0.30 + 0.55 * grat + 0.5 * gr + 0.35 * fl + 0.18 * fein + 0.5 * kr - 1.3 * tal, 0, 1) * st(
            0.15, 0.5, H
        )
        gruen = np.clip(st(-0.02, 0.26, tal * 0.9 + 0.36 * fl - 0.20 * gr + 0.12 * fein) * (1 - 0.75 * glanz), 0, 1)
        dunkel, hell, span = (
            np.array([0.135, 0.074, 0.033], "f4"),
            np.array([0.70, 0.44, 0.185], "f4"),
            np.array([0.085, 0.19, 0.145], "f4"),
        )
        br = dunkel + (hell - dunkel) * glanz[..., None]
        br = br * (1 - gruen[..., None]) + span * (0.65 + 0.5 * fein[..., None]) * gruen[..., None]
        ruhe = np.clip(1 - 1.1 * tal - 0.55 * (1 - L), 0.22, 1)
        st_ = (
            stein
            * np.array([0.21, 0.25, 0.31], "f4")
            * (0.75 + 0.5 * fl[..., None])
            * (1 + 0.5 * weg * st(0.1, 0.3, H))[..., None]
        )
        mt = metall[..., None]
        F = (st_ * (1 - mt) + br * mt) * ruhe[..., None]
        x, z = welt(4)
        nass = grob(st(0.03, 0.22, puetz(x, z))) * (1 - st(0.45, 0.8, H))
        F *= (1 - 0.45 * nass)[..., None]
        R = (0.56 + 0.25 * (sth - 0.5)) * (1 - metall) + metall * (0.52 - 0.27 * glanz + 0.30 * gruen + 0.10 * fein)
        R = np.clip(R * (1 - nass) + 0.05 * nass, 0.05, 1)
        Me = metall * np.clip(1 - 0.85 * gruen, 0, 1) * (0.65 + 0.35 * glanz) * (1 - 0.6 * nass)
        # Höhe in Metern: was das Netz nicht trägt
        z_ = (
            0.042 * (H * (1 - 0.6 * weg) - gaussian_filter(H, 0.05 * t.k))
            + 0.010 * sth * (1 - metall)
            - 0.0009 * kr
            + 0.0010 * fein * metall
            - 0.004 * weg * st(0.05, 0.15, H)
        )
        z_ *= 1 - 0.93 * nass
        gx = np.gradient(z_, axis=1) * t.k
        gy = np.gradient(z_, axis=0) * t.k
        if rund:
            gx *= RM / (RM + t.y0 + (np.arange(h)[:, None] + 0.5) / t.k)
        N = np.stack([-gx, -gy, np.ones_like(gx)], -1)
        N /= np.linalg.norm(N, axis=-1, keepdims=True)
        ao = np.clip(1 - 1.0 * tal - 0.35 * (1 - L), 0.3, 1)

        def aus(a, art):
            q = np.stack(
                [
                    np.asarray(Image.fromarray(a[..., i].astype("f4")).resize(ziel, Image.BOX))
                    for i in range(a.shape[-1])
                ],
                -1,
            )
            if art == "norm":
                q /= np.linalg.norm(q, axis=-1, keepdims=True)
                q = q * 0.5 + 0.5
            if art == "base":
                q = srgb(q)
            q = np.clip(q * 255 + 0.5, 0, 255).astype("u1")
            f = TEX + f"hoehle_{name}_{art}.png"
            Image.fromarray(q[..., 0] if art == "height" else q).save(f + ".neu", "PNG", compress_level=3)
            os.replace(f + ".neu", f)

        aus(F, "base")
        aus(N, "norm")
        aus(np.stack([ao, R, Me], -1), "orm")
        aus(np.clip(H, 0, 1)[..., None], "height")
        print("Bild", name, ziel, "Metall", round(float(metall.mean()), 3), flush=True)


def relief(x, z, _b={}):
    """Weiches Relief für das Netz, Höhe 0…1"""
    if not _b:
        for n in ("ring", "siegel"):
            _b[n] = np.load(TEX + f"../../../cache/{n}_relief.npy")
    r = np.hypot(x, z)
    if r.max() < 3.3:
        b = _b["siegel"]
        k = b.shape[0] / (2 * SR)
        return map_coordinates(
            b, [(z.ravel() + SR) * k - 0.5, (x.ravel() + SR) * k - 0.5], order=1, mode="nearest"
        ).reshape(x.shape)
    b = _b["ring"]
    k = b.shape[1] / UM
    s = ((np.arctan2(z, x) + np.pi / 2) % (2 * np.pi)) * RM
    return map_coordinates(b, [((r - R0) * k).ravel() - 0.5, s.ravel() * k - 0.5], order=1, mode="grid-wrap").reshape(
        x.shape
    ) * ((r > R0 + 0.05) & (r < R1 - 0.05))


if __name__ == "__main__":
    backen()
