"""Klinge des Frostwächters und die Arena: Menhire, Pfeiler, Altar, Trümmer, Eisspitzen, Bannkugel. Aufruf: python
art/ruine.py [Teil …]"""

import sys
from figure import *

IDENT = lambda P: (np.zeros((len(P), 4), np.uint8), np.tile(V(1, 0, 0, 0), (len(P), 1)))


class NoRig:
    @staticmethod
    def bones():
        return []


def one(fig, mat):
    return part(fig, mat)


# ---------------- Großschwert "Gletscher": Klinge entlang +x, flach nach oben
def blade_w(x):
    return 0.062 + 0.018 * np.sin(x * 5.1) + 0.012 * st(1.0, 1.35, x) - 0.074 * st(1.38, 1.62, x)


@one("k", "f_iron")
def klinge():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        w = blade_w(x) * (1 + 0.05 * noise(np.stack([x * 9, 0 * x, np.sign(z) * 3], 1), 1, 3))
        t = 0.0165 - 0.006 * x / 1.6
        k = np.abs(z) / np.maximum(w, 0.004)
        d = np.maximum(np.abs(y) - t * np.clip(1.25 - k**2 * 1.25, 0, 1), (np.abs(z) - w) * 0.8)
        d = smax(d, smax(0.05 - x, x - 1.62, 0.01), 0.006)
        g = np.exp(-((z / 0.013) ** 2)) * st(0.10, 0.16, x) * st(1.30, 1.18, x)
        d = d + 0.005 * g
        r = (np.abs(((x * 13) % 1) - 0.5) < 0.16) | (np.abs(((x * 13 + z * 22) % 1) - 0.5) < 0.10)
        d = d + 0.0025 * r * g
        d = d + noise(p, 22, 3) * 0.0022 * (1 - g) - 0.004 * np.clip(noise(p, V(30, 8, 30), 1, seed=3) - 0.5, 0, 1)
        # Parierstange aus Stahlhaken
        for s in (-1, 1):
            d = smin(
                d,
                poly(
                    p * V(1, 1, s),
                    [(0.035, 0, 0), (0.030, 0, 0.10), (0.075, 0, 0.175), (0.150, 0, 0.195)],
                    [0.026, 0.021, 0.015, 0.002],
                ),
                0.012,
            )
        d = smin(d, box(p, (0.035, 0, 0), (0.034, 0.026, 0.050), 0.010), 0.01)
        return smin(d, box(p, (-0.44, 0, 0), (0.028, 0.026, 0.028), 0.010, rot("x", 45)), 0.006)

    return solid(
        f,
        (-0.49, -0.05, -0.22),
        (1.66, 0.05, 0.22),
        0.0019,
        IDENT,
        col=lambda P, N, C: C.__setitem__(
            (slice(None), 3),
            0.75 * st(0.45, 0.8, noise(P, 9, 4, 0.6, seed=4) * 0.5 + 0.5 + 0.3 * st(0.6, 1.6, P[:, 0])),
        ),
    )


@one("k", "f_leder")
def griff():
    return solid(
        lambda p: (
            cyl(p, (-0.425, 0, 0), (0.012, 0, 0), 0.0175)
            - 0.0022 * np.abs(np.sin(p[:, 0] * 150 + np.arctan2(p[:, 2], p[:, 1])))
            + noise(p, 60, 2) * 0.0008
        ),
        (-0.45, -0.03, -0.03),
        (0.03, 0.03, 0.03),
        0.0011,
        IDENT,
    )


@one("k", "f_ice")
def eisschneide():
    r = np.random.RandomState(3)
    L = []
    for s in (-1, 1):
        for x in np.arange(0.16, 1.50, 0.035):
            L.append(
                (
                    V(x, r.uniform(-0.006, 0.006), s * (blade_w(np.array([x]))[0] - 0.012)),
                    V(r.uniform(0.5, 1.5), r.normal(0, 0.12), s * 1.0),
                    r.uniform(0.022, 0.060) * (1 + 0.5 * (x > 1.0)),
                    r.uniform(0.007, 0.013),
                    r.uniform(0, 6),
                )
            )
    for k in range(5):
        L.append(
            (
                V(1.46 + 0.03 * k, 0, r.uniform(-0.02, 0.02)),
                V(1, r.normal(0, 0.1), r.normal(0, 0.15)),
                r.uniform(0.10, 0.20),
                0.014,
                k,
            )
        )
    return solid(
        lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 50, 2) * 0.0008,
        (0.10, -0.05, -0.20),
        (1.85, 0.05, 0.20),
        0.0017,
        IDENT,
    )


@one("k", "f_glut")
def runen():
    return solid(
        lambda p: np.maximum(
            np.maximum(np.abs(p[:, 1]) - 0.0085, np.abs(p[:, 2]) - 0.0095), np.abs(p[:, 0] - 0.67) - 0.52
        ),
        (0.14, -0.02, -0.02),
        (1.2, 0.02, 0.02),
        0.0022,
        IDENT,
    )


# ---------------------------------------------------------------- Steine
def fels(d, p, s, a=0.03):
    return (
        d
        + a * noise(p, 1.7, 4, 0.55, seed=s)
        + a * 0.35 * np.abs(noise(p, 5.5, 3, seed=s + 1))
        + 0.004 * noise(p, 38, 3, seed=s + 2)
        - a * 0.5 * np.clip(noise(p, V(1, 6, 1), 2, seed=s + 3) - 0.3, 0, 1)
    )


def menhir(s, H, w, t, lean, runes=True):
    def f(p):
        q = p @ rot("z", lean).T
        y = q[:, 1]
        k = 1 - 0.28 * st(0.2, 1, y / H) - 0.10 * np.sin(y * 2.1 + s)
        b = np.stack([q[:, 0] / k, y, q[:, 2] / k], 1)
        d = box(b, (0, H / 2 - 0.3, 0), (w, H / 2 + 0.3, t), 0.10) * 0.8
        d = smax(d, plane(q, (0, H * 0.93, 0), (0.35 * np.sin(s * 3), 1, 0.3 * np.cos(s * 2))), 0.08)
        d = fels(d, p, s, 0.055)
        if runes:
            z = np.abs(q[:, 2]) - t * k
            u = q[:, 0]
            band = np.exp(-((z / 0.12) ** 2)) * st(H * 0.24, H * 0.30, y) * st(H * 0.82, H * 0.74, y)
            r = np.abs(np.sqrt(u**2 + (y - H * 0.52) ** 2) - w * 0.52)
            d = d + 0.016 * np.exp(-((r / 0.014) ** 2)) * band
            g = y * 3.1
            i = np.floor(g)
            h = np.sin(i * 12.9 + s * 7.7) * 43.7
            a = (h - np.floor(h) - 0.5) * 2.4
            e = np.minimum(np.abs(u - a * (g - i - 0.5) * 0.22), np.abs(u + 0.10 * np.sign(a)))
            d = d + 0.018 * np.exp(-((e / 0.011) ** 2)) * band * (np.abs(g - i - 0.5) < 0.40) * (np.abs(u) < w * 0.42)
        return d

    return f, H, w, t


def stein(name, f, lo, hi, h):
    def g():
        return solid(
            f,
            lo,
            hi,
            h,
            IDENT,
            col=lambda P, N, C: C.__setitem__(
                (slice(None), 1), st(0.45, 0.85, N[:, 1] + noise(P, 5, 3, seed=9) * 0.35) * 0.9
            ),
        )

    g.__name__ = name
    return g


STONES = {}
for i, (H, w, t, lean) in enumerate(
    ((4.2, 0.72, 0.34, 3), (3.5, 0.62, 0.38, -5), (4.8, 0.80, 0.36, 2), (2.3, 0.70, 0.40, -9))
):
    f, *_ = menhir(11 + i * 5, H, w, t, lean)
    STONES["menhir%d" % i] = (f, (-1.5, -0.45, -0.9), (1.5, H + 0.3, 0.9), 0.017)


def pfeiler(H, s, broken):
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        r = np.sqrt(x * x + z * z)
        a = np.arctan2(z, x)
        d = np.maximum(r - (0.52 - 0.03 * y / H) + 0.022 * np.abs(np.cos(a * 8)) ** 0.6, np.abs(y - H / 2) - H / 2)
        d = groove(d, ((y / 1.15 + 0.5) % 1 - 0.5) * 1.15, 0.012, 0.03)
        d = np.minimum(d, box(p, (0, 0.16, 0), (0.78, 0.20, 0.78), 0.03))
        d = smin(d, torus(p, (0, 0.44, 0), 0.55, 0.09), 0.04)
        if broken:
            d = smax(d, plane(p, (0, H * 0.80, 0), (0.42, 1, 0.25)) + 0.14 * noise(p, 2.4, 4, 0.6, seed=s), 0.02)
        else:
            d = np.minimum(d, box(p, (0, H + 0.10, 0), (0.74, 0.16, 0.74), 0.03))
            d = smin(d, torus(p, (0, H - 0.12, 0), 0.52, 0.10), 0.05)
        return fels(d, p, s, 0.020)

    return f


STONES["pfeiler0"] = (pfeiler(4.6, 40, False), (-1, -0.15, -1), (1, 5.0, 1), 0.017)
STONES["pfeiler1"] = (pfeiler(4.2, 44, True), (-1, -0.15, -1), (1, 4.6, 1), 0.017)
STONES["pfeiler2"] = (pfeiler(2.2, 48, True), (-1, -0.15, -1), (1, 2.6, 1), 0.015)


def altar(p):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    o = lambda r: np.maximum(np.maximum(np.abs(x), np.abs(z)), (np.abs(x) + np.abs(z)) * 0.7071) - r
    d = np.maximum(o(1.15), np.abs(y - 0.0) - 0.16)
    d = np.minimum(d, np.maximum(o(0.80), np.abs(y - 0.10) - 0.24))
    d = np.minimum(d, np.maximum(o(0.42 + 0.10 * np.abs(y - 0.62)), np.abs(y - 0.62) - 0.34))
    d = np.minimum(d, np.maximum(o(0.58), np.abs(y - 1.00) - 0.085))
    r = np.sqrt(x * x + z * z)
    a = np.arctan2(z, x)
    top = st(1.05, 1.08, y)
    d = (
        d
        + 0.020 * np.exp(-(((r - 0.44) / 0.014) ** 2)) * top
        + 0.020 * np.exp(-(((r - 0.32) / 0.012) ** 2)) * top
        + 0.018 * (np.abs(((a * 12 / np.pi) % 1) - 0.5) < 0.10) * (np.abs(r - 0.38) < 0.045) * top
    )
    d = smax(d, -box(p, (0, 1.10, 0), (0.014, 0.30, 0.075), 0.004), 0.004)
    s = np.abs(y - 0.62)
    d = d + 0.014 * np.exp(-(((s - 0.16) / 0.012) ** 2))
    return fels(d, p, 60, 0.016)


STONES["altar"] = (altar, (-1.25, -0.25, -1.25), (1.25, 1.15, 1.25), 0.0085)
for i in range(4):

    def tr(p, i=i):
        M = rot("y", 37 * i) @ rot("z", 22 + 31 * i)
        return fels(
            smax(
                box(p, (0, 0, 0), (0.42 - 0.05 * i, 0.24 + 0.02 * i, 0.30), 0.03, M),
                plane(p, (0.16, 0.10, 0), (1, 0.8 * np.cos(i), 0.5)) * 1.0 + 0.05 * noise(p, 4, 3, seed=i),
                0.02,
            ),
            p,
            70 + i,
            0.024,
        )

    STONES["truemmer%d" % i] = (tr, (-0.65, -0.65, -0.65), (0.65, 0.65, 0.65), 0.0075)


def eisspitze(s):
    r = np.random.RandomState(s)
    L = [(V(0, -0.35, 0), V(0.1 * r.normal(), 1, 0.1 * r.normal()), 2.1, 0.17, 1.0)] + [
        (
            V(np.cos(a), 0, np.sin(a)) * r.uniform(0.05, 0.20) + V(0, -0.3, 0),
            V(np.cos(a) * r.uniform(0.25, 0.8), 1, np.sin(a) * r.uniform(0.25, 0.8)),
            r.uniform(0.7, 1.6),
            r.uniform(0.06, 0.12),
            a,
        )
        for a in np.linspace(0, 6.28, 10)[:-1]
    ]
    return lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 7, 3) * 0.012 + noise(p, 40, 2) * 0.002


for i in range(2):
    STONES["eis%d" % i] = (eisspitze(20 + i), (-1.2, -0.5, -1.2), (1.2, 2.1, 1.2), 0.0095)
MATS = {"eis0": "ice", "eis1": "ice", "altar": "stein"} | {"menhir%d" % i: "stein" for i in range(4)}


# ---------------- Kiefern: Stamm und Äste als Schläuche, Nadeln als Büschel
def tube(P, R_, n, u0=0.0):
    """Schlauch entlang von Punkten P (M,3) mit Radien"""
    d = np.gradient(P, axis=0)
    d /= ln(d)[:, None]
    s = np.cross(d, V(0.3, 0.1, 1.0))
    s /= ln(s)[:, None]
    b = np.cross(d, s)
    a = np.linspace(0, 2 * np.pi, n + 1)
    c = np.cos(a), np.sin(a)
    N = s[:, None] * c[0][None, :, None] + b[:, None] * c[1][None, :, None]
    pos = P[:, None] + N * R_[:, None, None]
    L = np.concatenate([[0], np.cumsum(ln(np.diff(P, axis=0)))])
    uv = np.stack(np.broadcast_arrays((a / (2 * np.pi) * max(0.35, 2 * np.pi * R_.max()))[None], L[:, None] + u0), -1)
    i = np.arange((len(P) - 1) * (n + 1)).reshape(-1, n + 1)[:, :-1].ravel()
    w = n + 1
    T = np.concatenate([np.stack([i, i + w, i + w + 1], 1), np.stack([i, i + w + 1, i + 1], 1)])
    q = pos.reshape(-1, 3)
    m = N.reshape(-1, 3)
    k = np.cross(q[T[:, 1]] - q[T[:, 0]], q[T[:, 2]] - q[T[:, 0]])
    T = T if (k * m[T[:, 0]]).sum() > 0 else T[:, ::-1]
    return q.astype(F), m.astype(F), T, uv.reshape(-1, 2).astype(F)


def kiefer(seed, H, lush):
    r = np.random.RandomState(seed)
    y = np.linspace(-0.5, H, 160)
    bend = np.stack([0.10 * np.sin(y * 0.42 + seed), y, 0.10 * np.cos(y * 0.36 + seed * 2)], 1).astype(F)
    rad = (0.030 * H * (1 - np.clip(y / H, 0, 1)) ** 0.85 + 0.012) * (1 + 0.6 * np.exp(-np.clip(y, 0, 9) * 3.2))
    q, m, T, uv = tube(bend, rad, 56)
    h = noise(np.stack([uv[:, 0] * 6, uv[:, 1] * 1.2, 0 * uv[:, 0]], 1), 1, 3) * 0.012
    q = q + m * h[:, None]
    col = np.stack(
        [
            0.75 + 0 * h,
            0.7
            * st(
                0.55,
                0.95,
                m[:, 0] * 0.6 + 0.8 * noise(np.stack([m[:, 0] * 2.2, q[:, 1] * 1.7, m[:, 2] * 2.2], 1), 1, 3),
            ),
            0.5 + 0 * h,
            0 * h,
        ],
        1,
    )
    parts = [skraw.Part("log", q, m, T, uv, col)]
    BP, BR, ND = [], [], []
    k = 0
    yy = H * 0.13
    while yy < H * 0.985:
        t = yy / H
        n = r.randint(5, 8)
        ln_ = (1 - t) ** 0.72 * H * 0.27 * lush + 0.18
        for j in range(n):
            if r.rand() < 0.10 + 0.25 * (t < 0.22):
                continue
            a = k * 0.9 + j * 2 * np.pi / n + r.normal(0, 0.18)
            L = ln_ * r.uniform(0.70, 1.12)
            s = np.linspace(0, 1, 12)
            c = np.array([np.interp(yy, y, bend[:, 0]), yy + r.normal(0, 0.05), np.interp(yy, y, bend[:, 2])])
            up = 0.22 * t - 0.05
            sag = 0.34 + 0.12 * r.rand()
            P = np.stack(
                [c[0] + np.cos(a) * L * s, c[1] + L * (up * s - sag * s**1.8 + 0.20 * s**5), c[2] + np.sin(a) * L * s],
                1,
            ).astype(F)
            BP.append((P, 0.012 + 0.013 * L * (1 - s) ** 0.8))
            # Seitenzweige mit Nadeln
            m_ = int(7 + L * 13)
            for i in range(m_):
                u = 0.14 + 0.86 * (i + r.rand() * 0.6) / m_
                b = np.array([np.interp(u, s, P[:, d]) for d in range(3)])
                side = 1 if i % 2 else -1
                an = a + side * (1.05 - 0.55 * u) + r.normal(0, 0.12)
                l = (L * 0.34 * (1 - u) ** 0.6 + 0.13) * r.uniform(0.7, 1.15)
                e = np.stack(
                    [b + np.array([np.cos(an), -0.16 - 0.30 * g, np.sin(an)]) * l * g for g in np.linspace(0, 1, 5)]
                ).astype(F)
                ND.append((e, l, u))
            ND.append((P[7:], L * 0.4, 1.0))
        yy += (0.22 + 0.20 * (1 - t)) * H / 9 * r.uniform(0.8, 1.2)
        k += 1
    out = [tube(P, R_, 7) for P, R_ in BP]
    o = np.cumsum([0] + [len(x[0]) for x in out])
    parts.append(
        skraw.Part(
            "log",
            np.concatenate([x[0] for x in out]),
            np.concatenate([x[1] for x in out]),
            np.concatenate([x[2] + k for x, k in zip(out, o)]),
            np.concatenate([x[3] for x in out]),
            None,
        )
    )
    p, d, nn, ph = [], [], [], []
    for e, l, u in ND:
        c = max(4, int(l * 50))
        g = np.linspace(0.04, 1, c)
        q = np.stack([np.interp(g, np.linspace(0, 1, len(e)), e[:, i]) for i in range(3)], 1)
        ax = e[-1] - e[0]
        ax = ax / np.linalg.norm(ax)
        for z in range(4):
            n_ = r.normal(0, 1, (c, 3))
            n_[:, 1] *= 0.55
            n_ -= (n_ @ ax)[:, None] * ax
            n_ /= ln(n_)[:, None]
            p.append(q)
            nn.append(n_)
            d.append(n_ * 0.75 + ax * 0.85)
            ph.append(np.full(c, l))
    p, d, nn = [np.concatenate(x).astype(F) for x in (p, d, nn)]
    P, N, T, uv, C, root = fur(p, nn, d, 0.112, 0.0072, seed, segs=1, curl=0.12)
    N = N * 0.45 + nn[root] * 0.4 + V(0, 0.55, 0)
    N /= ln(N)[:, None]
    dist = np.sqrt((p[:, [0, 2]] ** 2).sum(1))
    inner = st(0, 1, dist / ((1 - np.clip(p[:, 1] / H, 0, 1)) ** 0.72 * H * 0.27 + 0.2))
    C[:, 0] = 0.35 + 0.65 * inner[root]
    C[:, 1] = st(0.15, 0.75, noise(p, 2.2, 3, seed=3) + nn[:, 1] * 0.55 + 0.25)[root] * 0.95
    C[:, 3] = (0.02 + 0.10 * inner)[root]
    parts.append(skraw.Part("needles", P, N, T, uv, C))
    return parts


def busch(s, H, l):
    def g():
        return kiefer(s, H, l)

    g.__name__ = "baum"
    return g


if __name__ == "__main__":
    A = sys.argv[1:]
    ok = lambda n: not A or any(n.startswith(a) for a in A)
    if ok("gletscher"):
        build("k", "gletscher", NoRig)
import multiprocessing as mp


def job(a):
    kind, n = a
    t = time.time()
    if kind == "b":
        parts = kiefer(*n[1:])
        name = n[0]
    else:
        f, lo, hi, h = STONES[n]
        x = stein(n, f, lo, hi, h)()
        x.mat = MATS.get(n, "ruin")
        parts = [x]
        name = n
    skraw.write(os.path.join(OUT, name + ".skraw"), parts)
    return name, time.time() - t


if __name__ == "__main__":
    J = [("s", n) for n in STONES if ok(n)] + [
        ("b", b)
        for b in (
            ("kiefer0", 3, 9.5, 1.0),
            ("kiefer1", 8, 7.2, 1.15),
            ("kiefer2", 14, 12.0, 0.85),
            ("kiefer3", 21, 4.2, 1.25),
        )
        if ok(b[0])
    ]
    if J:
        with mp.Pool(min(9, len(J))) as p:
            for n, t in p.imap_unordered(job, J):
                print("  %-10s %.0f s" % (n, t), flush=True)
