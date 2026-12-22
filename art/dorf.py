"""Blockhäuser und Kleinkram des Dorfs von Weltenflug.  python art/dorf.py [Name …]   (Brücke, Turm, Burg:
art/burg.py)"""

import sys, time, os
from figure import *
from ruine import IDENT, tube
from arena import hsh, rau, quader, bruch, schnee

ab = np.abs


def X(p):
    return p[:, 0], p[:, 1], p[:, 2]


def bx(p, lo, hi, r=0.0):
    """Quader zwischen zwei Ecken"""
    lo, hi = V(*lo), V(*hi)
    return box(p, (lo + hi) / 2, (hi - lo) / 2 - r, r)


def maser(p, ax, s=0, a=0.004):
    """Holzfasern entlang einer Achse"""
    k = [34.0, 34.0, 34.0]
    k[ax] = 1.6
    g = [120.0, 120.0, 120.0]
    g[ax] = 5.0
    return a * noise(p, V(*k), 3, seed=s) + a * 0.35 * noise(p, V(*g), 2, seed=s + 1)


def fuge(u, b, w=0.005):
    """Rille alle b Meter, 1 in der Fuge"""
    g = np.mod(u, b)
    return np.exp(-((np.minimum(g, b - g) / w) ** 2))


def tl(f, lo, hi, h, mat, col=None):
    return solid(f, lo, hi, h, IDENT, mat=mat, col=col)


def varia(a=0.5, b=0.5, f=1.3):
    def c(P, N, C):
        C[:, 2] = np.clip(a + b * noise(P, f, 2, seed=8), 0, 1)
        C[:, 1] = 0.85 * st(0.55, 0.9, N[:, 1])

    return c


# ---------------------------------------------------------------- Blockhaus
class Haus:
    """L entlang x (First), W entlang z, H Traufhöhe. Tür auf +z. fen: (Seite, u, y, Breite, Höhe), Seite v h l r"""

    def __init__(s, seed, L, W, H, steil, tuer, fen, kamin, vor=0.55, laube=None):
        s.s, s.L, s.W, s.H, s.k, s.tuer, s.fen, s.kamin, s.vor, s.laube = (
            seed,
            L,
            W,
            H,
            steil,
            tuer,
            fen,
            kamin,
            vor,
            laube,
        )
        s.first = H + W / 2 * steil
        s.c, s.n = 1 / np.hypot(1, steil), steil / np.hypot(1, steil)
        s.T = (W / 2 + vor) / s.c

    def lokal(s, p, sd, u, y):
        """Wandkoordinaten einer Öffnung: quer, hoch, nach außen"""
        a = (p[:, 0] if sd in "vh" else p[:, 2]) - u
        b = (p[:, 2] if sd in "vh" else p[:, 0]) * (1 if sd in "vr" else -1) - (s.W / 2 if sd in "vh" else s.L / 2)
        return a, p[:, 1] - y, b

    def loch(s, p):
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen + [("v", s.tuer, 1.23, 1.02, 1.95)]:
            a, v, b = s.lokal(p, sd, u, y)
            d = np.minimum(d, np.maximum(np.maximum(ab(a) - w / 2, ab(v) - h / 2), ab(b) - 0.45))
        return d

    def dach(s, p):
        """Lage zum Dach: Abstand nach außen, Strecke vom First hinunter"""
        y = p[:, 1] - s.first
        q = ab(p[:, 2])
        return y * s.c + q * s.n, q * s.c - y * s.n

    def balken(s, p):
        x, y, z = X(p)
        h = 0.265
        L, W = s.L / 2, s.W / 2
        d = np.full(len(p), 9.0, F)
        for ax, half, other, off, wand in ((x, L, z, 0.0, W), (z, W, x, 0.5, L)):
            j = np.clip(np.round((y - 0.50) / h - off), 0, np.floor((s.H - 0.42) / h - off))
            k = hsh(j, off * 7 + s.s, np.sign(other))
            wo = 0.018 * np.sin(ax * 1.7 + k * 20)
            e = np.sqrt((y - 0.50 - (j + off) * h - wo) ** 2 + (ab(other) - wand - wo * 0.6) ** 2) - 0.15 * (
                1 + 0.10 * (k - 0.5)
            )
            e = np.maximum(e, ab(ax) - half - 0.34 - 0.10 * (hsh(j, s.s + 3, np.sign(ax)) - 0.5))
            d = np.minimum(d, e + maser(p, 0 if off == 0 else 2, s.s, 0.006))
        d = np.minimum(d, np.maximum(np.maximum(ab(x) - L + 0.02, ab(z) - W + 0.02), np.maximum(0.3 - y, y - s.H)))
        return smax(np.maximum(d, -s.loch(p)), s.dach(p)[0] + 0.03, 0.02)

    def giebel(s, p):
        x, y, z = X(p)
        a, t = s.dach(p)
        u = z / 0.185 + 0.3
        i = np.floor(u)
        k = hsh(i, np.sign(x), s.s)
        d = (
            np.maximum(np.maximum(ab(ab(x) - s.L / 2) - 0.045 - 0.016 * k, a + 0.02), s.H - 0.25 - 0.12 * k - y)
            + 0.030 * fuge(z + 0.0555, 0.185, 0.006)
            + maser(p, 1, s.s + 5)
        )
        d = np.maximum(d, -s.loch(p))
        w = s.L / 2 + s.vor * 0.8
        # Ortgang, gekreuzt über dem First und als Tierkopf geschnitzt
        for sg in (-1, 1):
            q = z * sg
            aa = (y - s.first) * s.c + q * s.n
            tt = q * s.c - (y - s.first) * s.n
            bb = ab(x) - w - 0.028 * sg
            b = np.maximum(np.maximum(ab(aa + 0.02) - 0.15, ab(bb) - 0.026), np.maximum(-tt - 0.62, tt - s.T - 0.05))
            b = np.maximum(b, -(np.sqrt((aa + 0.2) ** 2 + (np.mod(tt, 0.42) - 0.21) ** 2) - 0.085) * 0.8)
            kopf = np.maximum(
                poly(
                    np.stack([0 * bb, aa, tt], 1),
                    [(0, 0.02, -0.5), (0, 0.10, -0.72), (0, 0.28, -0.80), (0, 0.30, -1.02)],
                    [0.10, 0.085, 0.075, 0.03],
                ),
                ab(bb) - 0.034,
            )
            d = np.minimum(d, smin(b, kopf, 0.03)) + 0.0015 * noise(p, 40, 2)
        for zz, r in ((0, 0.13), (s.W * 0.27, 0.11), (s.W / 2, 0.12)):
            d = np.minimum(
                d,
                np.maximum(np.sqrt((y - s.first + zz * s.k + 0.24) ** 2 + (ab(z) - zz) ** 2) - r, ab(x) - w + 0.06)
                + maser(p, 0, 4),
            )
        return d

    def rahmen(s, p):
        """Fenster, Läden, Tür, Laube"""
        x, y, z = X(p)
        d = np.full(len(p), 9.0, F)
        for sd, u, yy, w, h in s.fen:
            a, v, b = s.lokal(p, sd, u, yy)
            b = b - 0.10
            q = np.stack([a, v, b], 1)
            innen = np.maximum(ab(a) - w / 2, ab(v) - h / 2)
            e = np.maximum(
                np.maximum(np.maximum(ab(a) - w / 2 - 0.09, ab(v) - h / 2 - 0.09), ab(b) - 0.085), -innen - 0.01
            )
            e = np.minimum(e, box(q, (0, -h / 2 - 0.12, 0.06), (w / 2 + 0.17, 0.035, 0.13), 0.01))
            e = np.minimum(e, box(q, (0, h / 2 + 0.13, 0.04), (w / 2 + 0.15, 0.05, 0.11), 0.01))
            for c, l in ((a, w), (v, h)):
                n = max(2, int(round(l / 0.32)))
                g = (c / l + 0.5) * n
                e = np.minimum(
                    e, np.maximum(np.maximum(ab(g - np.round(g)) * l / n - 0.013, ab(b + 0.02) - 0.018), innen)
                )
            if w < 1.3:
                for sg in (-1, 1):
                    c = sg * (w / 2 + 0.12 + w * 0.27)
                    l = np.maximum(
                        np.maximum(ab(a - c) - w * 0.26, ab(v) - h / 2 - 0.03), ab(b - 0.10) - 0.020
                    ) + 0.010 * fuge(a - c, w * 0.13, 0.004)
                    l = np.maximum(l, 0.045 - np.sqrt((a - c) ** 2 + (v - h * 0.22) ** 2))
                    for vv in (-0.3, 0.3):
                        l = np.minimum(l, box(q, (c, vv * h, 0.13), (w * 0.25, 0.035, 0.014), 0.004))
                    e = np.minimum(e, l)
            d = np.minimum(d, e)
        a = x - s.tuer
        b = z - s.W / 2
        v = y - 1.23
        q = np.stack([a, v, b], 1)
        e = np.maximum(
            np.maximum(np.maximum(ab(a) - 0.66, ab(v - 0.05) - 1.10), ab(b - 0.06) - 0.13),
            -np.maximum(ab(a) - 0.48, v - 0.95),
        )
        t = np.maximum(np.maximum(ab(a) - 0.485, ab(v) - 0.96), ab(b) - 0.035) + 0.014 * fuge(a + 0.485, 0.194)
        for vv in (-0.62, 0.60):
            t = np.minimum(t, box(q, (0, vv, 0.045), (0.45, 0.065, 0.016), 0.004))
        t = np.minimum(t, seg(q, (-0.42, -0.56, 0.045), (0.42, 0.54, 0.045))[0] - 0.045)
        t = np.minimum(t, torus(q, (0.36, -0.02, 0.075), 0.05, 0.010, rot("x", 90)))
        d = np.minimum(d, np.minimum(e, t)) + maser(p, 1, s.s + 9, 0.003)
        if not s.laube:
            return np.minimum(
                d, bx(p, (s.tuer - 0.75, -0.1, s.W / 2 + 0.1), (s.tuer + 0.75, 0.24, s.W / 2 + 0.75), 0.02)
            )
        x0, x1, tief = s.laube
        zv = s.W / 2 + tief
        for xx in (x0, (x0 + x1) / 2 - 0.95, (x0 + x1) / 2 + 0.95, x1):
            d = np.minimum(d, box(p, (xx, 1.35, zv), (0.085, 1.35, 0.085), 0.015))
            for sg in (-1, 1):
                d = np.minimum(d, seg(p, (xx, 1.95, zv), (xx + sg * 0.42, 2.5, zv))[0] - 0.05)
        d = np.minimum(d, bx(p, (x0 - 0.3, 2.52, zv - 0.09), (x1 + 0.3, 2.70, zv + 0.09), 0.015))
        d = np.minimum(
            d, bx(p, (x0 - 0.2, 0.16, s.W / 2), (x1 + 0.2, 0.27, zv + 0.25), 0.01) + 0.012 * fuge(x, 0.21, 0.006)
        )
        d = np.minimum(d, bx(p, (s.tuer - 0.8, -0.1, zv + 0.2), (s.tuer + 0.8, 0.12, zv + 0.65), 0.02))
        gel = np.minimum(
            bx(p, (x0, 0.95, zv - 0.04), (x1, 1.04, zv + 0.04), 0.01),
            np.maximum(
                np.hypot(np.mod(x, 0.24) - 0.12, z - zv) - 0.028,
                np.maximum(np.maximum(0.27 - y, y - 1.0), np.maximum(x0 - x, x - x1)),
            ),
        )
        return np.minimum(d, np.maximum(gel, 0.87 - ab(x - s.tuer)))

    def sockel(s, p):
        x, y, z = X(p)
        d = np.maximum(np.maximum(ab(x) - s.L / 2 - 0.16, ab(z) - s.W / 2 - 0.16), np.maximum(y - 0.36, -1.1 - y))
        d, _ = quader(d, np.where(ab(z) > s.W / 2 + 0.12, x, z + 7.7), y + 3, s.s, 0.46, 0.27, 0.035)
        kx, kz = s.kamin
        kh = s.first + 0.95
        k = np.maximum(np.maximum(ab(x - kx) - 0.40, ab(z - kz) - 0.36), np.maximum(y - kh, s.H - y))
        k, _ = quader(k, np.where(ab(z - kz) > 0.33, x - kx, z + 4), y, s.s + 4, 0.34, 0.20, 0.030)
        k = np.minimum(k, bx(p, (kx - 0.48, kh - 0.02, kz - 0.44), (kx + 0.48, kh + 0.12, kz + 0.44), 0.02))
        k = np.maximum(k, -bx(p, (kx - 0.2, kh - 0.5, kz - 0.17), (kx + 0.2, kh + 1, kz + 0.17)))
        return rau(np.minimum(d, k), p, s.s, 0.014)

    def schindeln(s, p):
        x, y, z = X(p)
        a, t = s.dach(p)
        sd = np.sign(z)
        R, B = 0.27, 0.165
        j = np.floor((t + 0.02) / R)
        ft = (t + 0.02) / R - j
        u = x / B + hsh(j, sd, s.s) * 7 + 0.12 * np.sin(j * 3.1)
        i = np.floor(u)
        fu = np.minimum(u - i, 1 - u + i) * B
        k = hsh(i, j + sd * 50, s.s)
        ho = (
            0.030
            + 0.036 * ft
            + 0.018 * (k - 0.5)
            + 0.020 * (hsh(i, j, s.s + 9) - 0.5) * (u - i - 0.5)
            - 0.028 * np.exp(-((fu / 0.006) ** 2))
        )
        d = np.maximum(a - ho, -a - 0.055)
        return np.maximum(
            d * 0.8, np.maximum(ab(x) - s.L / 2 - s.vor * 0.78, t - s.T - 0.05 * (hsh(i, 5, sd) - 0.5))
        ) + maser(p, 1, s.s + 2, 0.003)

    def laubendach(s, p):
        """Vordach der Laube: gleiche Schindeln, flacher"""
        x0, x1, tief = s.laube
        x, y, z = X(p)
        m = 0.42
        c = 1 / np.hypot(1, m)
        u = z - s.W / 2
        a = (y - 3.32 + u * m) * c
        t = u / c
        j = np.floor(t / 0.27)
        i = np.floor(x / 0.165 + hsh(j, 3) * 7)
        f = x / 0.165 + hsh(j, 3) * 7 - i
        ho = (
            0.03
            + 0.036 * (t / 0.27 - j)
            + 0.018 * (hsh(i, j) - 0.5)
            - 0.028 * np.exp(-((np.minimum(f, 1 - f) * 0.165 / 0.006) ** 2))
        )
        return np.maximum(
            np.maximum(a - ho, -a - 0.05),
            np.maximum(np.maximum(x0 - 0.55 - x, x - x1 - 0.55), np.maximum(-0.1 - u, u - tief - 0.55)),
        )

    def schneedach(s, p):
        x, y, z = X(p)
        a, t = s.dach(p)
        sd = np.sign(z)
        q = np.stack([x, t, sd * 3], 1).astype(F)
        n = noise(q, 0.55, 4, 0.55, seed=s.s + 20)
        w = s.L / 2 + s.vor * 0.86 + 0.05 * noise(q, 1.8, 3, seed=s.s + 21)
        T = s.T + 0.10 + 0.10 * noise(q, 1.1, 3, seed=s.s + 22)
        dick = 0.20 + 0.10 * n + 0.03 * noise(q, 2.7, 3, seed=s.s + 23)
        kx, kz = s.kamin
        dick = (
            dick
            - 0.42 * st(1.15, 0.45, np.hypot(x - kx, (z - kz) * 1.1) + 0.2 * n)
            - 0.40 * st(0.40, 0.62, noise(q, 0.8, 3, seed=s.s + 31) + 0.25 * t / s.T)
        )
        d = np.maximum(smax(a - 0.05 - dick, smax(ab(x) - w, t - T, 0.16) + 0.02, 0.17), 0.028 - a) * 0.85
        if s.laube:
            x0, x1, tief = s.laube
            u = z - s.W / 2
            aa = (y - 3.32 + u * 0.42) * 0.922
            d = np.minimum(
                d,
                np.maximum(
                    smax(
                        aa - 0.05 - 0.17 - 0.07 * n,
                        smax(smax(x0 - 0.6 - x, x - x1 - 0.6, 0.1), np.maximum(-0.05 - u, u - tief - 0.62), 0.15),
                        0.15,
                    ),
                    0.03 - aa,
                )
                * 0.85,
            )
        return d

    def scheiben(s, p):
        d = np.full(len(p), 9.0, F)
        for sd, u, y, w, h in s.fen:
            a, v, b = s.lokal(p, sd, u, y)
            d = np.minimum(d, np.maximum(np.maximum(ab(a) - w / 2 - 0.02, ab(v) - h / 2 - 0.02), ab(b - 0.02) - 0.045))
        return d + 0.0025 * noise(p, 5, 2)

    def teile(s):
        w, t = s.L / 2 + s.vor + 0.3, s.W / 2 + s.vor + 0.35
        vz = s.W / 2 + (s.laube[2] if s.laube else 0) + 0.9

        def glas(P, N, C):
            C[:, 0] = 1
            C[:, 2] = np.clip(0.55 + 0.45 * noise(P, V(1.2, 1.6, 1.2), 3, seed=s.s), 0.1, 1)
            C[:, 1] = 0

        def weiss(P, N, C):
            C[:, 0] = C[:, 0] ** 0.5
            C[:, 1] = 0

        dachf = (lambda p: np.minimum(s.schindeln(p), s.laubendach(p))) if s.laube else s.schindeln
        return [
            tl(
                s.balken,
                (-s.L / 2 - 0.6, 0.2, -s.W / 2 - 0.6),
                (s.L / 2 + 0.6, s.H + 0.2, s.W / 2 + 0.6),
                0.0125,
                "blockholz",
                varia(0.5, 0.5, 0.9),
            ),
            tl(s.giebel, (-w, s.H - 0.6, -t - 0.3), (w, s.first + 1.2, t + 0.3), 0.0110, "balken", varia()),
            tl(
                s.rahmen,
                (-s.L / 2 - 0.4, -0.15, -s.W / 2 - 0.4),
                (s.L / 2 + 0.4, s.H + 2.5, vz),
                0.0090,
                "balken",
                varia(),
            ),
            tl(
                s.sockel,
                (-s.L / 2 - 0.4, -1.15, -s.W / 2 - 0.4),
                (s.L / 2 + 0.4, s.first + 1.3, s.W / 2 + 0.4),
                0.0125,
                "ruin",
                schnee(),
            ),
            tl(
                dachf,
                (-w, s.H - 1.3, -t - 0.2),
                (w, s.first + 0.3, max(t + 0.2, vz)),
                0.0115,
                "schindel",
                varia(0.5, 0.5, 2.0),
            ),
            tl(
                s.schneedach,
                (-w - 0.2, s.H - 1.4, -t - 0.4),
                (w + 0.2, s.first + 0.6, max(t + 0.4, vz + 0.2)),
                0.0260,
                "schneedecke",
                weiss,
            ),
            tl(
                s.scheiben,
                (-s.L / 2 - 0.2, 0.2, -s.W / 2 - 0.2),
                (s.L / 2 + 0.2, s.H + 2.4, s.W / 2 + 0.2),
                0.0300,
                "fenster",
                glas,
            ),
        ]


H0 = Haus(
    11,
    8.4,
    5.8,
    2.75,
    1.05,
    -1.3,
    [
        ("v", 1.5, 1.65, 1.0, 0.95),
        ("v", 3.1, 1.65, 0.8, 0.95),
        ("h", -2.2, 1.65, 0.9, 0.9),
        ("h", 1.6, 1.65, 1.2, 0.9),
        ("l", 0, 1.65, 1.0, 0.95),
        ("r", -0.8, 1.65, 0.9, 0.95),
        ("r", 0.0, 3.9, 0.7, 0.8),
        ("l", 0.0, 3.9, 0.7, 0.8),
    ],
    (1.9, -0.2),
)
H1 = Haus(
    23,
    5.6,
    4.8,
    2.45,
    1.18,
    1.1,
    [
        ("v", -1.2, 1.55, 1.1, 0.9),
        ("h", 0.2, 1.55, 0.9, 0.85),
        ("l", 0.3, 1.55, 0.9, 0.85),
        ("r", -0.6, 1.55, 0.8, 0.85),
        ("r", 0, 3.45, 0.6, 0.65),
    ],
    (-1.3, 0.1),
    0.5,
)
H2 = Haus(
    37,
    10.6,
    7.0,
    3.35,
    1.12,
    0,
    [
        ("v", -3.9, 1.8, 1.1, 1.1),
        ("v", -2.1, 1.8, 0.9, 1.1),
        ("v", 2.1, 1.8, 0.9, 1.1),
        ("v", 3.9, 1.8, 1.1, 1.1),
        ("h", -3.2, 1.8, 1.1, 1.0),
        ("h", 0, 1.8, 1.1, 1.0),
        ("h", 3.2, 1.8, 1.1, 1.0),
        ("l", -1.5, 1.8, 1.0, 1.0),
        ("l", 1.5, 1.8, 1.0, 1.0),
        ("r", -1.5, 1.8, 1.0, 1.0),
        ("r", 1.5, 1.8, 1.0, 1.0),
        ("l", 0, 4.7, 1.2, 1.1),
        ("r", 0, 4.7, 1.2, 1.1),
    ],
    (-2.8, 0.3),
    0.7,
    (-3.0, 3.0, 1.6),
)


# ---------------------------------------------------------------- Kleinkram
def glaslaterne(o=(0, 0, 0), s=1.0):
    o = V(*o)

    def eisen(p):
        q = (p - o) / s
        x, y, z = X(q)
        m = np.maximum(ab(x), ab(z))
        d = np.maximum(m - 0.092, ab(y - 0.02) - 0.018)
        d = np.minimum(d, np.maximum(np.maximum(ab(ab(x) - 0.075), ab(ab(z) - 0.075)) - 0.0085, ab(y - 0.15) - 0.13))
        d = np.minimum(d, np.maximum(m - 0.095 + np.maximum(y - 0.29, 0) * 0.85, np.maximum(0.275 - y, y - 0.385)))
        d = np.minimum(d, np.sqrt((np.hypot(x, y - 0.425) - 0.036) ** 2 + z * z) - 0.006)
        return np.minimum(d, np.maximum(np.maximum(m - 0.079, ab(y - 0.15) - 0.004), 0.064 - m)) * s

    def glas(p):
        q = (p - o) / s
        x, y, z = X(q)
        return np.maximum(np.maximum(ab(x), ab(z)) - 0.066, ab(y - 0.155) - 0.118) * s

    def gl(P, N, C):
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = np.clip(1.15 - ab((P[:, 1] - o[1]) / s - 0.13) * 4.5, 0.25, 1)

    b = V(0.12, 0.02, 0.12) * s
    return [
        tl(eisen, o - b, o + b + V(0, 0.46, 0) * s, 0.0026 * s, "altes_eisen", varia()),
        tl(glas, o - b, o + b + V(0, 0.28, 0) * s, 0.006 * s, "laternenglas", gl),
    ]


def laterne():
    def f(p):
        x, y, z = X(p)
        d = np.maximum(np.hypot(x + 0.02 * np.sin(y * 2), z) - 0.075 + 0.008 * y, np.maximum(y - 2.75, -0.5 - y))
        d = np.minimum(d, box(p, (0.30, 2.52, 0), (0.42, 0.045, 0.04), 0.012))
        return np.minimum(d, seg(p, (0.0, 2.05, 0), (0.42, 2.50, 0))[0] - 0.032) + maser(p, 1, 3, 0.006)

    kappe = lambda p: smax(np.hypot(p[:, 0], p[:, 2]) - 0.10, ab(p[:, 1] - 2.80) - 0.06, 0.06) + 0.01 * noise(p, 12, 2)
    k = lambda p: np.minimum.reduce(
        [
            np.sqrt((np.hypot(p[:, 0] - 0.62, p[:, 1] - y0) - 0.020) ** 2 + p[:, 2] ** 2) - 0.005
            for y0 in (2.46, 2.425, 2.39)
        ]
    )
    return [
        tl(f, (-0.15, -0.5, -0.15), (0.8, 2.8, 0.15), 0.0065, "altes_holz", varia()),
        tl(kappe, (-0.2, 2.68, -0.2), (0.2, 2.95, 0.2), 0.010, "schneedecke"),
        tl(k, (0.55, 2.34, -0.05), (0.7, 2.5, 0.05), 0.0028, "altes_eisen"),
    ] + glaslaterne((0.62, 1.93, 0))


def handlaterne():
    return glaslaterne((0, -0.44, 0), 0.82)


def zaun(s):
    r = np.random.RandomState(s)
    A = [(r.uniform(-0.03, 0.03), r.uniform(1.0, 1.25), r.uniform(-4, 4)) for _ in range(4)]
    B = [
        [
            (-1.62, y + r.uniform(-0.06, 0.06), r.uniform(-0.03, 0.03)),
            (0, y + r.uniform(-0.04, 0.04), 0.05 * r.choice([-1, 1])),
            (1.62, y + r.uniform(-0.06, 0.06), r.uniform(-0.03, 0.03)),
        ]
        for y in (0.30, 0.60, 0.90)
    ]

    def f(p):
        d = np.full(len(p), 9.0, F)
        for i, (z, h, n) in enumerate(A):
            x, y, zz = X((p - V(-1.5 + i, 0, z)) @ rot("z", n))
            d = np.minimum(d, np.maximum(np.hypot(x, zz) - 0.062, np.maximum(-0.5 - y, y - h + 0.6 * ab(x))))
        d = d + maser(p, 1, s, 0.005)
        for L in B:
            d = np.minimum(d, poly(p, L, [0.047, 0.042, 0.036]) + maser(p, 0, s + 2, 0.005))
        return d

    def weiss(p):
        d = np.minimum.reduce([poly(p - V(0, 0.040, 0), L, [0.040, 0.036, 0.030]) for L in B])
        return d + 0.05 * st(0.0, 0.45, noise(p, 3.1, 3, seed=s)) + 0.004 * noise(p, 20, 2)

    return [
        tl(f, (-1.75, -0.5, -0.2), (1.75, 1.35, 0.2), 0.0070, "altes_holz", varia()),
        tl(weiss, (-1.7, 0.2, -0.15), (1.7, 1.15, 0.15), 0.0085, "schneedecke"),
    ]


def fass():
    R = lambda y: 0.27 + 0.065 * (1 - ((y - 0.42) / 0.42) ** 2)

    def f(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        a = np.arctan2(z, x)
        d = np.maximum(r - R(y), ab(y - 0.42) - 0.42) + 0.008 * fuge(a * 0.3, np.pi / 30, 0.004)
        return np.maximum(d, -np.maximum(r - R(y) + 0.03, 0.80 - y)) + maser(p, 1, 2, 0.003)

    e = lambda p: np.minimum.reduce(
        [
            np.maximum(ab(np.hypot(p[:, 0], p[:, 2]) - 0.006 - R(y0)) - 0.006, ab(p[:, 1] - y0) - 0.022)
            for y0 in (0.07, 0.24, 0.60, 0.77)
        ]
    )
    s = lambda p: smax(np.hypot(p[:, 0], p[:, 2]) - 0.27, ab(p[:, 1] - 0.86) - 0.05, 0.07) + 0.012 * noise(p, 7, 2)
    return [
        tl(f, (-0.4, -0.02, -0.4), (0.4, 0.9, 0.4), 0.0056, "altes_holz", varia()),
        tl(e, (-0.4, 0, -0.4), (0.4, 0.85, 0.4), 0.0045, "altes_eisen"),
        tl(s, (-0.32, 0.75, -0.32), (0.32, 0.95, 0.32), 0.009, "schneedecke"),
    ]


def kiste():
    def f(p):
        x, y, z = X(p)
        b = np.maximum(np.maximum(ab(x) - 0.42, ab(z) - 0.30), ab(y - 0.27) - 0.27)
        d = b + 0.014 + 0.012 * fuge(y, 0.135, 0.004)
        n = (ab(x) > 0.345).astype(int) + (ab(z) > 0.225) + (ab(y - 0.27) > 0.205)
        return np.where(n >= 2, np.minimum(d, b), d) + maser(p, 0, 5, 0.003)

    s = lambda p: (
        smax(np.maximum(ab(p[:, 0]) - 0.42, ab(p[:, 2]) - 0.30), ab(p[:, 1] - 0.57) - 0.05, 0.07)
        + 0.014 * noise(p, 5, 2)
    )
    return [
        tl(f, (-0.5, -0.02, -0.4), (0.5, 0.62, 0.4), 0.0058, "altes_holz", varia()),
        tl(s, (-0.5, 0.48, -0.38), (0.5, 0.66, 0.38), 0.010, "schneedecke"),
    ]


def karren():
    def rad(p, z0):
        x, y, z = p[:, 0], p[:, 1] - 0.62, p[:, 2] - z0
        r = np.hypot(x, y)
        g = np.mod(np.arctan2(y, x), np.pi / 5) - np.pi / 10
        d = np.minimum(
            np.maximum(ab(r - 0.56) - 0.048, ab(z) - 0.040), np.maximum(np.hypot(g * r, z) - 0.026, r - 0.55)
        )
        return np.minimum(d, np.maximum(r - 0.11, ab(z) - 0.12))

    def f(p):
        x, y, z = X(p)
        d = np.minimum(rad(p, 0.78), rad(p, -0.78))
        d = np.minimum(d, np.maximum(np.hypot(x, y - 0.62) - 0.05, ab(z) - 0.9))
        d = np.minimum(d, bx(p, (-1.25, 0.72, -0.62), (1.25, 0.78, 0.62)) + 0.010 * fuge(z, 0.155, 0.004))
        for sz in (-1, 1):
            for yy in (0.92, 1.14):
                d = np.minimum(d, box(p, (0, yy, sz * 0.64), (1.27, 0.085, 0.018), 0.005))
            for xx in (-1.1, 0, 1.1):
                d = np.minimum(d, box(p, (xx, 1.0, sz * 0.675), (0.035, 0.30, 0.028), 0.006))
            d = np.minimum(d, seg(p, (-1.2, 0.70, sz * 0.45), (3.0, 0.42, sz * 0.34))[0] - 0.038)
        for sx in (-1, 1):
            d = np.minimum(d, box(p, (sx * 1.25, 1.0, 0), (0.018, 0.21, 0.62), 0.005))
        return d + maser(p, 0, 7, 0.003)

    e = lambda p: np.minimum(
        *[
            np.maximum(ab(np.hypot(p[:, 0], p[:, 1] - 0.62) - 0.611) - 0.007, ab(p[:, 2] - s * 0.78) - 0.043)
            for s in (-1, 1)
        ]
    )
    r = np.random.RandomState(5)
    K = [
        (
            V(
                r.uniform(-0.1, 0.1),
                0.88 + 0.17 * (i // 5) + r.uniform(0, 0.03),
                -0.46 + 0.23 * (i % 5) + 0.1 * ((i // 5) % 2),
            ),
            r.uniform(0.07, 0.105),
            r.uniform(0.8, 1.1),
        )
        for i in range(14)
    ]
    holz = lambda p: (
        np.minimum.reduce(
            [np.maximum(np.hypot(p[:, 1] - c[1], p[:, 2] - c[2]) - q, ab(p[:, 0] - c[0]) - l) for c, q, l in K]
        )
        + 0.010 * noise(p, V(3, 22, 22), 3)
    )
    s = lambda p: smax(
        np.maximum(ab(p[:, 0]) - 1.0, ab(p[:, 2]) - 0.50),
        ab(p[:, 1] - 1.30 - 0.10 * np.cos(p[:, 2] * 2.6)) - 0.07 - 0.05 * noise(p, 1.4, 3),
        0.10,
    )
    return [
        tl(f, (-1.4, -0.02, -1.0), (3.1, 1.4, 1.0), 0.0082, "altes_holz", varia()),
        tl(e, (-0.7, -0.05, -0.9), (0.7, 1.3, 0.9), 0.0060, "altes_eisen"),
        tl(holz, (-1.3, 0.75, -0.7), (1.3, 1.45, 0.7), 0.0085, "blockholz", varia()),
        tl(s, (-1.15, 1.1, -0.7), (1.15, 1.6, 0.7), 0.014, "schneedecke"),
    ]


def brunnen():
    def st1(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        d = np.maximum(ab(r - 0.86) - 0.17, np.maximum(y - 0.82, -0.4 - y))
        d, _ = quader(d, np.arctan2(z, x) * 0.85, y + 0.02, 3, 0.42, 0.27, 0.03)
        return rau(np.minimum(d, np.maximum(ab(r - 0.86) - 0.215, ab(y - 0.87) - 0.06)), p, 3, 0.014)

    def h(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        d = np.minimum.reduce([box(p, (s * 0.98, 1.25, 0), (0.075, 1.35, 0.075), 0.012) for s in (-1, 1)])
        d = np.minimum(d, np.maximum(np.hypot(y - 1.85, z) - 0.075, ab(x) - 1.18))
        d = np.minimum(d, seg(p, (1.18, 1.85, 0), (1.30, 1.55, 0.12))[0] - 0.022)
        d = np.minimum(d, box(p, (0, 2.95, 0), (1.35, 0.05, 0.05), 0.01))
        d = np.minimum(
            d,
            np.maximum(
                np.hypot(ab(z) * 0.62 + (y - 2.97) * 0.785, np.mod(x, 0.30) - 0.15) - 0.03,
                np.maximum(ab(x) - 1.3, ab(z) - 0.95),
            ),
        )
        d = np.minimum(d, np.maximum(np.hypot(y - 1.85, z) - 0.10 + 0.012 * ab(np.sin(x * 95)), ab(x) - 0.28))
        k = 0.05 * (y - 1.0)
        d = np.minimum(
            d, np.maximum(np.maximum(r - 0.14 - k, ab(y - 1.14) - 0.15), -np.maximum(r - 0.12 - k, 1.03 - y))
        )
        return np.minimum(d, np.maximum(r - 0.013, ab(y - 1.55) - 0.28)) + maser(p, 1, 6, 0.003)

    a = lambda p: (ab(p[:, 2]) * 0.62 + (p[:, 1] - 3.02) * 0.785, ab(p[:, 2]) * 0.785 - (p[:, 1] - 3.02) * 0.62)

    def d_(p):
        x = p[:, 0]
        n, t = a(p)
        j = np.floor(t / 0.20)
        u = x / 0.14 + 0.5 * (j % 2)
        i = np.floor(u)
        ho = (
            0.02
            + 0.025 * (t / 0.20 - j)
            + 0.012 * hsh(i, j)
            - 0.02 * np.exp(-((np.minimum(u - i, 1 - u + i) * 0.14 / 0.006) ** 2))
        )
        return np.maximum(np.maximum(n - ho, -n - 0.02) * 0.8, np.maximum(ab(x) - 1.42, t - 1.28))

    def s(p):
        x = p[:, 0]
        n, t = a(p)
        return (
            np.maximum(
                smax(n - 0.17 - 0.07 * noise(p, 1.1, 3, seed=4), smax(ab(x) - 1.46, t - 1.33, 0.12), 0.14), 0.03 - n
            )
            * 0.85
        )

    return [
        tl(st1, (-1.15, -0.4, -1.15), (1.15, 1.0, 1.15), 0.0095, "ruin", schnee()),
        tl(h, (-1.45, -0.1, -1.0), (1.45, 3.1, 1.0), 0.0075, "balken", varia()),
        tl(d_, (-1.5, 2.0, -1.25), (1.5, 3.15, 1.25), 0.0085, "schindel", varia()),
        tl(s, (-1.7, 2.0, -1.4), (1.7, 3.4, 1.4), 0.0170, "schneedecke"),
    ]


def sitzstamm():
    f = lambda p: np.minimum.reduce(
        [np.maximum(np.hypot(p[:, 1] - 0.36, p[:, 2]) - 0.19, ab(p[:, 0]) - 0.95)]
        + [np.maximum(np.hypot(p[:, 0] - c, p[:, 2]) - 0.14, ab(p[:, 1] - 0.08) - 0.16) for c in (-0.6, 0.6)]
    )
    g = lambda p: smax(f(p), p[:, 1] - 0.43, 0.015) + 0.008 * noise(p, V(2, 25, 25), 3)
    s = lambda p: smax(
        smax(ab(p[:, 0]) - 0.9, ab(p[:, 2]) - 0.15, 0.05), ab(p[:, 1] - 0.45) - 0.035 - 0.03 * noise(p, 2.5, 2), 0.05
    )
    return [
        tl(g, (-1.05, -0.1, -0.25), (1.05, 0.6, 0.25), 0.0070, "blockholz", varia()),
        tl(s, (-1, 0.36, -0.2), (1, 0.55, 0.2), 0.010, "schneedecke"),
    ]


def rabe():
    def f(p):
        x, y, z = X(p)
        d = smin(ell(p, (0, 0, 0), (0.055, 0.052, 0.17)), ell(p, (0, 0.022, -0.165), (0.036, 0.036, 0.048)), 0.05)
        d = smin(d, cone(p, (0, 0.018, -0.20), (0, 0.008, -0.255), 0.014, 0.002), 0.01)
        d = smin(
            d,
            np.maximum(
                np.maximum(ab(y - 0.004) - 0.006, ab(x) - 0.02 - 0.22 * (z - 0.13)),
                np.maximum(0.10 - z, z - 0.29 + 0.3 * ab(x)),
            ),
            0.02,
        )
        q = ab(x)
        hy = 0.018 + 0.10 * st(0.0, 0.30, q) - 0.07 * st(0.3, 0.62, q)
        vor = -0.075 - 0.05 * np.sin(np.clip(q / 0.3, 0, 1) * np.pi) + 0.24 * st(0.28, 0.66, q)
        hin = 0.105 - 0.02 * q - 0.030 * ab(np.sin(q * 46)) * st(0.18, 0.5, q)
        w = np.maximum(
            ab(y - hy) - 0.0065 * (1 - q * 0.9),
            np.maximum(q - 0.64, np.maximum(vor - z, z - hin - 0.10 * st(0.3, 0.6, q))),
        )
        return smin(d, w * 0.7, 0.02)

    return [tl(f, (-0.7, -0.12, -0.3), (0.7, 0.2, 0.34), 0.0042, "rabe")]


def buendel():
    r = np.random.RandomState(2)
    K = [
        (
            V(r.uniform(-0.04, 0.04), r.uniform(-0.13, 0.13), 0.20 + r.uniform(-0.09, 0.09)),
            r.uniform(0.018, 0.034),
            r.uniform(0.30, 0.40),
            rot("z", r.uniform(-4, 4)),
        )
        for _ in range(26)
    ]

    def f(p):
        Q = [((p - c) @ M, a, l) for c, a, l, M in K]
        return np.minimum.reduce(
            [np.maximum(np.hypot(q[:, 1], q[:, 2]) - a, ab(q[:, 0]) - l) for q, a, l in Q]
        ) + 0.004 * noise(p, V(4, 40, 40), 2)

    s = lambda p: np.minimum.reduce(
        [
            np.maximum(
                ab(np.sqrt((p[:, 1] / 1.25) ** 2 + (p[:, 2] - 0.20) ** 2) - 0.135) - 0.008, ab(p[:, 0] - x) - 0.014
            )
            for x in (-0.2, 0.2)
        ]
    )
    return [
        tl(f, (-0.5, -0.22, 0), (0.5, 0.22, 0.4), 0.0045, "balken"),
        tl(s, (-0.25, -0.22, 0), (0.25, 0.22, 0.4), 0.0045, "grip"),
    ]


def stab():
    return [
        tl(
            lambda p: (
                smin(
                    np.maximum(
                        np.hypot(p[:, 0] + 0.012 * np.sin(p[:, 1] * 5), p[:, 2] + 0.01 * np.cos(p[:, 1] * 4)) - 0.017,
                        np.maximum(-1.15 - p[:, 1], p[:, 1] - 0.62),
                    ),
                    ell(p, (0, 0.63, 0), (0.032, 0.05, 0.032)),
                    0.02,
                )
                + maser(p, 1, 2, 0.003)
            ),
            (-0.08, -1.2, -0.08),
            (0.08, 0.72, 0.08),
            0.0040,
            "balken",
        )
    ]


J = dict(
    haus2=H2.teile,
    haus0=H0.teile,
    haus1=H1.teile,
    laterne=laterne,
    handlaterne=handlaterne,
    zaun0=lambda: zaun(3),
    zaun1=lambda: zaun(8),
    fass=fass,
    kiste=kiste,
    karren=karren,
    brunnen=brunnen,
    sitzstamm=sitzstamm,
    rabe=rabe,
    buendel=buendel,
    stab=stab,
)


def lauf(J, jobf):
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in J if not A or n in A]
    with mp.Pool(min(int(os.environ.get("KERNE", 7)), len(L))) as p:
        for n, t, k in p.imap_unordered(jobf, L):
            print("  %-10s %.0f s  %d Dreiecke" % (n, t, k), flush=True)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)


if __name__ == "__main__":
    lauf(J, job)
