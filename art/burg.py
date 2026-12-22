"""Steinbrücke, Wachturm und Burg von Weltenflug.  python art/burg.py [Name …]"""

from dorf import *
from dorf import lauf
from plan import BRUECKE, bruecke_y


# ---------------- Brücke: Bogen über dem Eis, Länge entlang x, y = 0 auf Straßenhöhe
def bruecke():
    Lh = BRUECKE[2] + 1.6
    deckh = lambda x: bruecke_y(x + BRUECKE[0])

    def f(p):
        x, y, z = X(p)
        deck = deckh(x)
        hx = ab(x) - Lh
        r = np.hypot(x, (y + 2.75) * 1.62)
        bog = r - 5.35
        d = np.maximum(np.maximum(hx, ab(z) - 2.25), -4.2 - y)
        d, _ = quader(d, np.where(ab(z) > 2.2, x, z + 3), y, 5, 0.60, 0.33, 0.032)
        d = np.maximum(np.maximum(d, y - deck), -bog)
        w = np.arctan2((y + 2.75) * 1.62, x) * 180 / np.pi / 7.2
        i = np.floor(w)
        fr = np.minimum(w - i, 1 - w + i) * 0.65
        ring = (
            np.maximum(ab(bog - 0.24) - 0.24, ab(z) - 2.33)
            + 0.032 * np.exp(-((fr / 0.014) ** 2))
            + (hsh(i, np.sign(z)) - 0.5) * 0.03
        )
        d = np.minimum(d, np.maximum(ring, -3.9 - y))
        for sx in (-1, 1):
            d = smin(
                d, np.maximum((ab(x - sx * 6.6) + ab(z) * 0.62) - 2.75, np.maximum(y + 0.65, -4.2 - y)) * 0.8, 0.03
            )  # Eisbrecher
        q = ab(z) - 2.06
        br = np.maximum(np.maximum(ab(q) - 0.19, hx), np.maximum(deck - 0.2 - y, y - deck - 0.72))
        br, _ = quader(br, x, y - deck, 9, 0.72, 0.36, 0.028)
        kap = np.maximum(np.maximum(ab(q) - 0.265, hx - 0.05), ab(y - deck - 0.77) - 0.075) + 0.022 * fuge(
            x, 0.95, 0.012
        )
        d = np.minimum(d, np.minimum(br, kap))
        u = ab(x) - Lh + 0.1
        d = np.minimum(d, np.maximum(np.maximum(ab(u), ab(q)) - 0.34, np.maximum(y - 1.25, -1 - y)))
        d = np.minimum(d, np.maximum(np.maximum(ab(u), ab(q)) * 0.72 + (y - 1.25) * 0.69 - 0.30, 1.2 - y))
        return rau(d, p, 61, 0.017)

    def pflaster(p):
        x, y, z = X(p)
        j = np.floor(x / 0.31)
        u = z / 0.36 + 0.5 * (j % 2)
        i = np.floor(u)
        e = np.minimum(np.minimum(x / 0.31 - j, 1 - x / 0.31 + j) * 0.31, np.minimum(u - i, 1 - u + i) * 0.36)
        return np.maximum(
            np.maximum(
                ab(y - deckh(x) - 0.02) - 0.05 + 0.05 * np.exp(-((e / 0.03) ** 2)) + 0.02 * (hsh(i, j) - 0.5),
                ab(z) - 1.86,
            ),
            ab(x) - Lh,
        ) + 0.004 * noise(p, 9, 3)

    r = np.random.RandomState(3)
    Z = []
    for k in range(46):
        sg = r.choice([-1, 1])
        a = r.uniform(0.5, 2.64)
        Z.append(
            (
                5.2 * np.cos(a),
                -2.75 + 5.2 * np.sin(a) / 1.62,
                r.uniform(0.25, 1.0) * np.sin(a),
                sg * r.uniform(1.5, 2.3),
                r.uniform(0.03, 0.06),
            )
        )
    zapf = lambda p: (
        np.minimum.reduce([cone(p, (a, b + 0.1, z), (a, b - l, z), q, 0.004) for a, b, l, z, q in Z])
        + 0.004 * np.sin(p[:, 1] * 50 + noise(p, 5) * 3)
    )
    sn = lambda P, N, C: C.__setitem__((slice(None), 1), st(0.45, 0.85, N[:, 1] + noise(P, 2, 3, seed=9) * 0.3) * 0.95)
    return [
        tl(f, (-Lh - 0.4, -4.2, -2.9), (Lh + 0.4, 2.4, 2.9), 0.0170, "ruin", sn),
        tl(
            pflaster,
            (-Lh, -0.3, -1.95),
            (Lh, 1.3, 1.95),
            0.0120,
            "stein",
            lambda P, N, C: C.__setitem__(
                (slice(None), 1), 0.8 * st(-0.1, 0.35, noise(P, 1.1, 4, seed=2) + 0.45 * st(0.6, 1.7, ab(P[:, 2])))
            ),
        ),
        tl(zapf, (-5.6, -2.7, -2.5), (5.6, 0.9, 2.5), 0.0080, "ice"),
    ]


# ---------------------------------------------------------------- Türme
def rundturm(p, c, R, y0, y1, s, cu=0.62, cy=0.40):
    x, y, z = p[:, 0] - c[0], p[:, 1], p[:, 2] - c[1]
    r = np.hypot(x, z)
    w = np.arctan2(z, x)
    d = np.maximum(r - R * (1 + 0.10 * st(y0 + 4, y0, y)), np.maximum(y0 - y, y - y1))
    d, _ = quader(d, w * R, y, s, cu, cy, 0.035)
    kr = np.maximum(ab(r - R - 0.10) - 0.42, ab(y - y1 + 0.15) - 0.35) + 0.16 * st(
        -0.1, 0.3, np.cos(w * round(R * 5))
    ) * (y < y1 - 0.1)
    n = max(6, round(R * 2.2))
    ring = np.maximum(ab(r - R - 0.18) - 0.28, np.maximum(y1 - y, y - y1 - 1.5))
    return np.minimum(
        np.minimum(d, kr),
        np.maximum(
            ring, -np.maximum(ab(np.mod(w / (2 * np.pi) * n, 1) - 0.5) * 2 * np.pi * R / n - 0.42, y1 + 0.75 - y)
        ),
    )


def spitzdach(p, c, R, y0, h):
    x, y, z = p[:, 0] - c[0], p[:, 1] - y0, p[:, 2] - c[1]
    k = np.clip(1 - y / h, 0, 1)
    return np.maximum((np.hypot(x, z) - R * k**0.92) * 0.9, np.maximum(-y, y - h))


def turm():
    f = lambda p: rau(
        np.maximum(rundturm(p, (0, 0), 3.0, -3, 11.2, 3), -box(p, (0, 1.1, 3.0), (0.55, 1.25, 0.9))), p, 5, 0.02
    )

    def h(p):
        t = box(p, (0, 1.05, 2.75), (0.52, 1.22, 0.06), 0.01) + 0.015 * fuge(p[:, 0], 0.21, 0.006)
        return np.minimum.reduce(
            [box(p, (a * 2.0, 13.0, b * 2.0), (0.13, 1.9, 0.13), 0.02) for a in (-1, 1) for b in (-1, 1)] + [t]
        ) + maser(p, 1, 3, 0.005)

    def dach(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        v = y - 14.7
        k = np.clip(1 - v / 3.6, 0, 1)
        t = v / 0.30
        j = np.floor(t)
        i = np.floor(np.arctan2(z, x) * 24 / np.pi + 0.5 * (j % 2))
        return np.maximum((r - 3.6 * k**0.94) * 0.72 - 0.030 * (1 - t + j) - 0.02 * (hsh(i, j) - 0.5), -v)

    def s(p):
        x, y, z = X(p)
        r = np.hypot(x, z)
        k = np.clip(1 - (y - 14.7) / 3.6, 0, 1)
        a = (r - 3.6 * k**0.94) * 0.72
        return np.maximum(
            smax(
                a - 0.19 - 0.12 * noise(p, 0.5, 4, seed=6) + 0.35 * st(0.35, 0.6, noise(p, 0.45, 3, seed=12)),
                14.70 - y,
                0.1,
            ),
            0.03 - a,
        )

    def g(P, N, C):
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = 0.8

    fe = lambda p: np.minimum.reduce(
        [
            box(p @ rot("y", w), (0, yy, 2.99), (0.20, 0.45, 0.06))
            for w, yy in ((40, 5), (-60, 7.5), (170, 6.2), (110, 9))
        ]
    )
    return [
        tl(f, (-3.9, -3, -3.9), (3.9, 12.9, 3.9), 0.0210, "ruin", schnee()),
        tl(h, (-2.4, -0.3, -2.4), (2.4, 15, 3.0), 0.0130, "balken", varia()),
        tl(dach, (-3.8, 14.5, -3.8), (3.8, 18.5, 3.8), 0.0190, "schindel", varia()),
        tl(s, (-4.1, 14.5, -4.1), (4.1, 19, 4.1), 0.0360, "schneedecke"),
        tl(fe, (-3.4, 4, -3.4), (3.4, 10, 3.4), 0.03, "fenster", g),
    ]


# ---------------------------------------------------------------- Burg. Türme: x, z, Radius, Fuß, Kranz, Dachhöhe
BT = [
    (-17, 13, 3.6, -9, 15, 8.5),
    (17, 12, 3.9, -9, 13, 8.0),
    (-16, -14, 3.4, -8, 18, 9),
    (16, -14, 4.2, -8, 22, 11),
    (-4.6, 17.5, 2.6, -8, 11.5, 6),
    (4.6, 17.5, 2.6, -8, 11.5, 6),
    (-6, -7, 4.6, -4, 33, 14),
    (14, -4, 2.4, -4, 25, 9),
]
MA = [
    ((-17, 13), (-4.6, 17.5)),
    ((17, 12), (4.6, 17.5)),
    ((-17, 13), (-16, -14)),
    ((17, 12), (16, -14)),
    ((-16, -14), (16, -14)),
]


def ziegel(p):
    """Schieferreihen, um jeden Turm und auf dem Palas"""
    x, y, z = X(p)
    i = np.argmin(np.stack([np.hypot(x - c[0], z - c[1]) - c[2] for c in BT]), 0)
    cx, cz = np.array([c[0] for c in BT])[i], np.array([c[1] for c in BT])[i]
    r = np.maximum(np.hypot(x - cx, z - cz), 0.3)
    j = np.floor(-y / 0.55)
    f = -y / 0.55 - j
    pal = (ab(x - 5) < 8.2) & (ab(z + 4) < 5.4) & (r > 4.75)
    n = np.maximum(6, np.round(r * 2 * np.pi / 0.62))
    u = np.where(pal, x / 0.6, np.arctan2(z - cz, x - cx) / (2 * np.pi) * n) + 0.5 * (j % 2)
    k = np.floor(u)
    g = np.minimum(u - k, 1 - u + k) * 0.6
    return 0.075 * f + 0.05 * (hsh(k, j) - 0.5) - 0.05 * np.exp(-((g / 0.05) ** 2))


def burg():
    def f(p):
        x, y, z = X(p)
        d = np.minimum.reduce(
            [rundturm(p, (cx, cz), R, a, b, i + 3, 1.1, 0.62) for i, (cx, cz, R, a, b, _) in enumerate(BT)]
        )
        for i, (a, b) in enumerate(MA):
            a, b = np.array(a, F), np.array(b, F)
            l = np.linalg.norm(b - a)
            t = (b - a) / l
            u = (x - a[0]) * t[0] + (z - a[1]) * t[1]
            v = (z - a[1]) * t[0] - (x - a[0]) * t[1]
            ul = ab(u - l / 2) - l / 2
            m = np.maximum(np.maximum(ul, ab(v) - 1.1 - 0.05 * np.maximum(3 - y, 0)), np.maximum(-9 - y, y - 8.2))
            m, _ = quader(m, u, y, 20 + i, 1.2, 0.62, 0.045)
            br = np.maximum(np.maximum(ul, ab(ab(v) - 1.0) - 0.28), np.maximum(8 - y, y - 9.6))
            br = np.maximum(br, -np.maximum(ab(np.mod(u, 2.4) - 1.2) - 0.42, 8.95 - y))
            m = np.minimum(m, br)
            m = np.maximum(
                m, -np.maximum(np.maximum(ab(np.mod(u, 7.0) - 3.5) - 0.16, ab(y - 4.6) - 0.75), ab(ab(v) - 1.2) - 0.6)
            )
            d = np.minimum(d, m)
        t = np.maximum(np.maximum(ab(x) - 3.2, ab(z - 17.5) - 2.0), np.maximum(-9 - y, y - 10.4))
        t, _ = quader(t, np.where(ab(z - 17.5) > 1.9, x, z), y, 40, 1.1, 0.62, 0.045)
        t = np.maximum(
            t, -np.maximum(np.maximum(np.hypot(ab(x) + 1.2, np.maximum(y - 2.6, 0)) - 2.9, 15.9 - z), -0.4 - y)
        )
        zi = np.maximum(ab(x) - 3.4, ab(z - 17.5) - 2.2)
        zi = np.maximum(np.maximum(zi, -0.45 - zi), np.maximum(10.3 - y, y - 11.7))
        zi = np.maximum(zi, -np.maximum(ab(np.mod(np.where(ab(z - 17.5) > 1.75, x, z), 1.7) - 0.85) - 0.38, 11.0 - y))
        d = np.minimum(d, np.minimum(t, zi))
        q = np.maximum(np.maximum(ab(x - 5) - 8.0, ab(z + 4) - 4.6), np.maximum(-3 - y, y - 14.5))
        q, _ = quader(q, np.where(ab(z + 4) > 4.5, x, z), y, 60, 1.1, 0.62, 0.045)
        q = np.maximum(
            q,
            -np.maximum(
                np.maximum(ab(np.mod(x - 5, 2.6) - 1.3) - 0.48, ab(y - 10.2) - 1.35), ab(ab(z + 4) - 4.6) - 0.35
            ),
        )  # Palas
        gi = np.maximum(np.maximum(ab(ab(x - 5) - 7.6) - 0.45, (y - 14.5) + ab(z + 4) * 1.45 - 6.9), 14 - y) * 0.6
        d = np.minimum(d, np.minimum(q, gi))
        d = np.minimum(d, np.maximum(np.maximum(ab(x) - 15, ab(z) - 12), ab(y + 4.5) - 4.0))
        return d + 0.05 * noise(p, 0.9, 3, seed=2) + 0.02 * noise(p, 4, 3, seed=3)

    def dach(p):
        x, y, z = X(p)
        s = np.maximum(np.maximum(ab(x - 5) - 7.9, ((y - 14.4) + ab(z + 4) * 1.45 - 7.3) * 0.57), 14.3 - y)
        return np.minimum.reduce(
            [spitzdach(p, (cx, cz), R + 0.05, b + 0.4, h) for cx, cz, R, _, b, h in BT] + [s]
        ) * 0.95 - ziegel(p)

    def sn(p):
        d = dach(p)
        return np.maximum(
            d - 0.20 - 0.22 * noise(p, 0.35, 4, seed=5) + 0.55 * st(0.25, 0.55, noise(p, 0.22, 3, seed=8)), 0.05 - d
        )

    r = np.random.RandomState(8)
    FE = [
        (cx, cz, R, rot("y", r.uniform(-75, 75)), r.uniform(max(a, 0) + 4, b - 2))
        for cx, cz, R, a, b, _ in BT
        for k in range(9 if R > 4 else 5)
    ]

    def fe(p):
        x, y, z = X(p)
        d = np.maximum(
            np.maximum(ab(np.mod(x - 5, 2.6) - 1.3) - 0.40, ab(y - 10.2) - 1.25),
            np.maximum(ab(ab(z + 4) - 4.42) - 0.06, ab(x - 5) - 7.5),
        )
        for cx, cz, R, M, yy in FE:
            d = np.minimum(d, box((p - V(cx, yy, cz)) @ M, (0, 0, R + 0.02), (0.24, 0.62, 0.09)))
        return d

    def g(P, N, C):
        C[:, 0] = 1
        C[:, 1] = 0
        C[:, 2] = np.clip(0.6 + 0.6 * noise(P, 0.4, 2, seed=2), 0.15, 1)

    return [
        tl(f, (-23, -9, -20), (23, 36, 22), 0.0700, "burgstein", schnee(0.5, 0.9, 1.0)),
        tl(dach, (-22, 11, -19), (22, 48, 21), 0.0480, "burgdach", varia(0.5, 0.5, 0.8)),
        tl(sn, (-23, 11, -20), (23, 49, 22), 0.0900, "schneedecke"),
        tl(fe, (-23, 3, -20), (23, 34, 22), 0.0600, "fenster", g),
    ]


J = dict(burg=burg, bruecke=bruecke, turm=turm)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)


if __name__ == "__main__":
    lauf(J, job)
