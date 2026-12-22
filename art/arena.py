"""Arena von Winterwacht: Steinkreis, gepflasterter Platz mit Bannkreis, Tor, Mauern, Feuerschalen, Relikte.  python
art/arena.py [Name …]"""

import sys
from figure import *
from ruine import IDENT, tube, crystal

# ---------------------------------------------------------------- Runen: Striche in einem Feld von -1..1
GLYPH = [
    ((0, -1, 0, 1), (0, 1, 0.6, 0.5), (0, 0.5, 0.6, 0)),
    ((-0.5, -1, -0.5, 1), (-0.5, 1, 0.5, 0.4), (0.5, 0.4, 0.5, -1)),
    ((0, -1, 0, 1), (-0.6, 0.1, 0.6, 0.6)),
    ((-0.5, -1, -0.5, 1), (0.5, -1, 0.5, 1), (-0.5, 0.5, 0.5, -0.1)),
    ((0, -1, 0, 1), (-0.6, 1, 0, 0.4), (0.6, 1, 0, 0.4)),
    ((-0.5, 1, 0.4, 0.25), (0.4, 0.25, -0.4, -0.25), (-0.4, -0.25, 0.5, -1)),
    ((0, -1, 0, 1), (0, 0.2, 0.6, 1), (0, 0.2, -0.6, 1), (0, -0.2, 0.5, -1)),
    ((-0.5, -1, 0, 0), (0, 0, 0.5, -1), (0, 0, 0, 1), (-0.45, 0.55, 0.45, 0.55)),
    ((-0.5, 0, 0, 1), (0, 1, 0.5, 0), (0.5, 0, 0, -1), (0, -1, -0.5, 0)),
    ((-0.5, -1, -0.5, 1), (-0.5, 1, 0.5, 0.55), (0.5, 0.55, -0.5, 0.1), (-0.5, 0.1, 0.5, -1)),
]


def strich(u, v, s):
    a = V(s[0], s[1])
    b = V(s[2], s[3]) - a
    q = np.stack([u, v], 1) - a
    h = np.clip((q @ b) / (b @ b), 0, 1)
    return np.sqrt(((q - h[:, None] * b) ** 2).sum(1))


def rune(u, v, k, sx, sy):
    """Abstand zur Rune k, sx/sy halbe Breite und Höhe in Metern"""
    return np.minimum.reduce(
        [strich(u, v, (s[0] * sx, s[1] * sy, s[2] * sx, s[3] * sy)) for s in GLYPH[k % len(GLYPH)]]
    )


def hsh(*a):
    x = sum(np.asarray(b, np.float64) * k for b, k in zip(a, (12.9898, 78.233, 37.719, 9.151)))
    return np.modf(np.abs(np.sin(x) * 43758.5453))[0].astype(F)


# ---------------------------------------------------------------- Naturstein
def rau(d, p, s, a=0.03):
    """Verwitterung: große Dellen, Schieferung, Abplatzungen, Korn"""
    n = noise(p, 1.3, 3, seed=s)
    w = p + 0.12 * np.stack(
        [noise(p, 2.1, 2, seed=s + 1), noise(p, 2.1, 2, seed=s + 2), noise(p, 2.1, 2, seed=s + 3)], 1
    )
    lay = noise(w, V(1.2, 9, 1.2), 3, seed=s + 4)
    chip = np.clip(np.abs(noise(w, 4.2, 2, seed=s + 5)) - 0.10, 0, 0.35)
    return (
        d
        + a * n
        + a * 0.55 * np.clip(lay, -0.2, 0.6)
        - a * 1.1 * chip
        + a * 0.22 * noise(p, 13, 3, seed=s + 6)
        + 0.0022 * noise(p, 60, 2, seed=s + 7)
    )


def monolith(s, H, w, t, lean):
    r = np.random.RandomState(s)
    cuts = [(V(r.uniform(-1, 1), 0, r.uniform(-1, 1)), r.uniform(-0.25, 0.35)) for _ in range(7)]

    def body(p):
        q = p @ rot("z", lean).T
        y = q[:, 1]
        k = np.clip(y / H, -0.2, 1.1)
        f = 1.06 - 0.30 * np.maximum(k, 0) ** 1.6 + 0.05 * np.sin(k * 5 + s)
        x, z = q[:, 0] / f, q[:, 2] / f
        d = (((np.abs(x) / w) ** 3.2 + (np.abs(z) / t) ** 3.2 + 1e-9) ** (1 / 3.2) - 1) * t * 0.9
        for c, h in cuts:
            n = V(c[0], h, c[2])
            n = n / np.linalg.norm(n)
            e = np.abs(n[0]) * w + np.abs(n[2]) * t
            d = smax(d, (x * n[0] + (y - H * 0.5) * n[1] * 0.4 + z * n[2]) - e * 0.80, 0.05)
        top = y - H * (0.95 + 0.05 * np.sin(x * 3 + s)) + 0.28 * np.sin(s * 1.7) * x + 0.3 * (x / w) ** 2 * 0.5
        return smax(smax(d, top * 0.8, 0.10), -0.5 - y, 0.05), q

    def zeichen(q):
        """Ring mit Bindezeichen, darunter und darüber eine Runenzeile"""
        u, y = q[:, 0], q[:, 1]
        c = H * 0.60
        R = w * 0.50
        e = np.abs(np.sqrt(u**2 + (y - c) ** 2) - R)
        e = np.minimum(e, np.abs(np.sqrt(u**2 + (y - c) ** 2) - R * 1.22))
        e = np.minimum(e, rune(u, y - c, s, R * 0.62, R * 0.70))
        for i in range(4):
            e = np.minimum(e, rune(u, y - (c - R * 1.22 - 0.24 - 0.30 * i), s * 3 + i * 7 + 1, 0.085, 0.105))
        for i in (-1, 0, 1):
            e = np.minimum(e, rune(u - i * 0.21, y - (c + R * 1.22 + 0.22), s + i * 3 + 20, 0.062, 0.085))
        return np.where(q[:, 2] > 0, e, 9.0)

    def f(p):
        d, q = body(p)
        d = rau(d, p, s, 0.060)
        e = zeichen(q)
        return d + 0.026 * st(0.021, 0.010, e)

    def g(p):
        d, q = body(p)
        return np.maximum(rau(d, p, s, 0.060) + 0.014, zeichen(q) - 0.0135)

    return f, g


def schnee(lo=0.45, hi=0.85, s=0.9):
    return lambda P, N, C: C.__setitem__((slice(None), 1), st(lo, hi, N[:, 1] + noise(P, 5, 3, seed=9) * 0.35) * s)


def stein(f, lo, hi, h, mat="granit", col=None):
    return solid(f, lo, hi, h, IDENT, col=col or schnee(), mat=mat)


# ---------------------------------------------------------------- Mauerwerk
def quader(d, u, y, s, cu=0.62, cy=0.36, tief=0.030):
    """Fugen und je Stein eigener Versatz. u läuft entlang der Mauer"""
    j = np.floor(y / cy)
    uu = u / cu + 0.5 * (j % 2) + 0.23 * np.sin(j * 7.3 + s)
    i = np.floor(uu)
    fx = np.minimum(uu - i, 1 - uu + i) * cu
    fy = np.minimum(y / cy - j, 1 - y / cy + j) * cy
    e = -smin(-np.minimum(fx, fy) * 1.0, -np.minimum(fx, fy) * 1.0, 0.001)
    e = np.minimum(fx, fy)
    k = hsh(i, j, s)
    return d + tief * np.exp(-((e / 0.013) ** 2)) + 0.012 * np.exp(-((e / 0.045) ** 2)) + (k - 0.5) * 0.030, k


def bruch(p, s, a=0.10):
    return a * (noise(p, 2.2, 4, 0.6, seed=s) + 0.5 * np.abs(noise(p, 6, 2, seed=s + 1)))


def mauer(s, L, H):
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        d = np.maximum(np.maximum(np.abs(x) - L / 2, np.abs(z) - 0.34), np.abs(y - H / 2) - H / 2 - 0.3)
        a = np.where(np.abs(z) > 0.30, x, z * 3 + 7)
        d, k = quader(d, a, y, s)
        # Abbruchkante folgt den Steinen: Stufen statt glatter Schnitt
        j = np.floor(y / 0.36)
        i = np.floor(x / 0.62 + 0.5 * (j % 2) + 0.23 * np.sin(j * 7.3 + s))
        t = H * (0.62 + 0.38 * np.sin(i * 0.62 * 0.9 + s * 2.1) * 0.8) * (
            1 - 0.55 * st(0.55, 1.0, np.abs(i * 0.62) / (L / 2))
        ) + 0.35 * (hsh(i, s) - 0.5)
        d = smax(d, (y - t) * 0.6 + bruch(p, s, 0.05), 0.03)
        return rau(d, p, s + 30, 0.016)

    return f, (-L / 2 - 0.1, -0.35, -0.5), (L / 2 + 0.1, H + 0.3, 0.5)


def tor(p):
    """Eingangstor: zwei Pfeiler, links steht noch der halbe Bogen"""
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    ds = []
    for sx, H in ((-1, 3.6), (1, 3.05)):
        q = x - sx * 2.35
        d = np.maximum(np.maximum(np.abs(q) - 0.46, np.abs(z) - 0.42), np.abs(y - H / 2) - H / 2 - 0.2)
        d, _ = quader(d, np.where(np.abs(z) > 0.38, q + sx, z + 9), y, 50 + sx, 0.56, 0.40)
        d = smin(d, box(p, (sx * 2.35, 0.10, 0), (0.62, 0.30, 0.58), 0.03), 0.02)
        if sx < 0:
            d = np.minimum(d, box(p, (sx * 2.35, H + 0.06, 0), (0.60, 0.13, 0.56), 0.025))
        else:
            d = smax(d, plane(p, (2.35, H * 0.86, 0), (0.55, 1, 0.2)) + bruch(p, 5, 0.16), 0.03)
        ds.append(d)
    q = np.stack([x, y - 3.72], 1)
    r = np.sqrt((q**2).sum(1))
    a = np.degrees(np.arctan2(q[:, 1], -q[:, 0]))
    d = np.maximum(np.abs(r - 2.33) - 0.36, np.abs(z) - 0.36)
    k = a / 12.5
    i = np.floor(k)
    fr = np.minimum(k - i, 1 - k + i) * 0.51
    d = d + 0.030 * np.exp(-((fr / 0.013) ** 2)) + 0.012 * np.exp(-((fr / 0.05) ** 2)) + (hsh(i, 3) - 0.5) * 0.045
    d = np.maximum(d, -(y - 3.70))
    d = smax(d, ((a - 78) * 0.040 + 0.0) * 0.7 + bruch(p, 8, 0.12), 0.03)
    ds.append(d)
    return rau(uni(*ds), p, 77, 0.018)


def saeule(H, s, cut):
    """Kannelierte Säule aus Trommeln auf Sockel; cut: Höhe der Bruchkante oder None"""

    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        j = np.floor(y / 0.92)
        jx, jz = (hsh(j, s) - 0.5) * 0.035, (hsh(j, s + 5) - 0.5) * 0.035
        r = np.sqrt((x - jx) ** 2 + (z - jz) ** 2)
        a = np.arctan2(z - jz, x - jx) + hsh(j, s + 9) * 0.05
        R = 0.47 - 0.055 * (y / H) + 0.02 * np.sin(np.clip(y / H, 0, 1) * np.pi)
        d = r - R + 0.030 * np.abs(np.cos(a * 9)) ** 1.5
        d = np.maximum(d, np.abs(y - H / 2) - H / 2)
        e = np.abs(y / 0.92 - j)
        e = np.minimum(e, 1 - e) * 0.92
        d = d + 0.028 * np.exp(-((e / 0.012) ** 2)) + 0.012 * np.exp(-((e / 0.05) ** 2))
        d = np.minimum(d, box(p, (0, 0.08, 0), (0.74, 0.26, 0.74), 0.03))
        d = smin(d, torus(p, (0, 0.40, 0), 0.50, 0.085), 0.02)
        d = smin(d, torus(p, (0, 0.55, 0), 0.47, 0.05), 0.02)
        if cut:
            d = smax(
                d, (plane(p, (0, cut, 0), (0.45 * np.cos(s), 1, 0.45 * np.sin(s))) + bruch(p, s, 0.22)) * 0.8, 0.02
            )
        else:
            d = smin(d, torus(p, (0, H - 0.10, 0), 0.43, 0.06), 0.02)
            k = np.clip((y - H) / 0.5, 0, 1)
            cap = np.maximum(np.maximum(np.abs(x), np.abs(z)) - (0.44 + 0.30 * k**1.5), np.abs(y - H - 0.25) - 0.25)
            cap = cap + 0.022 * np.abs(np.sin((x + z) * 11)) * st(0.05, 0.35, y - H) * st(0.5, 0.42, y - H)
            d = np.minimum(d, cap)
            d = np.minimum(d, box(p, (0, H + 0.60, 0), (0.80, 0.10, 0.80), 0.025))
        return rau(d, p, s, 0.015) - 0.0

    return f, (-1, -0.2, -1), (1, (cut or H + 0.7) + 0.4, 1)


def trommel(s):
    def f(p):
        q = p @ rot("z", 90 + 4 * np.sin(s)).T
        y = q[:, 1]
        r = np.sqrt(q[:, 0] ** 2 + q[:, 2] ** 2)
        a = np.arctan2(q[:, 2], q[:, 0])
        d = np.maximum(r - 0.46 + 0.030 * np.abs(np.cos(a * 9)) ** 1.5, np.abs(y) - 0.48)
        d = smax(
            d, (plane(q, (0, 0.34, 0), (0.4 * np.cos(s * 2), 1, 0.5 * np.sin(s * 3))) + bruch(p, s, 0.2)) * 0.8, 0.02
        )
        return rau(d, p, s, 0.018)

    return f, (-0.75, -0.7, -0.7), (0.75, 0.7, 0.7)


def altar(p):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    o = lambda r: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x) + np.abs(z)) * 0.7071) - r
    r = np.sqrt(x * x + z * z)
    a = np.arctan2(z, x)
    d = np.maximum(o(1.22), np.abs(y) - 0.15)
    d = np.minimum(d, np.maximum(o(0.90), np.abs(y - 0.10) - 0.22))
    d = d + 0.020 * np.exp(-(((((a * 4 / np.pi + 0.5) % 1 - 0.5) * r * 0.8) / 0.010) ** 2)) * (y < 0.33)
    sch = np.maximum(o(0.40 + 0.13 * np.abs((y - 0.64) / 0.33) ** 2.2), np.abs(y - 0.64) - 0.34)
    u = ((a * 4 / np.pi + 0.5) % 1 - 0.5) * 0.36
    nis = np.maximum(np.abs(u) - 0.105, np.abs(y - 0.64) - 0.18)
    sch = sch + 0.030 * st(0.012, -0.006, nis)
    sch = sch - 0.016 * st(0.014, 0.006, rune(u, y - 0.64, 3, 0.055, 0.12)) * (nis < 0)
    d = np.minimum(d, sch)
    pl = np.maximum(o(0.62), np.abs(y - 1.02) - 0.095)
    pl = smax(pl, -(torus(p, (0, 1.02, 0), 0.672, 0.030)), 0.01)
    d = np.minimum(d, pl)
    top = st(1.05, 1.09, y)
    d = d + 0.018 * st(0.012, 0.006, np.abs(r - 0.53)) * top + 0.018 * st(0.012, 0.006, np.abs(r - 0.35)) * top
    i = np.floor(a * 8 / np.pi)
    uu = (a * 8 / np.pi - i - 0.5) * np.pi / 8 * 0.44
    vv = r - 0.44
    e = np.minimum.reduce([np.where(i % 10 == k, rune(uu, vv, k, 0.042, 0.058), 9.0) for k in range(10)])
    d = d + 0.018 * st(0.012, 0.006, e) * top
    d = smax(d, -box(p, (0, 1.10, 0), (0.014, 0.30, 0.075), 0.004), 0.004)
    return rau(d, p, 60, 0.013)


def fels(s):
    r = np.random.RandomState(s)
    C = [(r.normal(0, 1, 3) * V(1, 0.55, 1), r.uniform(0.62, 0.95)) for _ in range(16)]

    def f(p):
        d = ell(p, (0, 0.15, 0), (1.0, 0.72, 0.86))
        for n, e in C:
            n = n / np.linalg.norm(n)
            d = smax(d, plane(p, n * e * V(1, 0.72, 0.86), n), 0.05)
        return rau(d, p * 1.6, s, 0.055) * 0.9

    return f, (-1.15, -0.75, -1.05), (1.15, 1.05, 1.05)


# ---------------- Platz: Steinplatten in Ringen, Fugen, Brüche, Bannkreis
RINGE = np.array([0, 0.95, 1.75, 2.62, 3.45, 4.15, 4.95, 5.95, 6.9, 7.95, 8.9, 10.0, 11.0, 12.1, 13.1])
ZAHL = np.array([1, 7, 11, 16, 22, 26, 30, 34, 40, 44, 50, 56, 60, 66])


def kreis(x, z):
    """Abstand zu den Linien des Bannkreises"""
    r = np.hypot(x, z)
    a = np.arctan2(z, x)
    e = np.minimum.reduce([np.abs(r - q) for q in (3.50, 4.10, 4.98, 5.10)])
    n = 40
    k = a * n / (2 * np.pi)
    i = np.floor(k)
    u = (k - i - 0.5) * 2 * np.pi / n * 3.8
    e = np.minimum(
        e,
        np.minimum.reduce(
            [np.where((i * 7 + np.floor(i / 3)) % 10 == g, rune(u, r - 3.8, g, 0.13, 0.19), 9.0) for g in range(10)]
        ),
    )
    for k in range(7):  # siebenzackiger Stern
        t0, t1 = 2 * np.pi * k * 3 / 7 + 0.224, 2 * np.pi * (k + 1) * 3 / 7 + 0.224
        m = np.abs(strich(x, z, (3.5 * np.cos(t0), 3.5 * np.sin(t0), 3.5 * np.cos(t1), 3.5 * np.sin(t1))))
        e = np.minimum(e, m)
    for k in range(8):
        t = np.pi / 4 * k
        e = np.minimum(e, strich(x, z, (5.1 * np.cos(t), 5.1 * np.sin(t), 6.8 * np.cos(t), 6.8 * np.sin(t))))
        e = np.minimum(e, np.abs(np.hypot(x - 7.1 * np.cos(t), z - 7.1 * np.sin(t)) - 0.30))
    return e


def platz_h(x, z, voll=True):
    p = np.stack([x, 0 * x, z], 1).astype(F)
    wx = x + 0.030 * noise(p, 1.7, 3, seed=1)
    wz = z + 0.030 * noise(p, 1.7, 3, seed=2)
    r = np.hypot(wx, wz)
    i = np.clip(np.searchsorted(RINGE, r) - 1, 0, len(ZAHL) - 1)
    n = ZAHL[i]
    a = (np.arctan2(wz, wx) / (2 * np.pi) + 0.37 * np.sin(i * 5.1)) % 1 * n
    j = np.floor(a)
    er = np.minimum(r - RINGE[i], RINGE[i + 1] - r)
    ea = np.where(n > 1, np.minimum(a - j, 1 - a + j) * 2 * np.pi * r / n, 9)
    e = np.minimum(er, ea)
    k = hsh(i, j, 1)
    k2 = hsh(i, j, 2)
    k3 = hsh(i, j, 3)
    # gebrochene Platten: eine Linie quer hindurch, beide Hälften leicht versetzt
    am = (j + 0.5) / n * 2 * np.pi
    rm = (RINGE[i] + RINGE[i + 1]) / 2
    lu = (a - j - 0.5) * 2 * np.pi * r / n
    lv = r - rm
    c = lu * np.cos(k2 * 6.3) + lv * np.sin(k2 * 6.3) + 0.09 * noise(p, 3.5, 4, 0.6, seed=5) + (k3 - 0.5) * 0.2
    br = k2 > 0.55
    e = np.where(br, np.minimum(e, np.abs(c) * 1.6 + 0.004), e)
    seite = np.where(br, np.sign(c), 0)
    h = (k - 0.5) * 0.020 + seite * 0.006 * (k3 - 0.3) + (lu * (k3 - 0.5) + lv * (k2 - 0.5)) * 0.022
    weg = (k3 > 0.93) & (r > 2.6)
    h = np.where(weg, h - 0.075, h)
    worn = noise(p, 2.4, 4, 0.6, seed=8)
    h = (
        h
        - 0.040 * np.exp(-((np.maximum(e - 0.004, 0) / 0.010) ** 2))
        - 0.010 * np.exp(-((e / (0.030 + 0.025 * np.clip(worn, 0, 1))) ** 2))
    )
    h = (
        h
        + 0.0045 * worn
        + 0.0024 * noise(p, 11, 4, 0.6, seed=9)
        + 0.0012 * noise(p, 55, 2, seed=10)
        - 0.010 * np.clip(noise(p, 6.5, 3, seed=11) - 0.42, 0, 1) * 2
    )
    h = h - 0.05 * st(11.6, 12.9, r + 0.5 * noise(p, 0.8, 3, seed=12))
    g = kreis(x, z)
    return h, g, e, k


def platz(H=0.017, R=12.9):
    a = np.arange(-R, R + H, H)
    X, Z = np.meshgrid(a, a, indexing="ij")
    n = len(a)
    x, z = X.ravel(), Z.ravel()
    keep = np.hypot(x, z) < R
    out = [np.zeros(n * n, F) for _ in range(4)]
    idx = np.flatnonzero(keep)
    for c in range(0, len(idx), 400000):
        q = idx[c : c + 400000]
        for o, v in zip(out, platz_h(x[q], z[q])):
            o[q] = v
    h, g, e, k = out
    h = h - 0.016 * st(0.017, 0.008, g)
    y = (h + 0.004).reshape(n, n)
    gx, gz = np.gradient(y, H)
    N = np.stack([-gx, np.ones_like(gx), -gz], -1).reshape(-1, 3)
    N /= ln(N)[:, None]
    P = np.stack([x, y.ravel(), z], 1).astype(F)
    i = np.arange(n * n).reshape(n, n)
    K = keep.reshape(n, n)
    m = K[:-1, :-1] & K[1:, :-1] & K[1:, 1:] & K[:-1, 1:]
    q = np.stack([i[:-1, :-1][m], i[:-1, 1:][m], i[1:, 1:][m], i[1:, :-1][m]], 1)
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    used = np.flatnonzero(keep)
    mp = np.full(n * n, -1)
    mp[used] = np.arange(len(used))
    T = mp[T]
    P, N = P[used], N[used]
    e, k = e[used], k[used]
    C = np.zeros((len(P), 4), F)
    C[:, 0] = np.clip(0.45 + 0.55 * st(0, 0.035, e), 0, 1)
    C[:, 1] = np.maximum(
        0.85 * st(0.030, 0.004, e) * st(-0.35, 0.1, noise(P, 1.2, 3, seed=14)),
        0.60 * st(0.05, 0.5, noise(P, 0.7, 5, 0.6, seed=13)),
    )
    C[:, 2] = 0.25 + 0.5 * k
    parts = [skraw.Part("platte", P, N, T, None, C)]
    skraw.write(os.path.join(OUT, "platz.skraw"), parts)
    # Leuchtende Füllung der Rillen: dasselbe Raster, nur wo die Linien laufen
    H2 = 0.011
    a = np.arange(-7.6, 7.6, H2)
    n = len(a)
    X, Z = np.meshgrid(a, a, indexing="ij")
    x, z = X.ravel(), Z.ravel()
    g = np.concatenate([kreis(x[c : c + 400000], z[c : c + 400000]) for c in range(0, len(x), 400000)])
    K = (g < 0.0165).reshape(n, n)
    m = K[:-1, :-1] & K[1:, :-1] & K[1:, 1:] & K[:-1, 1:]
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1][m], i[:-1, 1:][m], i[1:, 1:][m], i[1:, :-1][m]], 1)
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    used = np.unique(T)
    mp = np.full(n * n, -1)
    mp[used] = np.arange(len(used))
    T = mp[T]
    h = platz_h(x[used], z[used])[0]
    P = np.stack([x[used], h - 0.0055, z[used]], 1).astype(F)
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    skraw.write(
        os.path.join(OUT, "bannkreis.skraw"), [skraw.Part("bann", P, np.tile(V(0, 1, 0), (len(P), 1)), T, None, C)]
    )


# ---------------------------------------------------------------- Feuerschale
def schale():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        r = np.sqrt(x * x + z * z)
        a = np.arctan2(z, x)
        q = np.stack([x, (y - 1.16) * 1.25, z], 1)
        b = np.abs(ln(q) - 0.44) - 0.012
        b = np.maximum(b, y - 1.16) * 0.8
        d = smin(b, torus(p, (0, 1.16, 0), 0.44, 0.026), 0.02)
        d = np.minimum(d, torus(p, (0, 1.02, 0), 0.415, 0.015))
        d = smin(d, ball(p, (0, 0.80, 0), 0.055), 0.03)
        for k in range(8):
            t = np.pi / 4 * k
            c, s = np.cos(t), np.sin(t)
            d = smin(d, cone(p, (c * 0.44, 1.15, s * 0.44), (c * 0.52, 1.33, s * 0.52), 0.020, 0.003), 0.02)
            d = np.minimum(d, ball(p, (c * 0.424, 1.02, s * 0.424), 0.024))
        for k in range(3):
            t = 2 * np.pi * k / 3 + 0.3
            c, s = np.cos(t), np.sin(t)
            L = [(0.36, 1.0), (0.47, 0.84), (0.40, 0.60), (0.26, 0.42), (0.30, 0.20), (0.46, 0.02), (0.55, -0.10)]
            d = smin(
                d, poly(p, [(c * u, v, s * u) for u, v in L], [0.022, 0.027, 0.024, 0.021, 0.023, 0.028, 0.016]), 0.015
            )
        d = np.minimum(d, torus(p, (0, 0.42, 0), 0.255, 0.014))
        g = noise(p, 26, 2) * 0.0022 + noise(p, 90, 2) * 0.0008
        return d + g

    r = np.random.RandomState(4)
    K = [
        (
            V(np.cos(a) * q, 1.13 + 0.10 * (1 - (q / 0.40) ** 2) + r.uniform(-0.02, 0.02), np.sin(a) * q),
            r.uniform(0.045, 0.085),
            rot("y", r.uniform(0, 360)) @ rot("x", r.uniform(0, 360)),
        )
        for a, q in zip(r.uniform(0, 6.28, 60), 0.40 * np.sqrt(r.rand(60)))
    ]

    def k(p):
        d = np.minimum.reduce([box(p, c, V(1, 0.72, 0.85) * s, s * 0.32, R) for c, s, R in K])
        return d + 0.010 * noise(p, 24, 3)

    iron = solid(
        f,
        (-0.62, -0.14, -0.62),
        (0.62, 1.38, 0.62),
        0.0062,
        IDENT,
        mat="schmiede",
        col=lambda P, N, C: C.__setitem__((slice(None), 1), 0.8 * st(0.5, 0.9, N[:, 1]) * st(0.9, 0.5, P[:, 1])),
    )
    coal = solid(k, (-0.48, 0.98, -0.48), (0.48, 1.36, 0.48), 0.0062, IDENT, mat="kohle")
    r_ = np.sqrt(coal.pos[:, 0] ** 2 + coal.pos[:, 2] ** 2)
    coal.col[:, 2] = np.clip(1.25 - coal.col[:, 0] * 0.9 - r_ * 0.6, 0, 1)
    return [iron, coal]


# ---------------------------------------------------------------- Relikte: was von früheren Kriegern blieb
def altes_schwert(s):
    r = np.random.RandomState(s)
    L, w = r.uniform(0.85, 1.15), r.uniform(0.026, 0.034)
    N = [(r.uniform(0.2, L), r.choice([-1, 1]), r.uniform(0.006, 0.016)) for _ in range(9)]

    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        W = w * (1 - 0.35 * (y / L).clip(0, 1))
        k = np.abs(x) / W
        d = np.maximum(np.abs(z) - 0.0055 * np.clip(1.15 - k**2, 0.05, 1), np.abs(x) - W)
        d = np.maximum(d, y - L)
        d = np.maximum(d, -y - 0.04)
        for a, q, b in N:
            d = smax(d, -(np.sqrt((x - q * W) ** 2 + (y - a) ** 2) - b), 0.003)
        d = d + 0.0025 * np.exp(-((x / 0.008) ** 2)) * st(L * 0.8, L * 0.7, y)
        d = smin(d, box(p, (0, -0.05, 0), (0.095, 0.014, 0.015), 0.006, rot("z", r.uniform(-0.1, 0.1))), 0.006)
        d = smin(d, ell(p, (0, -0.285, 0), (0.030, 0.026, 0.020)), 0.006)
        return d + noise(p, 60, 3) * 0.0012 + noise(p, 18, 2) * 0.001

    g = lambda p: (
        cyl(p, (0, -0.265, 0), (0, -0.06, 0), 0.0145)
        - 0.0018 * np.abs(np.sin(p[:, 1] * 190 + np.arctan2(p[:, 2], p[:, 0])))
    )
    M = rot("x", 180)
    a = solid(f, (-0.13, -0.33, -0.05), (0.13, L + 0.02, 0.05), 0.0030, IDENT, mat="altes_eisen")
    b = solid(g, (-0.03, -0.28, -0.03), (0.03, -0.04, 0.03), 0.0025, IDENT, mat="f_leder")
    for x in (a, b):
        x.pos = (x.pos @ M.T + V(0, L * 0.72, 0)).astype(F)
        x.nrm = (x.nrm @ M.T).astype(F)
        x.col[:, 1] = 0.85 * st(0.45, 0.8, x.nrm[:, 1])
    return [a, b]


def schild(s):
    r = np.random.RandomState(s)
    Z = noise

    def holz(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        q = np.sqrt(x * x + z * z)
        d = np.maximum(np.abs(y - 0.05 * (1 - (q / 0.44) ** 2)) - 0.010, q - 0.43)
        g = (x / 0.098) % 1
        d = d + 0.006 * np.exp(-((np.minimum(g, 1 - g) * 0.098 / 0.004) ** 2)) + 0.0015 * Z(p, V(60, 60, 4), 3)
        d = smax(d, -(plane(p, (0.20, 0, 0.18), (1, 0, 0.7)) + 0.09 * Z(p, 9, 3, seed=s)) * -1, 0.004) if s % 2 else d
        return d

    def eisen(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        q = np.sqrt(x * x + z * z)
        d = np.abs(ln(p - V(0, 0.035, 0)) - 0.085) - 0.004
        d = np.maximum(d, -(y - 0.045))
        d = np.minimum(d, np.maximum(np.abs(q - 0.10) - 0.03, np.abs(y - 0.063) - 0.004))
        rim = np.maximum(np.abs(q - 0.43) - 0.014, np.abs(y) - 0.017) - 0.003
        d = np.minimum(d, rim)
        for k in range(12):
            t = k * np.pi / 6
            d = np.minimum(d, ball(p, (np.cos(t) * 0.40, 0.017, np.sin(t) * 0.40), 0.010))
        if s % 2:
            d = smax(d, (plane(p, (0.20, 0, 0.18), (1, 0, 0.7)) + 0.05 * Z(p, 9, 3, seed=s)), 0.004)
        return d + Z(p, 50, 3) * 0.0012

    c = schnee(0.6, 0.9, 0.8)
    return [
        solid(holz, (-0.46, -0.06, -0.46), (0.46, 0.10, 0.46), 0.0046, IDENT, mat="altes_holz", col=c),
        solid(eisen, (-0.46, -0.06, -0.46), (0.46, 0.14, 0.46), 0.0040, IDENT, mat="altes_eisen", col=c),
    ]


def banner(s):
    r = np.random.RandomState(s)
    H = 3.5
    y = np.linspace(-0.4, H, 90)
    P = np.stack([0.03 * np.sin(y * 1.3 + s), y, 0.02 * np.cos(y * 1.7)], 1).astype(F)
    q, m, T, uv = tube(P, np.full(90, 0.030) * (1 + 0.15 * np.sin(y * 9)), 20)
    pole = skraw.Part("altes_holz", q, m, T, uv, np.tile(V(1, 0, 0.5, 0), (len(q), 1)))
    pole.col[:, 1] = 0.6 * st(0.2, 0.8, m[:, 2])
    x = np.linspace(-0.52, 0.52, 30)
    Q = np.stack([x, H - 0.22 + 0.02 * np.sin(x * 7), 0 * x + 0.02], 1).astype(F)
    q, m, T, uv = tube(Q, np.full(30, 0.020), 14)
    quer = skraw.Part("altes_holz", q, m, T, uv, np.tile(V(1, 0.4, 0.5, 0), (len(q), 1)))
    a = r.uniform(0, 9, 4)
    hem = lambda u: (
        0.70
        + 0.16 * np.sin(u * 9 + a[0]) * np.sin(u * 23 + a[1])
        + 0.12 * np.sin(u * 61 + a[2]) * np.sin(u * 17)
        - 0.18 * np.exp(-(((u - 0.68) / 0.05) ** 2))
    )

    def pos(u, v):
        w = 0.05 + 0.10 * v
        return np.stack(
            [
                (u - 0.5) * 0.92 * (1 - 0.10 * v) + 0.015 * np.sin(v * 9 + u * 4),
                H - 0.24 - 1.75 * v,
                0.045 + w * np.sin(u * 13 + 2 * v + a[3]) * 0.55 + 0.10 * v * v * np.sin(u * 4 + 1),
            ],
            1,
        )

    P, N, T, uv, u, v = cloth(pos, 260, 460, 0.004, (0.92, 1.75), s, hem)
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    C[:, 0] = 0.75 + 0.25 * np.sin(u * 13 + 2 * v + a[3])
    C[:, 1] = 0.5 * st(0.55, 0.9, noise(P, 7, 4, seed=s) * 0.6 + 0.5 + 0.3 * (1 - v))
    C[:, 3] = 0.22 * v * v
    # Löcher: ganze Dreiecke fallen weg, wo das Gewebe durchgescheuert ist
    c = P[T].mean(1)
    loch = noise(c, 5.5, 4, 0.6, seed=s + 3) - 0.30 * (1 - v[T[:, 0]]) > 0.30
    T = T[~loch]
    return [pole, quer, skraw.Part("fahne", P, N, T, uv, C)]


def zapfen(s):
    r = np.random.RandomState(s)
    L = [
        (
            r.uniform(-0.75, 0.75),
            r.uniform(-0.09, 0.09),
            r.uniform(0.12, 0.75) * r.uniform(0.4, 1),
            r.uniform(0.014, 0.034),
        )
        for _ in range(34)
    ]

    def f(p):
        d = np.minimum.reduce([cone(p, (x, 0.03, z), (x + 0.01, -l, z), a, 0.002) for x, z, l, a in L])
        d = smin(d, box(p, (0, 0.035, 0), (0.78, 0.030, 0.12), 0.028), 0.07)
        return d + 0.0035 * np.sin(p[:, 1] * 70 + noise(p, 6) * 3) * st(0, -0.1, p[:, 1]) + 0.0015 * noise(p, 40, 2)

    return [
        solid(
            f,
            (-0.86, -0.80, -0.18),
            (0.86, 0.10, 0.18),
            0.0050,
            IDENT,
            mat="ice",
            col=lambda P, N, C: C.__setitem__((slice(None), 1), 0.8 * st(0.5, 0.9, N[:, 1])),
        )
    ]


def st_(name, f, lo, hi, h, mat="granit"):
    return lambda: [stein(f, lo, hi, h, mat)]


def men(s, H, w, t, lean):
    f, g = monolith(s, H, w, t, lean)
    b = (-w - 0.5, -0.5, -t - 0.25), (w + 0.5, H + 0.25, t + 0.25)
    return lambda: [stein(f, *b, 0.0090), solid(g, *b, 0.0062, IDENT, mat="bann")]


J = {}
for i, a in enumerate(
    ((11, 4.3, 0.74, 0.40, 3), (16, 3.6, 0.64, 0.42, -5), (21, 4.9, 0.82, 0.42, 2), (26, 2.6, 0.72, 0.44, -9))
):
    J["menhir%d" % i] = men(*a)
J["tor"] = st_("tor", tor, (-3.2, -0.3, -0.75), (3.2, 6.6, 0.75), 0.0110, "ruin")
for i, (s, L, H) in enumerate(((3, 4.4, 2.5), (6, 3.2, 1.7), (9, 5.0, 1.25))):
    J["mauer%d" % i] = st_("mauer", *mauer(s, L, H), 0.0095, "ruin")
for i, (H, s, c) in enumerate(((4.6, 40, None), (4.6, 44, 3.6), (4.6, 48, 1.7))):
    J["pfeiler%d" % i] = st_("pfeiler", *saeule(H, s, c), 0.0090, "ruin")
for i in range(2):
    J["trommel%d" % i] = st_("trommel", *trommel(5 + i * 4), 0.0075, "ruin")
for i in range(4):
    J["rock%d" % i] = st_("rock", *fels(90 + i * 3), 0.0085)
J["altar"] = st_("altar", altar, (-1.4, -0.25, -1.4), (1.4, 1.18, 1.4), 0.0062)
J["schale"] = schale
for i in range(3):
    J["relikt%d" % i] = lambda i=i: altes_schwert(3 + i)
for i in range(2):
    J["schild%d" % i] = lambda i=i: schild(4 + i)
    J["banner%d" % i] = lambda i=i: banner(2 + i)
    J["zapfen%d" % i] = lambda i=i: zapfen(7 + i)


def job(n):
    t = time.time()
    if n == "platz":
        platz()
    else:
        skraw.write(os.path.join(OUT, n + ".skraw"), J[n]())
    return n, time.time() - t


if __name__ == "__main__":
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in ["platz", "tor"] + [k for k in J if k != "tor"] if not A or any(n.startswith(a) for a in A)]
    with mp.Pool(min(9, len(L))) as p:
        for n, t in p.imap_unordered(job, L):
            print("  %-10s %.0f s" % (n, t), flush=True)
