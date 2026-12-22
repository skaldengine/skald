"""Der Wanderer: Kapuze, Umhang, Lederwams, Fellkragen. Aufruf: python art/wanderer.py [Teile, die neu gebaut werden
sollen]"""

import sys
from figure import *

R = Rig()
TR = trunk(
    [
        (0.80, 0.150, 0.112, 0.0),
        (0.90, 0.163, 0.118, 0.0),
        (0.96, 0.160, 0.115, 0.0),
        (1.05, 0.142, 0.101, 0.004),
        (1.12, 0.136, 0.098, 0.008),
        (1.24, 0.154, 0.112, 0.014),
        (1.34, 0.170, 0.118, 0.018),
        (1.41, 0.168, 0.108, 0.020),
        (1.46, 0.120, 0.088, 0.022),
        (1.50, 0.070, 0.066, 0.022),
        (1.56, 0.056, 0.058, 0.014),
    ]
)
TOP = ["hips", "spine", "chest", "neck", "clav", "arm"]


# Umhang: Winkel um den Körper, hinten = 0
def cape_pos(u, v, folds=True):
    a = (u - 0.5) * 2
    th = a * (1.92 - 0.62 * st(0, 0.5, v))
    w = st(0, 0.30, v)
    r = 0.188 + 0.215 * w + 0.095 * v
    y = 1.462 - 0.055 * np.abs(a) ** 2 * (1 - w) - 1.13 * v
    x = np.sin(th) * r * (1.12 - 0.10 * w)
    z = np.cos(th) * r * (0.88 + 0.05 * w) + 0.030 + 0.055 * v
    if folds:
        s = noise(np.stack([u * 3, v * 1.2, 0 * u], 1), 1, 2, seed=5)
        k = st(0.02, 0.5, v) * (0.014 + 0.020 * v)
        f = np.cos(u * 2 * np.pi * 8.5 + s * 3.2 + v * 1.3) + 0.35 * np.cos(u * 2 * np.pi * 19 + s * 6)
        e = (
            noise(np.stack([u * 22, v * 26, 0 * u], 1), 1, 3, seed=6) * 0.0035
            + noise(np.stack([u * 60, v * 70, 0 * u], 1), 1, 2, seed=8) * 0.0012
        )
        x = x + np.sin(th) * (f * k + e)
        z = z + np.cos(th) * (f * k + e)
    return np.stack([x, y, z], 1).astype(F)


CC, CR = 7, 6
g = cape_pos(np.repeat(np.linspace(0, 1, CC), CR + 1), np.tile(np.linspace(0, 1, CR + 1), CC), False).reshape(
    CC, CR + 1, 3
)
R.sheet("cape", "chest", g)
SC, SR = 10, 3


def skirt_ring(th, v):
    r = 0.172 + 0.085 * v
    return np.stack([np.sin(th) * r * 1.02, 1.0 - 0.44 * v, -np.cos(th) * r * 0.84], 1).astype(F)


g = skirt_ring(np.repeat(np.arange(SC) / SC * 2 * np.pi, SR + 1), np.tile(np.linspace(0, 1, SR + 1), SC)).reshape(
    SC, SR + 1, 3
)
R.sheet("skirt", "hips", g)


def arm_d(p, prof):
    return limb(p, R.A - R.d * 0.02, R.W + R.d * 0.0, prof)


def folds(p, c, ax, f, amp, k=0.09):
    """Stoffstauchung um ein Gelenk"""
    q = p - c
    h = q @ ax
    return amp * np.exp(-((h / k) ** 2)) * np.sin(h * f + noise(p, 14, 2, seed=2) * 5)


def body(p):
    q = mirror(p)
    return smin(TR(p, 0.006), arm_d(q, [(0, 0.066), (0.35, 0.056), (0.55, 0.050), (1, 0.036)]), 0.06)


def all_(p):
    q = mirror(p)
    return uni(body(p), cone(q, R.H, R.N, 0.09, 0.062), cone(q, R.N, R.F, 0.062, 0.05))


W_ = lambda names, k=0.07: lambda P: R.weights(P, names, k)


@part("w", "w_tunic")
def hemd():
    def f(p):
        q = mirror(p)
        a = arm_d(q, [(0, 0.070), (0.3, 0.061), (0.5, 0.057), (0.62, 0.058), (0.86, 0.050), (1, 0.040)])
        a = a + folds(q, R.E, R.d, 95, 0.0045, 0.11) + folds(q, R.A + R.d * 0.07, R.d, 80, 0.003, 0.07)
        t = TR(p, 0.010) + noise(p, V(5, 26, 5), 2, seed=9) * 0.004
        d = smin(t, a, 0.055) + noise(p, 34, 2, seed=1) * 0.0016
        return smax(smax(d, 0.93 - p[:, 1], 0.01), (q - R.W) @ R.d + 0.012, 0.01)

    return solid(f, (-0.62, 0.90, -0.16), (0.62, 1.54, 0.17), 0.0022, W_(TOP + ["fore"]))


@part("w", "w_tunic")
def rock():
    # Schoß des Hemds: offene Bahn, vorne geschlitzt
    def pos(u, v):
        th = 0.16 + u * (2 * np.pi - 0.32) + (u - 0.5) * -0.55 * v
        s = noise(np.stack([np.sin(th), np.cos(th), v], 1), 1.6, 2, seed=3)
        r = (
            0.170
            + 0.088 * v
            + (0.004 + 0.017 * v) * np.cos(th * 15 + s * 3)
            + noise(np.stack([u * 40, v * 18, 0 * u], 1), 1, 3, seed=4) * 0.0025
        )
        return np.stack(
            [np.sin(th) * r * 1.02, 1.005 - 0.46 * v + 0.02 * np.cos(th * 2) * v, -np.cos(th) * r * 0.84], 1
        ).astype(F)

    hem = lambda u: 0.95 + 0.05 * noise(np.stack([u * 14, 0 * u, 0 * u], 1), 1, 3, seed=12)
    P, N, T, uv, u, v = cloth(pos, 620, 210, 0.006, (1.3, 0.46), 1, hem)
    th = 0.16 + u * (2 * np.pi - 0.32)
    J, W = R.sheet_weights("skirt", th / (2 * np.pi), v, True)
    top = R.weights(P, ["hips"], 0.1)
    J, W = R.blend(top, (J, W), st(0.03, 0.25, v))
    C = np.stack(
        [
            0.55 + 0.45 * st(0, 0.9, v),
            0.55 * st(0.86, 1, v + noise(P, 40, 2) * 0.08),
            0.5 + 0.4 * noise(P, 9, 2),
            0 * u,
        ],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("w", "w_leather")
def wams():
    def f(p):
        q = mirror(p)
        t = TR(p, 0.017) + noise(p, 18, 2, seed=5) * 0.0018
        reg = uni()
        return t

    def f(p):
        q = mirror(p)
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        d = smin(TR(p, 0.016), ball(q, R.A + V(-0.022, -0.012, 0), 0.074), 0.035) + noise(p, 16, 2, seed=5) * 0.0016
        # Steppnähte: senkrechte Bahnen und Rauten auf der Brust
        th = np.arctan2(x, -z)
        lin = np.abs(((th * 5.2 / np.pi + 0.5) % 1) - 0.5) * 0.105
        d = d + 0.0030 * np.exp(-((lin / 0.0022) ** 2)) * st(1.03, 1.06, y)
        s = np.abs(((y * 36) % 1) - 0.5)
        d = d - 0.0011 * np.exp(-(((lin - 0.0055) / 0.0014) ** 2)) * (s < 0.30)
        for yy in (1.17, 1.29):
            d = d + 0.0028 * np.exp(-(((y - yy - 0.01 * np.cos(th * 2)) / 0.0024) ** 2))
        reg = smax(1.015 - y, y - 1.445, 0.02)
        arm = cone(q, R.A - V(0.01, 0, 0), R.A + R.d * 0.3, 0.062, 0.088)
        reg = smax(reg, -(arm), 0.012)
        nk = ell(p, (0, 1.50, -0.03), (0.098, 0.085, 0.13))
        reg = smax(reg, -nk, 0.012)
        fr = np.where(z < 0, 0.0045 - np.abs(x - 0.012 * np.sin(y * 9)), -1.0)
        reg = np.maximum(reg, fr)
        return plate(d, reg, 0.0045, 0.0035, 0.006)

    def col(P, N, C):
        C[:, 3] = 0.55 * st(0.35, 0.75, noise(P, 11, 3, seed=8) * 0.5 + 0.5) * st(0.0, 0.5, 1 - C[:, 0])

    return solid(f, (-0.27, 0.99, -0.18), (0.27, 1.50, 0.19), 0.0018, W_(TOP), env=lambda p: TR(p, 0.010), col=col)


@part("w", "w_leather2")
def gurte():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        b = plate(TR(p, 0.026), np.abs(y - 1.005 - 0.004 * np.sin(x * 9)) - 0.024, 0.005, 0.0022, 0.004)
        n = V(0.60, -0.76, 0.25)
        n = n / np.linalg.norm(n)
        q = (p - V(0, 1.25, 0)) @ n
        s = plate(TR(p, 0.0265), smax(np.abs(q) - 0.019, 0.97 - y, 0.01), 0.005, 0.002, 0.004)
        s = s + 0.0008 * (np.abs(np.abs(q) - 0.0135) < 0.0012) * (np.abs(((y * 70) % 1) - 0.5) < 0.28)
        d = smin(b, s, 0.004)
        d = d + noise(p, 60, 2) * 0.0005
        for i in range(9):
            a = -1.9 + i * 0.16
            d = np.maximum(
                d,
                -cone(
                    p,
                    (np.sin(a) * 0.1, 1.005, -np.cos(a) * 0.1),
                    (np.sin(a) * 0.25, 1.005, -np.cos(a) * 0.25),
                    0.0026,
                    0.0026,
                ),
            )
        # Taschen
        for c, h, r in (
            ((0.158, 0.955, 0.045), (0.036, 0.046, 0.024), 82),
            ((-0.150, 0.945, 0.070), (0.030, 0.040, 0.022), -66),
            ((0.105, 0.945, 0.118), (0.040, 0.036, 0.020), 30),
        ):
            M = rot("y", r)
            L = loc(p, c, M)
            e = box(L, (0, 0, 0), h, 0.012)
            e = e + 0.004 * noise(p, 30, 2, seed=11)
            lid = box(L, (0, h[1] * 0.38, -0.003), (h[0] + 0.003, h[1] * 0.62, h[2] + 0.003), 0.012)
            lid = smax(lid, -(L[:, 1] - (-0.25 * h[1] + 0.35 * h[1] * (L[:, 0] / h[0]) ** 2)), 0.004)
            e = smin(e, lid, 0.002)
            e = np.minimum(e, ball(L, (0, -0.05 * h[1], -h[2] - 0.004), 0.0055))
            d = np.minimum(d, e)
        return d

    return solid(
        f,
        (-0.24, 0.87, -0.19),
        (0.24, 1.47, 0.20),
        0.0017,
        W_(["hips", "spine", "chest"], 0.08),
        env=lambda p: TR(p, 0.017),
    )


@part("w", "w_gold")
def beschlag():
    def f(p):
        q = p - V(0.012, 1.005, -0.140)
        fr = np.abs(box(q, (0, 0, 0), (0.026, 0.030, 0.004), 0.006)) - 0.0
        fr = smax(
            box(q, (0, 0, 0), (0.027, 0.031, 0.0045), 0.006), -box(q, (0, 0, 0), (0.017, 0.021, 0.02), 0.004), 0.003
        )
        d = np.minimum(fr, cone(q, (-0.02, 0, -0.003), (0.021, 0, -0.005), 0.0026, 0.002))
        for s in (-1, 1):
            d = np.minimum(d, box(q, (s * 0.040, 0, 0.002), (0.004, 0.025, 0.003), 0.002))
        n = V(0.60, -0.76, 0.25)
        n = n / np.linalg.norm(n)
        c = V(-0.075, 1.31, -0.128)
        M = look(np.cross(n, V(0, 0, -1)), (0, 0, -1))
        L = loc(p, c, M)
        d = np.minimum(
            d,
            smax(
                box(L, (0, 0, 0), (0.027, 0.017, 0.005), 0.005), -box(L, (0, 0, 0), (0.0195, 0.010, 0.02), 0.003), 0.002
            ),
        )
        # Schließe des Umhangs: zwei Scheiben mit Wirbel
        for s in (-1, 1):
            e = p - V(s * 0.088, 1.432, -0.088)
            E = loc(e, (0, 0, 0), look(V(s * 0.45, 0.25, -0.9)))
            r = np.sqrt(E[:, 0] ** 2 + E[:, 2] ** 2)
            a = np.arctan2(E[:, 2], E[:, 0])
            k = (
                np.maximum(r - 0.024, np.abs(E[:, 1]) - 0.004 - 0.002 * np.cos(a * 3 + r * 260) * st(0.022, 0.012, r))
                - 0.001
            )
            d = np.minimum(d, k)
        for i in range(12):
            t = i / 11
            c = (
                V(-0.088, 1.432, -0.092) * (1 - t)
                + V(0.088, 1.432, -0.092) * t
                - V(0, 0.038 * np.sin(t * np.pi), 0.034 * np.sin(t * np.pi))
            )
            d = np.minimum(d, torus(p, c, 0.0062, 0.0016, rot("x", 90 if i % 2 else 20)))
        return d

    return solid(f, (-0.13, 0.96, -0.19), (0.13, 1.47, -0.05), 0.0011, W_(["hips", "spine", "chest"], 0.06))


@part("w", "w_leather")
def armschienen():
    a, b = R.E + R.d * 0.045, R.W - R.d * 0.012
    L = np.linalg.norm(b - a)

    def f(p):
        q = mirror(p)
        h = (q - a) @ R.d
        d = limb(q, a, b, [(0, 0.057), (0.4, 0.053), (1, 0.042)])
        d = d + noise(p, 40, 2) * 0.0008
        o = -((q - a) @ R.inw)
        s = plate(d, smax(-h, h - L, 0.01), 0.0045, 0.0035, 0.005)
        sp = np.abs(q[:, 2]) - 0.026 + 0.010 * np.abs(h / L - 0.5)
        s = np.minimum(
            s,
            plate(
                d - 0.005,
                smax(smax(-h + 0.012, h - L + 0.012, 0.01), np.where(o > 0, sp, 1), 0.01),
                0.0045,
                0.003,
                0.004,
            ),
        )
        for t in (0.16, 0.5, 0.84):
            s = np.minimum(s, plate(d - 0.0035, np.abs(h - L * t) - 0.0085, 0.003, 0.001, 0.003))
        return s

    return solid(f, (-0.60, 0.96, -0.09), (0.60, 1.22, 0.13), 0.0016, W_(["arm", "fore", "hand"], 0.04))


@part("w", "w_iron")
def schnallen():
    a, b = R.E + R.d * 0.045, R.W - R.d * 0.012
    L = np.linalg.norm(b - a)
    M = np.stack([V(0, 0, 1), R.d, -R.inw], 1)

    def f(p):
        q = mirror(p)
        d = None
        for t, r in ((0.16, 0.063), (0.5, 0.058), (0.84, 0.051)):
            c = a + R.d * L * t + V(0, 0, -r * 0.98)
            q2 = loc(q, c, np.stack([-R.inw, R.d, V(0, 0, -1)], 1))
            e = smax(
                box(q2, (0, 0, 0), (0.0105, 0.0115, 0.0022), 0.003),
                -box(q2, (0, 0, 0), (0.0065, 0.0075, 0.01), 0.002),
                0.0015,
            )
            e = np.minimum(e, cone(q2, (-0.009, 0, 0.001), (0.009, 0, 0.002), 0.0013, 0.0011))
            d = e if d is None else np.minimum(d, e)
        h = (q - a) @ R.d
        o = limb(q, a, b, [(0, 0.069), (0.4, 0.065), (1, 0.054)])
        s = -((q - a) @ R.inw)
        for t in (0.16, 0.5, 0.84):
            for z in (-0.018, 0.018):
                d = np.minimum(d, ball(q, a + R.d * L * t - R.inw * (0.0655 - 0.012 * t) + V(0, 0, z), 0.0042))
        # Schulterstück links aus drei Lamellen
        l = -p[:, 0]
        pl = p * V(-1, 1, 1)
        for i in range(3):
            c = R.A + R.d * (0.004 + 0.034 * i)
            k = ell(pl, c, (0.086 - 0.007 * i, 0.082 - 0.006 * i, 0.088 - 0.006 * i))
            hh = (pl - R.A) @ R.d
            d = np.minimum(
                d,
                plate(
                    k + noise(p, 26, 2) * 0.0008,
                    smax(
                        smax(-(hh + 0.045 - 0.036 * i), hh - 0.018 - 0.036 * i, 0.004), R.A[0] - 0.030 - pl[:, 0], 0.01
                    ),
                    0.0032,
                    0.0028,
                    0.004,
                ),
            )
        return d

    return solid(f, (-0.60, 0.96, -0.11), (0.60, 1.56, 0.13), 0.0013, W_(["clav", "arm", "fore", "hand"], 0.035))


@part("w", "w_glove")
def haende():
    def f(p):
        q = mirror(p)
        d = hand(R, q, 1.05)
        h = (q - R.W) @ R.d
        d = smin(d, limb(q, R.W - R.d * 0.035, R.W + R.d * 0.01, [(0, 0.034), (1, 0.031)]), 0.012)
        return d + noise(p, 70, 2) * 0.0006 + folds(q, R.W, R.d, 330, 0.0010, 0.018)

    return solid(f, (-0.66, 0.82, -0.08), (0.66, 1.06, 0.09), 0.0012, W_(["fore", "hand", "fingers"], 0.028))


@part("w", "w_pants")
def hose():
    def f(p):
        q = mirror(p)
        d = smin(
            limb(q, R.H + V(-0.005, 0.02, 0), R.N, [(0, 0.098), (0.35, 0.088), (0.8, 0.066), (1, 0.064)]),
            limb(q, R.N, R.F, [(0, 0.064), (0.3, 0.060), (1, 0.045)]),
            0.03,
        )
        d = smin(d, TR(p, 0.002), 0.03)
        d = np.maximum(d, p[:, 1] - 1.0)
        return (
            d
            + folds(q, R.N, V(0, 1, 0), 85, 0.0045, 0.10)
            + folds(q, R.H - V(0, 0.06, 0), V(0.1, 1, 0), 60, 0.004, 0.08)
            + noise(p, V(20, 9, 20), 2, seed=6) * 0.003
            + noise(p, 60, 2) * 0.0008
        )

    return solid(f, (-0.23, 0.22, -0.15), (0.23, 1.0, 0.15), 0.0024, W_(["hips", "leg", "shin"], 0.08))


@part("w", "w_boot")
def stiefel():
    def f(p):
        q = mirror(p)
        x, y, z = q[:, 0], q[:, 1], q[:, 2]
        s = (
            limb(q, V(R.N[0], 0.40, 0), R.F, [(0, 0.070), (0.35, 0.066), (0.8, 0.052), (1, 0.053)])
            + noise(p, V(10, 24, 10), 2, seed=3) * 0.0035
            + folds(q, R.F + V(0, 0.035, 0), V(0, 1, 0), 150, 0.003, 0.04)
        )
        fx = x - R.F[0] + (z + 0.02) * 0.10
        Q = np.stack([fx, y, z], 1)
        ft = smin(
            ell(Q, (0, 0.060, 0.035), (0.044, 0.055, 0.055)),
            smin(
                ell(Q, (0, 0.045, -0.075), (0.047, 0.043, 0.085)),
                ell(Q, (0.004, 0.032, -0.135), (0.043, 0.030, 0.052)),
                0.04,
            ),
            0.04,
        )
        d = smin(smax(s, y - 0.41, 0.01), ft, 0.03)
        d = smax(d, 0.013 - y, 0.008)
        r = np.where(z < -0.02, 0.049 - 0.12 * np.clip(-z - 0.13, 0, 1), 0.043)
        sole = np.maximum(
            smax(
                np.sqrt((fx * 1.0) ** 2 + np.maximum(np.abs(z + 0.057) - 0.100, 0) ** 2) - r,
                np.abs(y - 0.009) - 0.0095,
                0.004,
            ),
            -99,
        )
        d = smin(d, sole, 0.002)
        for yy, w in ((0.13, 0.011), (0.335, 0.012)):
            d = np.minimum(d, plate(s - 0.003, np.abs(y - yy - 0.03 * z) - w, 0.0045, 0.0015, 0.003))
        d = np.minimum(d, plate(ft - 0.003, np.abs(z + 0.045 + 0.25 * (y - 0.05)) - 0.012, 0.004, 0.0015, 0.003))
        return d

    def col(P, N, C):
        C[:, 1] = st(0.10, 0.0, P[:, 1] + noise(P, 30, 3, seed=2) * 0.05) * 0.9

    return solid(f, (-0.19, -0.004, -0.21), (0.19, 0.43, 0.11), 0.0017, W_(["shin", "foot", "toe"], 0.05), col=col)


@part("w", "w_scarf")
def schal():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        hd = smin(
            ell(p, (0, 1.640, -0.006), (0.083, 0.108, 0.100)),
            cone(p, (0, 1.690, -0.086), (0, 1.643, -0.106), 0.010, 0.0195),
            0.028,
        )
        w = noise(p, V(9, 30, 9), 2, seed=4) * 0.0045
        wrap_ = plate(
            hd - 0.004 + w,
            smax(y - 1.662 - 0.10 * np.maximum(-z - 0.02, 0) + 0.018 * np.abs(x / 0.08), 1.53 - y, 0.01),
            0.007,
            0.002,
            0.006,
        )
        d = wrap_
        for i, (yy, r, t, rx, rz) in enumerate(
            ((1.478, 0.150, 0.027, 12, 4), (1.512, 0.126, 0.027, 4, -7), (1.545, 0.106, 0.022, 8, 9))
        ):
            M = rot("x", rx) @ rot("z", rz)
            q = loc(p, (0, yy, 0.004), M)
            a = np.arctan2(q[:, 2], q[:, 0])
            tw = np.sin(a * 3 + q[:, 1] * 160 + i * 2 + noise(p, 20, 2, seed=i) * 3) * 0.0032
            d = smin(d, torus(q, (0, 0, 0), r, t, None, (1.0, 0.92)) + tw + noise(p, 45, 2) * 0.0012, 0.010)
        e = poly(
            p,
            [(-0.045, 1.490, -0.150), (-0.075, 1.43, -0.186), (-0.082, 1.33, -0.180), (-0.090, 1.225, -0.166)],
            [0.020, 0.024, 0.026, 0.030],
        )
        L = p - V(-0.08, 0, -0.172)
        k = np.maximum(e, np.abs(L[:, 2] + 0.03 * (1.3 - y) + 0.006 * np.sin(L[:, 0] * 170)) - 0.0075)
        return smin(d, k, 0.012)

    return solid(
        f,
        (-0.20, 1.19, -0.22),
        (0.20, 1.72, 0.19),
        0.0016,
        W_(["chest", "neck", "head"], 0.07),
        env=lambda p: ell(p, (0, 1.64, 0), (0.08, 0.1, 0.09)),
    )


@part("w", "w_skin")
def kopf():
    def f(p):
        q = mirror(p)
        d = smin(
            ell(p, (0, 1.690, 0.008), (0.074, 0.088, 0.092)), ell(p, (0, 1.640, -0.030), (0.056, 0.078, 0.062)), 0.05
        )
        d = smin(d, ell(q, (0.034, 1.648, -0.066), (0.024, 0.018, 0.018)), 0.02)
        d = smin(d, box(p, (0, 1.692, -0.084), (0.042, 0.006, 0.006), 0.005), 0.018)
        d = smax(d, -ell(q, (0.031, 1.674, -0.096), (0.018, 0.012, 0.016)), 0.010)
        d = smin(d, cone(p, (0, 1.684, -0.088), (0, 1.645, -0.108), 0.0065, 0.0115), 0.012)
        d = smin(d, ell(q, (0.031, 1.6735, -0.0800), (0.0145, 0.0125, 0.0125)), 0.003)
        E = q - V(0.031, 1.6738, -0.0835)
        slit = ell(E, (0, -0.0008, -0.010), (0.0116, 0.0040, 0.014), rot("z", 7))
        lid = smax(np.abs(ball(E, (0, 0, 0), 0.0119)) - 0.0011, -slit, 0.0008)
        d = smin(d, smax(lid, E[:, 2], 0.001), 0.0025)
        d = smin(
            d,
            poly(
                q,
                [(0.010, 1.6850, -0.0965), (0.028, 1.6905, -0.0950), (0.047, 1.6900, -0.0820)],
                [0.0040, 0.0046, 0.0024],
            ),
            0.006,
        )
        return d + noise(p, 120, 2) * 0.00035

    return solid(f, (-0.09, 1.55, -0.13), (0.09, 1.79, 0.11), 0.0012, W_(["neck", "head"], 0.05))


@part("w", "w_eye")
def augen():
    def col(P, N, C):
        C[:, 3] = st(0.0072, 0.0046, ln((mirror(P) - V(0.031, 1.6734, -0.0943)) * V(1, 1, 0.2)))

    return solid(
        lambda p: ball(mirror(p), (0.031, 1.6738, -0.0835), 0.0108),
        (-0.05, 1.655, -0.10),
        (0.05, 1.69, -0.07),
        0.0005,
        W_(["head"]),
        col=col,
    )


def hood_d(p, off=0.0):
    x, y, z = p[:, 0], p[:, 1], p[:, 2]
    h = ell(p, (0, 1.688, 0.002), (0.104 + off, 0.124 + off, 0.146 + off))
    h = smin(h, ell(p, (0, 1.735, 0.095), (0.060 + off, 0.070 + off, 0.085 + off)), 0.06)
    n = cone(p, (0, 1.63, 0.025), (0, 1.47, 0.025), 0.098 + off, 0.110 + off)
    h = smin(h, n, 0.05)
    q = mirror(p)
    s = smin(TR(p, 0.036 + off), ball(q, R.A + V(-0.02, 0.005, 0), 0.092 + off), 0.05)
    return smin(h, s, 0.055)


@part("w", "w_cloak")
def kapuze():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        th = np.arctan2(x, z)
        w = (
            noise(p, V(7, 15, 7), 2, seed=21) * 0.007
            + np.sin(th * 11 + noise(p, 6, 2, seed=3) * 4) * 0.0045 * st(1.58, 1.42, y)
            + np.sin((y - z * 0.5) * 95 + noise(p, 9, 2) * 5) * 0.0028 * st(1.66, 1.56, y) * st(1.46, 1.54, y)
            + noise(p, 60, 2) * 0.0008
        )
        d = hood_d(p) + w
        face = ell(p, (0, 1.632, -0.15), (0.074, 0.092, 0.135))
        hem = (
            1.392
            + 0.022 * np.cos(th * 2)
            + noise(np.stack([th * 4, 0 * th, 0 * th], 1), 1, 3, seed=7) * 0.012
            + 0.05 * st(0.0, -0.12, z)
            - y
        )
        reg = smax(
            smax(hem, -face, 0.015),
            np.where((z < 0) & (y < 1.60), 0.007 + 0.05 * np.clip(1.47 - y, 0, 1) - np.abs(x), -1.0),
            0.006,
        )
        return plate(d, reg, 0.0040, 0.0028, 0.005)

    def col(P, N, C):
        C[:, 1] = st(0.55, 0.95, N[:, 1] + noise(P, 18, 3, seed=5) * 0.5) * 0.55

    def wt(P):
        # Kapuze folgt dem Kopf weich: Drehung verteilt sich über den ganzen Hals
        n = len(P)
        one = lambda b: (
            np.tile(np.array([R.i[b], 0, 0, 0], np.uint8), (n, 1)),
            np.tile(np.array([1, 0, 0, 0], F), (n, 1)),
        )
        y = P[:, 1] - 0.25 * np.maximum(P[:, 2], 0)
        return R.blend(
            R.blend(R.weights(P, ["chest", "clav", "arm"], 0.075), one("neck"), st(1.47, 1.58, y)),
            one("head"),
            st(1.53, 1.66, y),
        )

    return solid(
        f,
        (-0.31, 1.30, -0.17),
        (0.31, 1.86, 0.24),
        0.0020,
        wt,
        env=lambda p: np.minimum(hood_d(p) + 0.02, TR(p, 0.02)),
        col=col,
    )


@part("w", "w_cloak")
def umhang():
    hem = lambda u: (
        0.955
        + 0.045 * noise(np.stack([u * 11, 0 * u, 0 * u], 1), 1, 4, 0.6, seed=2)
        - 0.05 * np.exp(-(((u - 0.32) / 0.012) ** 2))
        - 0.07 * np.exp(-(((u - 0.71) / 0.009) ** 2))
    )
    P, N, T, uv, u, v = cloth(cape_pos, 560, 620, 0.0065, (1.9, 1.15), 3, hem)
    J, W = R.sheet_weights("cape", u, v)
    rough = noise(P, 30, 3, seed=9)
    C = np.stack(
        [
            0.45 + 0.55 * st(0.0, 0.25, v),
            np.maximum(st(0.84, 1.0, v + rough * 0.07) * 0.85, 0),
            0.5 + 0.45 * noise(P, 6, 3, seed=2),
            0 * u,
        ],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("w", "w_fur")
def kragen():
    c = lambda p: smin(
        torus(p, (0, 1.462, 0.034), 0.182, 0.030, rot("x", 9), (1.12, 0.92)),
        ell(mirror(p), (0.190, 1.468, 0.02), (0.062, 0.034, 0.078)),
        0.05,
    )
    P, N, T = mesh(c, (-0.30, 1.36, -0.22), (0.30, 1.56, 0.28), 0.004)
    r = np.random.RandomState(1)
    p, n = scatter(P, N, T, 24000, 2, lambda q: (q[:, 1] > 1.44) * 1.0 + 0.3)
    out = p - V(0, 1.462, 0.034)
    out[:, 1] *= 0.4
    out /= ln(out)[:, None]
    D = n * 0.42 + out * 0.62 + V(0, -0.42, 0) + r.normal(0, 0.17, p.shape).astype(F)
    front = (p[:, 2] < -0.02) & (np.abs(p[:, 0]) < 0.125)
    p, n, D = p[~front], n[~front], D[~front]
    P, N, T, uv, C, root = fur(p, n, D, 0.054, 0.0032, 3)
    J, W = R.weights(p, ["chest", "clav", "arm"], 0.08)
    C[:, 1] = (np.random.RandomState(4).rand(len(p))[root] > 0.72) * C[:, 3] * 0.8
    C[:, 3] = 0
    return skraw.Part(None, P, N, T, uv, C, J[root], W[root])


@part("w", "w_fur")
def stiefelfell():
    out = []
    for s in (-1, 1):
        r = np.random.RandomState(9 + s)
        n = 2100
        th = r.uniform(0, 2 * np.pi, n)
        y = 0.405 + r.uniform(-0.014, 0.014, n)
        d = np.stack([np.cos(th), 0 * th, np.sin(th)], 1).astype(F)
        p = np.stack([s * R.N[0] + d[:, 0] * 0.066, y, d[:, 2] * 0.066], 1).astype(F)
        D = d * 0.75 + V(0, -0.35, 0) + r.normal(0, 0.22, p.shape).astype(F)
        P, N, T, uv, C, root = fur(p, d, D, 0.030, 0.0024, 5)
        C[:, 3] = 0
        J, W = R.weights(p, ["shin"], 0.05)
        out.append(skraw.Part(None, P, N, T, uv, C, J[root], W[root]))
    return out


if __name__ == "__main__":
    t = time.time()
    build("w", "wanderer", R, sys.argv[1:])
    print("%.0f s" % (time.time() - t))
