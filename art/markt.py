"""Marktstände und was in einem Dorf herumsteht, mit allem Krummen und Abgenutzten: verzogene Pfosten, Stricke,
geflickte Plane, Körbe, Brot, Krüge.
python art/markt.py [Name …]"""

from dorf import *
from dorf import tl, bx, maser, fuge, varia, lauf, ab, X, glaslaterne

N9 = lambda p: np.full(len(p), 9.0, F)


def viele(p, L, nah=0.35, start=9.0):
    """Kleinster Abstand über viele kleine Formen. L: (Mitte, Radius, f(q)); gerechnet wird nur in der Nähe"""
    d = np.full(len(p), start, F)
    for c, r, f in L:
        q = p - np.asarray(c, F)
        m = (ab(q) < r + nah).all(1)
        if m.any():
            d[m] = np.minimum(d[m], f(q[m]))
    return d


def stange(p, a, b, r, s, krumm=0.02):
    """Geschälter Stamm: krumm, mit Astansätzen und Trockenrissen. Fern davon reicht der grobe Abstand"""
    d = seg(p, a, b)[0] - r - krumm * 1.7
    m = d < 0.035
    if m.any():
        d[m] = stange_(p[m], a, b, r, s, krumm)
    return d


def stange_(p, a, b, r, s, krumm):
    a, b = np.asarray(a, F), np.asarray(b, F)
    g = b - a
    L = np.linalg.norm(g)
    R = look(g / L)
    q = (p - a) @ R
    y = q[:, 1]
    t = np.clip(y / L, 0, 1)
    x = q[:, 0] - krumm * np.sin(t * np.pi * (1 + s % 2)) * (1 if s % 3 else -1)
    z = q[:, 2] - krumm * 0.6 * np.sin(t * 4 + s)
    w = np.arctan2(z, x)
    d = np.hypot(x, z) - r * (1.06 - 0.16 * t) - 0.05 * r * np.sin(w * 3 + s + y * 2)
    for i in range(3):
        h = L * (hsh(i, s) * 0.8 + 0.1)
        d = d - 0.22 * r * np.exp(
            -(((y - h) / (0.55 * r)) ** 2 + (np.angle(np.exp(1j * (w - hsh(s, i) * 6))) / 0.45) ** 2)
        )
    for i in range(2):
        d = d + 0.16 * r * np.exp(
            -((np.angle(np.exp(1j * (w - hsh(s, i + 5) * 6 - 0.25 * np.sin(y * 3)))) / 0.05) ** 2)
        ) * st(-0.2, 0.3, np.sin(y * (2 + i) + s))
    return np.maximum(d * 0.9, np.maximum(-y, y - L) + 0.02 * np.sin(w * 2 + s)) + maser(q, 1, s, 0.0022)


def strick(p, c, ax, r, n=5, t=0.0085):
    """n Windungen Seil um eine Achse"""
    q = (p - np.asarray(c, F)) @ look(ax)
    w = np.arctan2(q[:, 2], q[:, 0])
    y = q[:, 1] - t * 2.05 * w / (2 * np.pi) * 0
    k = np.clip(np.round(y / (2 * t)), -(n - 1) / 2, (n - 1) / 2)
    rr = np.hypot(q[:, 0], q[:, 2]) - r - 0.0025 * np.sin(k * 7)
    return np.hypot(rr, y - k * 2 * t) - t * (1 + 0.13 * np.sin(w * 16 + k * 2))


def bretter(p, x0, x1, B, dick, s):
    """Bohlen quer: B = (Mitte z, halbe Breite, Höhe, Kippung, Verlängerung links/rechts)"""
    d = N9(p)
    for i, (z, b, y, k, l, r) in enumerate(B):
        q = p - V(0, y, z)
        yy = q[:, 1] - k * q[:, 2] - 0.010 * np.sin(q[:, 0] * 1.4 + i * 2) - 0.35 * (q[:, 2] / 1.0) ** 2 * 0.3
        e = np.maximum(
            np.maximum(ab(q[:, 2] + 0.006 * np.sin(q[:, 0] * 3 + i)) - b, ab(yy) - dick),
            np.maximum(x0 - l - q[:, 0], q[:, 0] - x1 - r) + 0.012 * noise(q, V(1, 60, 60), 2, seed=i),
        )
        m = (e < 0.02) & (e < d + 0.02)
        e = e.astype(F)
        e[m] += maser(q[m], 0, s + i, 0.0032)
        d = np.minimum(d, e)
    return d


# ---------------------------------------------------------------- Waren
def apfel(r):
    return lambda q: np.maximum(
        ell(q, (0, 0, 0), (r, r * 0.90, r))
        + 0.30 * r * np.exp(-((np.hypot(q[:, 0], q[:, 2]) / (0.30 * r)) ** 2)) * (q[:, 1] > 0)
        + 0.018 * r * np.sin(5 * np.arctan2(q[:, 2], q[:, 0])),
        -9,
    )


def brot(L, a, s):
    M = rot("y", a)

    def f(q):
        q = q @ M
        x, y, z = X(q)
        d = ell(q, (0, 0, 0), (L, L * 0.38, L * 0.46)) + 0.004 * noise(q, 22, 3, seed=s)
        u = x + 0.45 * z
        k = np.mod(u, L * 0.42) - L * 0.21
        return np.maximum(d + 0.020 * np.exp(-((k / 0.011) ** 2)) * (y > 0.01), -y - L * 0.24)

    return f


def kaese(r, h, a):
    def f(q):
        x, y, z = X(q)
        d = smax(np.hypot(x, z) - r, ab(y) - h, 0.02)
        w = np.angle(np.exp(1j * (np.arctan2(z, x) - a)))
        return np.maximum(d, -np.maximum(ab(w) * np.hypot(x, z) - 0.42 * np.hypot(x, z), -1) * 0.8)

    return f


def krug(h, s):
    def f(q):
        x, y, z = X(q)
        t = np.clip(y / h, 0, 1)
        R = h * np.interp(t, [0, 0.1, 0.4, 0.72, 0.84, 0.93, 1], [0.24, 0.30, 0.39, 0.27, 0.17, 0.17, 0.21]).astype(F)
        r = np.hypot(x, z)
        d = np.maximum(ab(r - R + 0.012) - 0.012, np.maximum(-y, y - h)) * 0.8
        d = np.minimum(d, np.maximum(r - R, ab(y - 0.01) - 0.012))
        w = np.arctan2(z, x)
        d = d - 0.0025 * np.sin(y * 150) * 0.5
        e = (
            np.sqrt(
                (np.sqrt((np.hypot((x * np.cos(s) + z * np.sin(s)) - h * 0.30, y - h * 0.70)) ** 2 + 1e-6) - h * 0.15)
                ** 2
                + (-x * np.sin(s) + z * np.cos(s)) ** 2
            )
            - h * 0.028
        )
        return np.minimum(d, np.maximum(e, R - 0.004 - r))

    return f


def korb(r, h):
    """Geflochtener Korb"""

    def f(q):
        x, y, z = X(q)
        w = np.arctan2(z, x)
        R = r * (0.80 + 0.20 * np.clip(y / h, 0, 1))
        j = y / 0.021
        k = np.floor(j)
        fl = np.sin(w * 13 + np.pi * (k % 2))
        d = np.sqrt((np.hypot(x, z) - R - 0.0085 * fl) ** 2 + ((j - k - 0.5) * 0.021) ** 2) - 0.0112
        d = np.maximum(d, np.maximum(-y, y - h))
        d = np.minimum(d, np.sqrt((np.hypot(x, z) - R) ** 2 + (y - h) ** 2) - 0.0150 - 0.003 * np.sin(w * 42 + y * 90))
        return np.minimum(d, np.maximum(np.hypot(x, z) - R, ab(y - 0.012) - 0.01))

    return f


def kohl(r, s):
    def f(q):
        w = np.arctan2(q[:, 2], q[:, 0])
        d = ln(q) - r
        k = 0

    def g(q):
        w = np.arctan2(q[:, 2], q[:, 0])
        e = np.arcsin(np.clip(q[:, 1] / np.maximum(ln(q), 1e-4), -1, 1))
        d = ln(q) - r * (0.93 + 0.07 * np.sin(w * 2.5 + s + e * 3) + 0.10 * ab(np.sin(w * 1.5 + s)) * st(0.9, -0.3, e))
        return (
            d
            + 0.010 * np.exp(-((np.sin(w * 5 + s + 2 * e) / 0.10) ** 2))
            - 0.006 * ab(np.sin(w * 31 + 5 * np.sin(e * 4))) * st(1.1, 0.2, e)
        )

    return g


def tuchbahn(s, breit, tief, ho, hu, zug):
    """Plane, die zwischen den Stangen durchhängt: Falten laufen zu den Bindestellen, Saum ist ausgefranst"""
    r = np.random.RandomState(s)
    a = r.uniform(0, 9, 8)
    knoten = [(0, 0), (0.33, 0), (0.66, 0), (1, 0), (0, 1), (0.33, 1), (0.66, 1), (1, 1)]

    def pos(u, v):
        x = (u - 0.5) * breit
        z = tief * (0.5 - v)
        y = ho + (hu - ho) * v
        dl = np.sin(np.pi * np.clip(np.mod(u * 3, 1.0001), 0, 1))
        y = y - zug * (
            0.55 * np.sin(np.pi * v) * (0.7 + 0.3 * np.sin(u * np.pi * 3 + a[0]))
            + 0.40 * dl * (np.exp(-v / 0.14) + np.exp(-(1 - v) / 0.14)) * 0.5
        )
        for i, (ku, kv) in enumerate(knoten):
            du, dv = (u - ku) * breit, (v - kv) * tief
            q = np.hypot(du, dv) + 0.03
            w = np.arctan2(dv, du)
            y = y + 0.030 * np.sin(w * 11 + a[i]) * np.exp(-q / 0.38) * st(0, 0.12, q)
        y = (
            y
            + 0.012 * np.sin(u * 38 + 3 * np.sin(v * 5 + a[1])) * np.sin(v * np.pi)
            + 0.006 * np.sin(v * 46 + 4 * np.sin(u * 6 + a[2]))
        )
        ueber = np.maximum(0, 0.075 - v) / 0.075
        y = y - 0.17 * ueber * (1 + 0.25 * np.sin(u * 31 + a[3]))
        z = z - (0.10 * ueber**2) + 0.03 * ueber * np.sin(u * 44 + a[4])
        return np.stack([x + 0.02 * np.sin(v * 7 + a[5]), y, z], 1)

    P, N, T, uv, u, v = cloth(
        pos, 420, 340, 0.005, (breit, tief), s, lambda u: 0.985 + 0.012 * np.sin(u * 130 + a[6]) * np.sin(u * 47)
    )
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    C[:, 2] = np.clip(0.5 + 0.35 * noise(P, 1.7, 4, seed=s), 0, 1)
    for i in range(4):
        cu, cv = r.uniform(0.1, 0.9), r.uniform(0.15, 0.85)
        m = np.maximum(ab((u - cu) * breit + 0.2 * (v - cv)), ab((v - cv) * tief)) - r.uniform(0.07, 0.14)
        C[m < 0, 2] = r.choice([0.05, 0.95])
        C[ab(m) < 0.008, 0] = 0.35  # Flicken mit Naht
    c = P[T].mean(1)
    loch = noise(c, 4.2, 4, 0.6, seed=s + 3) > 0.47
    return pos, P, N, T[~loch], uv, C, u, v


def stand(s):
    r = np.random.RandomState(s)
    essen = s % 2 == 0
    W = 1.55
    PF = [
        (
            (sx * W + r.uniform(-0.05, 0.05), -0.35, sz * 0.88 + r.uniform(-0.04, 0.04)),
            (
                sx * W + r.uniform(-0.07, 0.07),
                2.62 + r.uniform(0, 0.22) if sz > 0 else 2.28 + r.uniform(0, 0.18),
                sz * 0.88 + r.uniform(-0.05, 0.05),
            ),
            r.uniform(0.050, 0.062),
        )
        for sx in (-1, 1)
        for sz in (1, -1)
    ]
    QU = [
        ((-W - 0.35, 2.50, 0.95), (W + 0.28, 2.47, 0.97), 0.042),
        ((-W - 0.22, 2.13, -0.80), (W + 0.38, 2.17, -0.82), 0.040),
        ((-W - 0.05, 2.58, 1.12), (-W + 0.02, 2.10, -1.1), 0.036),
        ((W + 0.06, 2.54, 1.14), (W - 0.02, 2.13, -1.05), 0.036),
        ((-W, 0.82, 1.0), (-W, 0.79, -1.06), 0.040),
        ((W, 0.80, 1.02), (W, 0.82, -1.02), 0.040),
        ((-W - 0.12, 0.30, -0.86), (W + 0.1, 1.35, -0.90), 0.028),
    ]
    B = []
    z = 0.06
    while z < 1.05:
        b = r.uniform(0.065, 0.105)
        B.append(
            (
                z + b,
                b - 0.004,
                0.885 + r.uniform(-0.006, 0.006),
                r.uniform(-0.05, 0.05),
                r.uniform(0.02, 0.22),
                r.uniform(0.02, 0.22),
            )
        )
        z += 2 * b + r.uniform(0.003, 0.014)
    V_ = [
        (r.uniform(-0.02, 0.02) + x, r.uniform(-0.05, 0.05), r.uniform(0.0, 0.05), r.uniform(0.055, 0.095))
        for x in np.arange(-1.45, 1.5, 0.185)
        if r.rand() > 0.12
    ]

    def holz(p):
        d = N9(p)
        for i, (a, b, q) in enumerate(PF + QU):
            d = np.minimum(d, stange(p, a, b, q, i + s * 7, 0.03))
        d = np.minimum(d, bretter(p, -W, W, B, 0.019, s))
        for i, (x, k, y0, b) in enumerate(V_):
            q = (p - V(x, 0.42, 1.03)) @ rot("z", k * 57)
            e = np.maximum(
                np.maximum(ab(q[:, 0]) - b, ab(q[:, 2]) - 0.012),
                ab(q[:, 1] - y0) - 0.42 + 0.02 * np.sin(q[:, 0] * 60 + i),
            )
            m = e < 0.02
            e = e.astype(F)
            e[m] += maser(q[m], 1, i, 0.003)
            d = np.minimum(d, e)
        return d

    nagel = lambda p: viele(
        p,
        [
            ((x, y, z_), 0.02, lambda q: np.maximum(ln(q * V(1, 1.6, 1)) - 0.0085, -9))
            for x in (-W, W)
            for z_, b, y, *_ in [(c[0], c[1], c[2] + 0.021) for c in B]
        ]
        + [
            ((x + dx, 0.74, 1.044), 0.02, lambda q: ln(q * V(1, 1, 1.6)) - 0.008)
            for x, *_ in V_
            for dx in (-0.03, 0.03)
        ],
        0.10,
    )

    def seile(p):
        d = N9(p)
        for (a, b, q), (sx, sz) in zip(PF, ((-1, 1), (-1, -1), (1, 1), (1, -1))):
            y = 2.49 if sz > 0 else 2.15
            d = np.minimum(d, strick(p, (sx * W, y, sz * 0.90), (0.6 * sx, 0.8, 0.1), 0.088, 6))
            d = np.minimum(d, strick(p, (sx * W, y + 0.01, sz * 0.90), (-0.6 * sx, 0.8, -0.1), 0.092, 4))
            d = np.minimum(d, strick(p, (sx * W, 0.80, sz * 0.88), (0.7, 0.6, 0.2), 0.080, 4))
        for sx in (-1, 1):
            d = np.minimum(
                d,
                poly(
                    p, [(sx * (W + 0.2), 2.54, 1.25), (sx * (W + 0.65), 1.4, 1.75), (sx * (W + 1.0), 0.02, 2.2)], 0.010
                ),
            )
            d = np.minimum(
                d, poly(p, [(sx * W, 2.44, 0.95), (sx * W + 0.03, 2.2, 1.02), (sx * W - 0.02, 2.05, 1.0)], 0.010)
            )
        return d + 0.0012 * np.sin((p[:, 0] + p[:, 1] + p[:, 2]) * 330)

    pos, P, N, T, uv, C, u, v = tuchbahn(s, 3.75, 2.75, 2.66, 2.24, 0.17)
    C[:, 1] = 0.75 * st(0.05, 0.55, noise(P, 1.3, 4, seed=s)) * (N[:, 1] > 0.2) * st(0.06, 0.2, v)
    gu, gv = np.meshgrid(np.linspace(0.02, 0.98, 60), np.linspace(0.09, 0.98, 44), indexing="ij")
    G = pos(gu.ravel(), gv.ravel())
    from scipy.interpolate import RegularGridInterpolator as RI

    hh = RI(
        (np.linspace(-1.80, 1.80, 60), np.linspace(-1.32, 1.127, 44)),
        G[:, 1].reshape(60, 44)[:, ::-1],
        bounds_error=False,
        fill_value=None,
    )

    def schn(p):
        q = np.stack([np.clip(p[:, 0], -1.78, 1.78), np.clip(p[:, 2], -1.3, 1.1)], 1)
        y = p[:, 1] - hh(q).astype(F)
        dick = 0.055 + 0.085 * noise(p * V(1, 0, 1), 1.15, 4, seed=s + 4) + 0.05 * st(0.3, -1.1, p[:, 2])
        return smax(
            smax(
                ab(p[:, 0]) - 1.76 - 0.06 * noise(p, 2.2, 3),
                ab(p[:, 2] + 0.09) - 1.22 - 0.07 * noise(p, 2, 3, seed=8),
                0.08,
            ),
            np.maximum(y - dick, -y - 0.01),
            0.05,
        ) * 0.8 + 0.003 * noise(p, 24, 2)

    TY = 0.906
    O = [
        tl(holz, (-2.2, -0.3, -1.25), (2.2, 2.95, 1.35), 0.0068, "altes_holz", varia()),
        tl(nagel, (-1.7, 0.6, 0.05), (1.7, 0.95, 1.1), 0.0035, "altes_eisen"),
        tl(seile, (-2.7, -0.02, -1.1), (2.7, 2.75, 2.3), 0.0052, "grip"),
        skraw.Part("plane%d" % (s % 2), P, N, T, uv, C),
        tl(schn, (-1.95, 1.9, -1.45), (1.95, 2.95, 1.25), 0.013, "schneedecke"),
    ]
    box_ = ((-1.75, 0.85, 0), (1.75, 1.6, 1.15))
    K, A, Br, Ka, Kr, Ko = [], [], [], [], [], []

    def fuelle(c, R_, n, y0):
        for i in range(n):
            a = 2.4 * i
            q = R_ * np.sqrt((i + 0.4) / n) * 0.86
            rr = r.uniform(0.034, 0.043)
            A.append(
                (
                    (c[0] + q * np.cos(a), y0 + 0.075 * (1 - (q / R_) ** 2) + r.uniform(0, 0.03), c[2] + q * np.sin(a)),
                    rr,
                    apfel(rr),
                )
            )

    if essen:
        for x, z_, R_ in ((-1.15, 0.42, 0.21), (-0.62, 0.38, 0.185), (-0.95, 0.82, 0.17)):
            K.append(((x, TY, z_), 0.25, korb(R_, 0.15)))
            fuelle((x, 0, z_), R_, 30, TY + 0.13)
            fuelle((x, 0, z_), R_ * 0.6, 9, TY + 0.185)
        for i in range(8):
            Br.append(
                (
                    (
                        -0.18 + 0.17 * (i % 4) + r.uniform(-0.02, 0.02),
                        TY + 0.045 + 0.085 * (i // 4),
                        0.45 + 0.10 * (i // 4) + r.uniform(-0.04, 0.04),
                    ),
                    0.2,
                    brot(r.uniform(0.12, 0.155), 80 + r.uniform(-14, 14), i),
                )
            )
        for i in range(4):
            Br.append(
                (
                    (-0.05 + 0.24 * i, TY + 0.04, 0.84 + r.uniform(-0.03, 0.03)),
                    0.2,
                    brot(r.uniform(0.085, 0.11), r.uniform(0, 180), i + 20),
                )
            )
        for i, (x, z_, h, q) in enumerate(
            ((0.86, 0.42, 0.055, 0.165), (0.88, 0.43, 0.05, 0.15), (1.22, 0.55, 0.06, 0.14))
        ):
            Ka.append(((x, TY + 0.055 + (0.105 if i == 1 else 0), z_), 0.2, kaese(q, h, 1.2 + i * 2)))
        for i in range(6):
            Ko.append(
                (
                    (1.02 + 0.17 * (i % 3), TY + 0.075 + 0.10 * (i // 3), 0.86 - 0.05 * (i // 3)),
                    0.13,
                    kohl(r.uniform(0.080, 0.098), i),
                )
            )
        wurst = lambda p: viele(
            p,
            [
                (
                    (-1.2 + 0.115 * i, 2.14, 0.92),
                    0.5,
                    lambda q, i=i: (
                        smin(
                            poly(q, [(0, 0, 0), (0.012 * np.sin(i), -0.10, 0.01)], 0.0065),
                            poly(
                                q,
                                [
                                    (0.012, -0.10, 0.01),
                                    (0.03 * np.sin(i * 2), -0.24, 0.02),
                                    (0.0, -0.36 - 0.05 * np.sin(i * 3), 0.0),
                                ],
                                [0.017, 0.021, 0.015],
                            ),
                            0.01,
                        )
                        + 0.0012 * np.sin(q[:, 1] * 190)
                    ),
                )
                for i in range(11)
                if i not in (3, 8)
            ]
            + [
                (
                    (0.35 + 0.10 * i, 2.16, 0.93),
                    0.4,
                    lambda q, i=i: np.minimum(
                        seg(q, (0, 0.05, 0), (0, -0.30, 0))[0] - 0.007,
                        np.minimum.reduce(
                            [
                                ell(
                                    q,
                                    (0.024 * np.cos(j * 2.2), -0.06 - 0.036 * j, 0.024 * np.sin(j * 2.2)),
                                    (0.021, 0.023, 0.021),
                                )
                                for j in range(7)
                            ]
                        ),
                    ),
                )
                for i in range(3)
            ],
            0.1,
        )
        O += [tl(wurst, (-1.4, 1.6, 0.75), (0.8, 2.3, 1.1), 0.0040, "wurst")]
    else:
        for i in range(9):
            h = r.uniform(0.17, 0.33)
            Kr.append(
                (
                    (
                        -1.32 + 0.21 * (i % 5) + r.uniform(-0.02, 0.02),
                        TY,
                        0.30 + 0.34 * (i // 5) + r.uniform(-0.03, 0.03),
                    ),
                    h * 1.05,
                    krug(h, r.uniform(0, 6)),
                )
            )
        for x, z_, R_ in ((0.02, 0.82, 0.19), (1.25, 0.80, 0.17)):
            K.append(((x, TY, z_), 0.25, korb(R_, 0.13)))
            fuelle((x, 0, z_), R_, 24, TY + 0.11)

        def ballen(p):
            L = [
                (
                    (0.35 + 0.30 * (i % 3), TY + 0.060 + 0.115 * (i // 3), 0.36 + 0.03 * (i // 3)),
                    0.32,
                    lambda q, i=i: (
                        lambda y, z, x: (
                            np.maximum(
                                np.hypot(y, z)
                                - 0.058
                                + 0.0045
                                * np.sin(np.hypot(y, z) * 0 + np.arctan2(y, z) + np.hypot(y, z) * 420)
                                * (ab(x) > 0.285),
                                ab(x) - 0.29 - 0.006 * np.sin(np.arctan2(y, z) * 3 + i),
                            )
                            * 0.9
                        )
                    )(q[:, 1], q[:, 0], q[:, 2]),
                )
                for i in range(6)
            ]
            return viele(p, L, 0.15)

        eisen = lambda p: viele(
            p,
            [
                (
                    (-1.1 + 0.42 * i, 2.12, 0.93),
                    0.5,
                    lambda q, i=i: np.minimum(
                        seg(q, (0, 0.09, 0), (0, -0.20, 0))[0] - 0.011,
                        np.maximum(
                            ab(np.sqrt(q[:, 0] ** 2 + (q[:, 1] + 0.32) ** 2 + (q[:, 2] * 2.4) ** 2) - 0.125) - 0.011,
                            -q[:, 2] - 0.004,
                        ),
                    ),
                )
                for i in range(4)
            ],
            0.1,
        )
        O += [
            tl(ballen, (0, 0.85, 0.0), (1.4, 1.35, 0.75), 0.0055, "stoffballen", varia(0.5, 0.5, 2.6)),
            tl(eisen, (-1.4, 1.6, 0.75), (0.5, 2.3, 1.1), 0.0045, "altes_eisen"),
        ]
    for L, m, h in (
        (K, "korb", 0.0042),
        (A, "apfel", 0.0044),
        (Br, "brot", 0.0050),
        (Ka, "kaese", 0.0060),
        (Kr, "ton", 0.0045),
        (Ko, "kohl", 0.0048),
    ):
        if L:
            O.append(tl(lambda p, L=L: viele(p, L, 0.10), *box_, h, m, varia(0.5, 0.5, 5)))
    return O + glaslaterne((1.42, 0.905, 0.30), 0.85)


def besen():
    """Reisigbesen, Schaufel und Leiter, lehnen an einer Wand (−z)"""
    r = np.random.RandomState(2)
    R = [
        (
            (-0.55 + r.normal() * 0.018, 0.52, 0.36 + r.normal() * 0.012),
            (-0.55 + r.normal() * 0.085, 0.02 + r.uniform(0, 0.06), 0.44 + r.normal() * 0.05),
        )
        for _ in range(46)
    ]

    def f(p):
        d = np.minimum(
            stange(p, (-0.55, 0.40, 0.38), (-0.62, 1.75, 0.06), 0.016, 3, 0.012),
            stange(p, (0.02, 0.45, 0.33), (0.10, 1.70, 0.05), 0.018, 5, 0.01),
        )
        q = (p - V(0.0, 0.22, 0.385)) @ rot("x", -14)
        d = np.minimum(
            d, np.maximum(np.maximum(ab(q[:, 0]) - 0.14, ab(q[:, 1]) - 0.23), ab(q[:, 2] - 0.6 * q[:, 0] ** 2) - 0.012)
        )
        for sx in (0.50, 0.92):
            d = np.minimum(d, stange(p, (sx, 0, 0.62), (sx + 0.03, 3.1, 0.05), 0.032, int(sx * 10), 0.02))
        for i in range(8):
            y = 0.28 + 0.36 * i
            d = np.minimum(
                d,
                stange(
                    p,
                    (0.46, y + 0.01 * np.sin(i * 3), 0.62 - 0.184 * y),
                    (0.99, y + 0.012 * np.sin(i * 5), 0.62 - 0.184 * y),
                    0.019,
                    i,
                    0.004,
                ),
            )
        return d

    reis = lambda p: viele(
        p,
        [
            (
                (np.add(a, b) / 2).astype(F),
                0.3,
                lambda q, a=a, b=b: cone(q, np.subtract(a, b) / 2, np.subtract(b, a) / 2, 0.0045, 0.002),
            )
            for a, b in R
        ],
        0.05,
    )
    band = lambda p: np.minimum(
        strick(p, (-0.553, 0.47, 0.375), (0, 0.97, -0.23), 0.028, 5, 0.006),
        strick(p, (-0.553, 0.36, 0.39), (0, 0.97, -0.23), 0.040, 4, 0.006),
    )
    return [
        tl(f, (-0.85, 0, 0), (1.1, 3.15, 0.7), 0.0062, "altes_holz", varia()),
        tl(reis, (-0.9, 0, 0.2), (-0.2, 0.56, 0.7), 0.0036, "twig"),
        tl(band, (-0.65, 0.3, 0.3), (-0.45, 0.55, 0.5), 0.0034, "grip"),
    ]


def zeug():
    """Haufen am Hauseck: Eimer, Körbe, Seilrolle, Bretter, Krug, alles halb eingeschneit"""

    def eimer(q):
        x, y, z = X(q)
        r_ = np.hypot(x, z)
        R_ = 0.13 + 0.035 * y / 0.27
        w = np.arctan2(z, x)
        d = np.maximum(
            ab(r_ - R_) - 0.011, np.maximum(-y, y - 0.27 - 0.006 * np.sin(np.floor(w * 3.2) * 5))
        ) + 0.004 * fuge(w * 0.14, 0.044, 0.003)
        return np.minimum(
            np.minimum(d, np.maximum(r_ - R_, ab(y - 0.02) - 0.012)),
            np.minimum.reduce(
                [np.maximum(ab(r_ - 0.13 - 0.035 * h / 0.27 - 0.013) - 0.004, ab(y - h) - 0.013) for h in (0.06, 0.21)]
            ),
        )

    def holz(p):
        d = viele(
            p,
            [
                ((-0.38, 0.02, 0.15), 0.3, eimer),
                ((0.15, 0.05, 0.42), 0.35, lambda q: eimer((q - V(0, 0.10, 0)) @ rot("z", 78))),
            ],
            0.2,
        )
        return np.minimum(
            d,
            bretter(
                (p - V(0.35, 0.10, -0.1)) @ rot("z", 6) @ rot("y", 9),
                -0.75,
                0.75,
                [
                    (-0.12, 0.08, 0, 0.02, 0.0, 0.1),
                    (0.06, 0.075, 0.012, -0.03, 0.1, 0),
                    (-0.05, 0.085, 0.045, 0.02, -0.1, 0.15),
                ],
                0.014,
                4,
            ),
        )

    seil = lambda p: np.minimum.reduce(
        [
            (
                lambda q: (
                    np.hypot(np.hypot(q[:, 0], q[:, 2]) - 0.12 - 0.010 * np.sin(i * 2.1), q[:, 1])
                    - 0.012
                    - 0.0016 * np.sin(np.arctan2(q[:, 2], q[:, 0]) * 60 + q[:, 1] * 200)
                )
            )((p - V(-0.05 + 0.008 * np.sin(i), 0.16 + 0.021 * i, -0.10)) @ rot("x", 3 * np.sin(i)))
            for i in range(5)
        ]
    )
    s = lambda p: (
        np.maximum(
            p[:, 1]
            - 0.06
            - 0.10
            * np.exp(-((p[:, 0] / 0.7) ** 2 + ((p[:, 2] - 0.1) / 0.42) ** 2) * 1.2)
            * (1 + 0.5 * noise(p, 2.4, 3)),
            -0.1 - p[:, 1],
        )
        * 0.8
    )
    ko = lambda p: viele(
        p, [((-0.72, 0.02, -0.12), 0.3, korb(0.20, 0.20)), ((-0.70, 0.20, -0.10), 0.3, korb(0.17, 0.16))], 0.1
    )
    return [
        tl(holz, (-0.7, -0.02, -0.5), (1.3, 0.5, 0.8), 0.0062, "altes_holz", varia()),
        tl(seil, (-0.3, 0.1, -0.3), (0.2, 0.32, 0.1), 0.0042, "grip"),
        tl(ko, (-1.0, 0, -0.4), (-0.4, 0.42, 0.2), 0.0045, "korb", varia()),
        tl(s, (-1.2, -0.1, -0.7), (1.4, 0.4, 0.9), 0.016, "schneedecke"),
    ]


def zapfenreihe(s, L=2.4):
    """Eiszapfen an der Traufe, entlang x, hängen von y = 0"""
    r = np.random.RandomState(s)
    Z = []
    x = -L / 2 + 0.03
    while x < L / 2:
        l = 0.05 + 0.52 * r.beta(1.2, 3.2) * (1.3 + np.sin(x * 3 + s))
        Z.append((x, r.uniform(-0.02, 0.02), l, 0.010 + 0.026 * l**0.6))
        x += r.uniform(0.022, 0.085)
    f = lambda p: (
        smin(
            viele(
                p,
                [
                    (
                        (a, 0, b),
                        0.06,
                        lambda q, l=l, w=w: (
                            cone(q, (0, 0.01, 0), (0.012 * np.sin(l * 50), -l, 0.010), w, 0.0022) * 0.95
                        ),
                    )
                    if l < 0.06
                    else (
                        (a, -l / 2, b),
                        max(l / 2 + 0.05, 0.1),
                        lambda q, l=l, w=w: (
                            lambda q2: cone(q2, (0, 0.01, 0), (0.012 * np.sin(l * 50), -l, 0.010), w, 0.0022)
                        )(q - V(0, l / 2, 0)),
                    )
                    for a, b, l, w in Z
                ],
                0.08,
                0.5,
            ),
            np.maximum(
                np.hypot(p[:, 1] - 0.012, p[:, 2]) - 0.026 - 0.010 * np.sin(p[:, 0] * 9 + s), ab(p[:, 0]) - L / 2
            ),
            0.04,
        )
        + 0.0028 * np.sin(p[:, 1] * 85 + noise(p, 7) * 3) * st(0, -0.1, p[:, 1])
        + 0.0012 * noise(p, 40, 2)
    )
    return [tl(f, (-L / 2 - 0.05, -0.95, -0.09), (L / 2 + 0.05, 0.07, 0.09), 0.0048, "zapfeneis")]


J = dict(
    stand0=lambda: stand(4),
    stand1=lambda: stand(7),
    besen=besen,
    zeug=zeug,
    traufe0=lambda: zapfenreihe(1),
    traufe1=lambda: zapfenreihe(6),
)


def job(n):
    t = time.time()
    p = J[n]()
    skraw.write(os.path.join(OUT, n + ".skraw"), p)
    return n, time.time() - t, sum(len(x.tris) for x in p)


if __name__ == "__main__":
    lauf(J, job)
