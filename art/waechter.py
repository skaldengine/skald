"""Der Frostwächter: Plattenrüstung, Kettenhemd, Hörnerhelm mit Eiskrone, Fellmantel, zerrissener Umhang, Eis im Stahl.
Maße wie eine 1,80-m-Figur, im Spiel 1,8-fach vergrößert. Aufruf: python art/waechter.py [Teile, die neu gebaut werden
sollen]"""

import sys
from figure import *

R = Rig(sh=(0.262, 1.500, 0.02), arm=(0.315, 0.290), hip=0.125, head=1.600, chest=1.27, neck=1.53)
TR = trunk(
    [
        (0.80, 0.180, 0.130, 0.0),
        (0.92, 0.192, 0.135, 0.0),
        (1.02, 0.172, 0.122, 0.004),
        (1.12, 0.168, 0.120, 0.010),
        (1.26, 0.208, 0.146, 0.018),
        (1.38, 0.236, 0.156, 0.022),
        (1.47, 0.222, 0.138, 0.024),
        (1.52, 0.150, 0.105, 0.022),
        (1.56, 0.085, 0.078, 0.016),
        (1.62, 0.068, 0.068, 0.01),
    ]
)
TOP = ["hips", "spine", "chest", "neck", "clav", "arm"]
W_ = lambda names, k=0.06: lambda P: R.weights(P, names, k)


def sheet_uv(c, r):
    return np.repeat(np.linspace(0, 1, c), r + 1), np.tile(np.linspace(0, 1, r + 1), c)


def cape_pos(u, v, folds=True):
    a = (u - 0.5) * 2
    th = a * (1.60 - 0.40 * st(0, 0.5, v))
    w = st(0, 0.35, v)
    r = 0.235 + 0.17 * w + 0.10 * v
    y = 1.505 - 0.05 * a**2 * (1 - w) - 1.20 * v
    x = np.sin(th) * r * 1.12
    z = np.cos(th) * r * 0.86 + 0.035 + 0.05 * v
    if folds:
        s = noise(np.stack([u * 3, v * 1.2, 0 * u], 1), 1, 2, seed=15)
        k = st(0.02, 0.5, v) * (0.016 + 0.022 * v)
        f = np.cos(u * 2 * np.pi * 7 + s * 3.5 + v) + 0.35 * np.cos(u * 2 * np.pi * 17 + s * 6)
        e = (
            noise(np.stack([u * 22, v * 26, 0 * u], 1), 1, 3, seed=16) * 0.004
            + noise(np.stack([u * 60, v * 70, 0 * u], 1), 1, 2, seed=8) * 0.0013
        )
        x = x + np.sin(th) * (f * k + e)
        z = z + np.cos(th) * (f * k + e)
    return np.stack([x, y, z], 1).astype(F)


CC, CR = 7, 6
R.sheet("cape", "chest", cape_pos(*sheet_uv(CC, CR), False).reshape(CC, CR + 1, 3))
SC, SR = 12, 3


def ring(th, v):
    r = 0.205 + 0.075 * v
    return np.stack([np.sin(th) * r * 1.02, 1.0 - 0.40 * v, -np.cos(th) * r * 0.80], 1).astype(F)


R.sheet(
    "skirt",
    "hips",
    ring(np.repeat(np.arange(SC) / SC * 2 * np.pi, SR + 1), np.tile(np.linspace(0, 1, SR + 1), SC)).reshape(
        SC, SR + 1, 3
    ),
)


def tab_pos(u, v, folds=True):
    x = (u - 0.5) * (0.215 + 0.05 * v)
    y = 1.005 - 0.62 * v
    z = -(0.176 + 0.055 * st(0, 0.6, v) + 0.02 * v) + x * x * 1.1
    if folds:
        z = (
            z
            + np.cos(u * 2 * np.pi * 3.2 + noise(np.stack([u * 2, v * 2, 0 * u], 1), 1, 2) * 2)
            * 0.010
            * st(0.05, 0.5, v)
            + noise(np.stack([u * 20, v * 50, 0 * u], 1), 1, 3, seed=4) * 0.0025
        )
    return np.stack([x, y, z], 1).astype(F)


R.sheet("tab", "hips", tab_pos(*sheet_uv(3, 4), False).reshape(3, 5, 3))


def arm(p, prof):
    return limb(p, R.A - R.d * 0.02, R.W, prof)


def wear(p):
    return noise(p, 13, 3, seed=31) * 0.0022 + noise(p, 55, 2, seed=32) * 0.0007


def dents(p):
    return 0.004 * np.clip(noise(p, 21, 1, seed=33) - 0.45, 0, 1) + 0.0016 * st(
        0.965, 1, 1 - np.abs(noise(p, V(9, 38, 11), 1, seed=34))
    )


def frost(P, N, C, a=0.5):
    C[:, 3] = a * st(0.52, 0.80, noise(P, 8, 4, 0.6, seed=40) * 0.5 + 0.5 + 0.18 * N[:, 1])


@part("f", "f_chain")
def kette():
    def f(p):
        q = mirror(p)
        d = smin(TR(p, 0.004), arm(q, [(0, 0.092), (0.3, 0.080), (0.5, 0.066), (1, 0.050)]), 0.07)
        d = smax(smax(d, 0.92 - p[:, 1], 0.01), (q - R.W) @ R.d, 0.01)
        l = smin(
            limb(q, R.H + V(0, 0.02, 0), R.N, [(0, 0.112), (0.4, 0.100), (1, 0.072)]),
            limb(q, R.N, R.F, [(0, 0.072), (0.3, 0.070), (1, 0.055)]),
            0.03,
        )
        return smin(d, l, 0.03) + noise(p, V(7, 22, 7), 2, seed=2) * 0.004

    return solid(f, (-0.72, 0.12, -0.18), (0.72, 1.64, 0.20), 0.0032, W_(TOP + ["fore", "leg", "shin"], 0.08))


@part("f", "f_chain")
def schurz():
    pos = lambda u, v: (
        ring(u * 2 * np.pi, v)
        * (
            1
            + V(1, 0, 1)
            * (np.cos(u * 2 * np.pi * 13 + noise(np.stack([u * 9, v * 2, 0 * u], 1), 1, 2) * 2) * 0.05 * v)[:, None]
        )
    )
    P, N, T, uv, u, v = cloth(
        pos, 560, 160, 0.007, (1.6, 0.40), 1, lambda u: 0.97 + 0.03 * np.sign(np.sin(u * 2 * np.pi * 36))
    )
    J, W = R.sheet_weights("skirt", u % 1.0, v, True)
    J, W = R.blend(R.weights(P, ["hips"], 0.1), (J, W), st(0.0, 0.25, v))
    C = np.stack([0.5 + 0.5 * st(0, 0.9, v), 0.35 * st(0.9, 1, v), 0.5 + 0 * u, 0 * u], 1)
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("f", "f_iron")
def harnisch():
    def f(p):
        q = mirror(p)
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        ax = q[:, 0]
        front = st(0.02, -0.06, z)
        s = (
            smin(TR(p, 0.028), ell(q, (0.095, 1.375, -0.075), (0.115, 0.100, 0.105)), 0.06)
            - front * 0.022 * np.exp(-((ax / 0.030) ** 2)) * st(1.12, 1.3, y)
            + wear(p)
            + dents(p)
        )
        # Rippen, Zierlinien und Runenband
        for k in (0.060, 0.118):
            s = s - 0.0032 * np.exp(-(((ax - k - 0.16 * (y - 1.12) * (y > 1.12)) / 0.0055) ** 2)) * st(
                1.08, 1.12, y
            ) * st(1.46, 1.40, y)
        s = groove(s, y - 1.455 - 0.05 * ax, 0.0035, 0.0035)
        s = groove(s, y - 1.428 - 0.05 * ax, 0.0035, 0.0035)
        a = np.arctan2(x, -z)
        s = s + 0.0022 * ((np.abs(((a * 22) % 1) - 0.5) < 0.13) | (np.abs(((a * 22 + y * 31) % 1) - 0.5) < 0.09)) * (
            np.abs(y - 1.4415 - 0.05 * ax) < 0.009
        )
        reg = smax(1.085 - 0.05 * np.exp(-((ax / 0.06) ** 2)) * (z < 0) - y, y - 1.500, 0.015)
        reg = smax(reg, -cone(q, R.A - V(0.02, 0, 0), R.A + R.d * 0.3, 0.090, 0.115), 0.015)
        reg = smax(reg, -ell(p, (0, 1.56, -0.01), (0.112, 0.085, 0.125)), 0.012)
        reg = smax(reg, -(ball(p, (0, 1.315, -0.200), 0.047)), 0.006)
        d = plate(s, reg, 0.006, 0.006, 0.009)
        # Bauchreifen
        for i in range(4):
            yy = 1.085 - 0.052 * i
            e = TR(p, 0.024 + 0.008 * i + 0.10 * (yy - y)) + wear(p)
            d = np.minimum(
                d,
                plate(
                    e,
                    smax(
                        smax(yy - 0.040 - y, y - yy - 0.018, 0.004),
                        -(ell(p, (0, 0.90, -0.2), (0.03, 0.02, 0.05))),
                        0.004,
                    ),
                    0.0045,
                    0.0035,
                    0.006,
                ),
            )
            a2 = np.abs(((a * 9 / np.pi + 0.5) % 1) - 0.5) * 0.1
        # Kragen
        d = np.minimum(
            d,
            plate(
                cone(p, (0, 1.50, 0.02), (0, 1.60, 0.005), 0.135, 0.098) + wear(p),
                smax(1.505 - y, y - 1.590 + 0.10 * np.clip(-z, 0, 1), 0.01),
                0.005,
                0.005,
                0.007,
            ),
        )
        return d

    def f2(p):
        d = f(p)
        q = mirror(p)
        c = V(0, 1.315, -0.195)
        L = p - c
        r = np.sqrt(L[:, 0] ** 2 + L[:, 1] ** 2)
        return np.minimum(
            d,
            plate(
                TR(p, 0.046),
                np.abs(r - 0.056) - 0.011 - 0.006 * np.cos(np.arctan2(L[:, 1], L[:, 0]) * 8),
                0.008,
                0.003,
                0.005,
            )
            + (p[:, 2] > 0) * 0.5,
        )

    return solid(
        f2,
        (-0.33, 0.87, -0.27),
        (0.33, 1.64, 0.24),
        0.0024,
        W_(["hips", "spine", "chest", "neck"], 0.05),
        col=lambda P, N, C: frost(P, N, C, 0.55),
    )


@part("f", "f_glut")
def kern():
    return solid(
        lambda p: (
            ell(p, (0, 1.315, -0.176), (0.046, 0.046, 0.026))
            + noise(p, 40, 2) * 0.004
            - 0.004 * np.abs(noise(p, 90, 1))
        ),
        (-0.07, 1.25, -0.22),
        (0.07, 1.38, -0.13),
        0.0014,
        W_(["spine", "chest"], 0.05),
    )


@part("f", "f_iron")
def schultern():
    def f(p):
        q = mirror(p)
        big = np.where(p[:, 0] > 0, 1.0, 0.93)[:]
        q2 = (q - R.A) / big[:, None] + R.A
        h = (q2 - R.A) @ R.d
        d = None
        up = V(0.8, 0.6, 0)
        for i in range(5):
            c = R.A + R.d * (-0.012 + 0.046 * i) + V(0.010, 0, 0)
            r = 0.158 - 0.012 * i
            s = ell(q2, c, (r, r * 0.94, r * 1.02), None) + wear(p) + dents(p)
            reg = smax(
                smax(
                    -(h + 0.115 - 0.050 * i) if i else -(h + 0.17),
                    h - 0.022 - 0.050 * i - 0.012 * np.cos(np.arctan2(q2[:, 2], (q2 - R.A) @ up) * 2),
                    0.006,
                ),
                R.A[0] - 0.090 - q2[:, 0],
                0.012,
            )
            k = plate(s, reg, 0.0055, 0.0055, 0.008)
            d = k if d is None else np.minimum(d, k)
        # Wulst und Dornen
        a = np.arctan2(q2[:, 2], (q2 - R.A) @ up)
        d = smin(
            d, torus(q2, R.A + V(-0.035, 0.055, 0), 0.150, 0.010, look((0.55, 0.83, 0))) + 0.004 * np.cos(a * 30), 0.006
        )
        for zz, L in ((-0.075, 0.085), (0, 0.12), (0.075, 0.085)):
            c = R.A + V(0.075, 0.125 - abs(zz) * 0.25, zz)
            d = smin(d, cone(q2, c, c + V(0.62, 0.78, zz * 4) * L, 0.020, 0.0015), 0.012)
        return d * big

    return solid(
        f,
        (-0.62, 1.20, -0.20),
        (0.62, 1.80, 0.24),
        0.0025,
        W_(["clav", "arm"], 0.05),
        env=lambda p: TR(p, 0.03),
        col=lambda P, N, C: frost(P, N, C, 0.7),
    )


@part("f", "f_iron")
def arme():
    a, b = R.E + R.d * 0.035, R.W + R.d * 0.012
    L = np.linalg.norm(b - a)

    def f(p):
        q = mirror(p)
        h = (q - a) @ R.d
        o = -((q - a) @ R.inw)
        th = np.arctan2(q[:, 2], o)
        s = limb(q, a, b, [(0, 0.082), (0.35, 0.080), (0.8, 0.062), (1, 0.074)]) + wear(p) + dents(p)
        s = s - 0.0028 * np.exp(-((np.abs(np.abs(th) - 0.75) / 0.10) ** 2))
        d = plate(s, smax(-h, h - L, 0.01), 0.0055, 0.0055, 0.008)
        for t in (0.08, 0.72):
            d = np.minimum(d, plate(s - 0.004, np.abs(h - L * t) - 0.011, 0.004, 0.002, 0.004))
        # Ellbogen: Kachel mit Fächer
        e = q - R.E
        k = ell(q, R.E - R.inw * 0.004, (0.086, 0.080, 0.090), None) + wear(p)
        d = np.minimum(d, plate(k, smax(np.abs(e @ R.d) - 0.052, (e @ R.inw) - 0.030, 0.01), 0.0055, 0.005, 0.007))
        d = np.minimum(
            d,
            box(e, -R.inw * 0.060 + V(0, 0, 0), (0.060, 0.010, 0.062), 0.008, np.stack([R.d, -R.inw, V(0, 0, 1)], 1))
            + 0.004 * np.cos(np.arctan2(e[:, 2], e @ R.d) * 9) * 0,
        )
        d = smin(d, cone(q, R.E - R.inw * 0.070, R.E - R.inw * 0.135 + R.d * -0.02, 0.020, 0.0015), 0.012)
        # Oberarm
        u = (q - R.A) @ R.d
        d = np.minimum(
            d,
            plate(
                limb(q, R.A, R.E, [(0, 0.100), (1, 0.082)]) + wear(p),
                smax(0.155 - u, u - 0.268, 0.006),
                0.005,
                0.0045,
                0.006,
            ),
        )
        return d

    return solid(
        f,
        (-0.74, 0.88, -0.12),
        (0.74, 1.42, 0.15),
        0.0022,
        W_(["arm", "fore", "hand"], 0.035),
        col=lambda P, N, C: frost(P, N, C, 0.55),
    )


@part("f", "f_iron")
def faeuste():
    def f(p):
        q = mirror(p)
        q = R.W + (q - R.W) / 1.22
        return hand(R, q, 1.12, True) * 1.22 + noise(p, 50, 2) * 0.0008

    return solid(
        f,
        (-0.80, 0.74, -0.12),
        (0.80, 1.02, 0.13),
        0.0017,
        W_(["hand", "fingers"], 0.03),
        col=lambda P, N, C: frost(P, N, C, 0.3),
    )


@part("f", "f_iron")
def beine():
    def f(p):
        q = mirror(p)
        x, y, z = q[:, 0], q[:, 1], q[:, 2]
        w = wear(p) + dents(p)
        s = limb(q, R.H, R.N, [(0, 0.128), (0.4, 0.118), (1, 0.090)]) + w
        s = s - 0.004 * np.exp(-(((x - R.H[0]) / 0.016) ** 2)) * (z < 0)
        reg = smax(smax(y - 0.855 + 0.9 * np.clip(R.H[0] - x, 0, 1), 0.560 - y, 0.01), z - 0.060, 0.01)
        d = plate(s, reg, 0.0055, 0.005, 0.007)
        k = ell(q, R.N + V(0, 0.01, -0.012), (0.086, 0.086, 0.098)) + w
        d = np.minimum(d, plate(k, smax(np.abs(y - R.N[1] - 0.01) - 0.058, z - 0.035, 0.01), 0.006, 0.0055, 0.008))
        d = smin(d, cone(q, R.N + V(0, 0.015, -0.105), R.N + V(0, 0.040, -0.165), 0.022, 0.0015), 0.014)
        fan = box(q, R.N + V(0.088, 0.01, 0.01), (0.008, 0.052, 0.050), 0.007)
        d = np.minimum(d, fan)
        g = limb(q, V(R.N[0], 0.44, 0), R.F, [(0, 0.090), (0.35, 0.090), (0.85, 0.066), (1, 0.074)]) + w
        g = g - 0.006 * np.exp(-(((x - R.F[0]) / 0.012) ** 2)) * (z < 0)
        d = np.minimum(d, plate(g, smax(0.105 - y, y - 0.445, 0.01), 0.0055, 0.0055, 0.008))
        for yy in (0.16, 0.40):
            d = np.minimum(d, plate(g - 0.004, np.abs(y - yy) - 0.011, 0.004, 0.002, 0.004))
        # Hüftplatten
        t = TR(p, 0.062 + 0.22 * np.clip(0.98 - y, 0, 1)) + w
        a = np.arctan2(x, -z)
        for i in range(3):
            d = np.minimum(
                d,
                plate(
                    t - 0.004 * i,
                    smax(
                        smax(np.abs(a - 1.05) - 0.50 + 0.04 * i, y - (0.985 - 0.055 * i), 0.01),
                        (0.905 - 0.060 * i) - y + 0.03 * np.abs(a - 1.05),
                        0.01,
                    ),
                    0.005,
                    0.005,
                    0.007,
                ),
            )
        # Schuhe aus Reifen
        fx = x - R.F[0] + (z + 0.02) * 0.12
        Q = np.stack([fx, y, z], 1)
        ft = smin(
            smin(
                ell(Q, (0, 0.070, 0.035), (0.060, 0.068, 0.070)), ell(Q, (0, 0.052, -0.09), (0.062, 0.052, 0.10)), 0.05
            ),
            cone(Q, (0, 0.035, -0.14), (0.004, 0.026, -0.235), 0.040, 0.010),
            0.035,
        )
        ft = ft + w - 0.003 * np.abs(np.sin(z * 62)) * (z < 0.02)
        return np.minimum(d, smax(ft, 0.004 - y, 0.006))

    def col(P, N, C):
        frost(P, N, C, 0.5)
        C[:, 1] = st(0.12, 0.0, P[:, 1] + noise(P, 25, 3, seed=2) * 0.06)

    return solid(
        f, (-0.34, -0.004, -0.28), (0.34, 1.0, 0.20), 0.0026, W_(["hips", "leg", "shin", "foot", "toe"], 0.035), col=col
    )


HC = V(0, 1.700, -0.004)


@part("f", "f_iron")
def helm():
    def f(p):
        q = mirror(p)
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        ax = q[:, 0]
        s = smin(ell(p, HC, (0.102, 0.128, 0.122)), ell(p, HC + V(0, -0.075, -0.045), (0.078, 0.095, 0.080)), 0.05)
        s = (
            s
            - 0.012 * np.exp(-((ax / 0.010) ** 2)) * (z < 0.02) * st(1.60, 1.66, y)
            - 0.009 * np.exp(-((ax / 0.012) ** 2)) * (z >= 0.02)
        )
        s = s + wear(p) * 0.7 + dents(p)
        s = s - 0.006 * np.exp(-(((y - 1.728 - 0.12 * ax) / 0.009) ** 2)) * st(0.05, -0.02, z)
        n = np.maximum(1.585 - y + 0.35 * np.clip(ax - 0.02, 0, 1) * (z < 0), -99)
        d = plate(s, n, 0.007, 0.005, 0.008)
        eye = box(q - V(0.043, 1.704, -0.10), (0, 0, 0), (0.029, 0.0085, 0.06), 0.006, rot("z", 13))
        d = smax(d, -eye, 0.004)
        d = smax(d, -box(p, (0, 1.625, -0.13), (0.0045, 0.052, 0.05), 0.003), 0.003)
        for i in range(4):
            d = np.maximum(
                d,
                -cone(
                    q,
                    (0.026 + 0.012 * i, 1.655 - 0.013 * i, -0.2),
                    (0.026 + 0.012 * i, 1.655 - 0.013 * i, 0),
                    0.0040,
                    0.0040,
                ),
            )
        for i in range(7):
            t = (i - 3) / 3
            d = np.minimum(
                d,
                ell(
                    p,
                    HC + V(np.sin(t * 1.5) * 0.110, 0.050 + 0.01 * np.cos(t * 2), -np.cos(t * 1.5) * 0.120),
                    (0.007, 0.007, 0.007),
                ),
            )
        return d

    return solid(
        f, (-0.14, 1.55, -0.19), (0.14, 1.86, 0.15), 0.0017, W_(["head"]), col=lambda P, N, C: frost(P, N, C, 0.6)
    )


@part("f", "f_dunkel")
def gesicht():
    return solid(
        lambda p: ell(p, HC + V(0, -0.02, 0.0), (0.085, 0.110, 0.100)),
        (-0.1, 1.55, -0.12),
        (0.1, 1.80, 0.12),
        0.004,
        W_(["head"]),
    )


@part("f", "f_glut")
def augen():
    return solid(
        lambda p: ell(mirror(p), (0.042, 1.704, -0.100), (0.021, 0.0062, 0.010), rot("z", 13)),
        (-0.08, 1.68, -0.13),
        (0.08, 1.73, -0.07),
        0.0008,
        W_(["head"]),
    )


@part("f", "f_horn")
def hoerner():
    t = np.linspace(0, 1, 15)
    a = t * 2.7
    P = np.stack(
        [
            0.085 + 0.235 * np.sin(a * 0.62) + 0.02 * t,
            1.745 + 0.30 * t**1.5 + 0.055 * np.sin(a * 1.7),
            0.015 + 0.17 * np.sin(a * 0.95) - 0.20 * t**2.2,
        ],
        1,
    ).astype(F)
    r = 0.038 * (1 - t) ** 0.75 + 0.0015

    def f(p):
        q = mirror(p)
        d = None
        for i in range(14):
            e, h = seg(q, P[i], P[i + 1])
            u = (i + h) / 14
            k = e - (r[i] + (r[i + 1] - r[i]) * h) * (1 + 0.055 * np.sin(u * 95 + noise(p, 30, 1) * 1.5) * (1 - u))
            d = k if d is None else smin(d, k, 0.006)
        return d + noise(p, V(30, 30, 30), 3) * 0.0012

    return solid(f, (-0.40, 1.66, -0.28), (0.40, 2.14, 0.24), 0.0022, W_(["head"]))


@part("f", "f_ice")
def krone():
    r = np.random.RandomState(12)
    L = [
        (
            HC + V(np.sin(a) * 0.088, 0.070 + 0.022 * np.cos(a), -np.cos(a) * 0.100),
            V(np.sin(a) * 0.42, 1.0, -np.cos(a) * 0.40) + r.normal(0, 0.10, 3),
            0.075 + 0.095 * np.exp(-((a / 0.8) ** 2)) * r.uniform(0.8, 1.2),
            r.uniform(0.010, 0.015),
            r.uniform(0, 6),
        )
        for a in np.linspace(-2.0, 2.0, 15)
    ]
    return solid(
        lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 60, 2) * 0.0008,
        (-0.2, 1.72, -0.26),
        (0.2, 2.0, 0.20),
        0.0014,
        W_(["head"]),
    )


@part("f", "f_ice")
def eis():
    # Eis bricht aus Schulter, Rücken, Unterarm und Knien
    r = np.random.RandomState(5)
    L = []

    def tuft(c, d, n, lo, hi, rad, sp):
        for i in range(n):
            k = r.normal(0, 1, 3) * sp
            L.append(
                (
                    np.asarray(c) + k * 0.10,
                    np.asarray(d) + k * 1.1,
                    r.uniform(lo, hi),
                    r.uniform(0.6, 1.2) * rad,
                    r.uniform(0, 6),
                )
            )

    tuft((-0.335, 1.60, 0.02), (-0.55, 1, 0.05), 13, 0.10, 0.30, 0.026, 0.36)
    tuft((0.300, 1.62, 0.06), (0.35, 1, 0.3), 5, 0.05, 0.13, 0.018, 0.3)
    tuft((-0.06, 1.46, 0.185), (-0.2, 0.75, 1), 10, 0.08, 0.22, 0.024, 0.5)
    tuft(R.E * V(-1, 1, 1) + V(-0.05, -0.02, 0.02), (-1, 0.25, 0.3), 7, 0.06, 0.16, 0.017, 0.32)
    tuft(R.N + V(0.03, -0.02, -0.085), (0.3, 0.4, -1), 4, 0.04, 0.09, 0.013, 0.3)
    tuft((-0.16, 1.02, -0.10), (-0.7, 0.2, -0.6), 4, 0.04, 0.09, 0.014, 0.3)
    f = lambda p: uni(*[crystal(p, *k) for k in L]) + noise(p, 45, 2) * 0.0012
    return solid(
        f,
        (-0.72, 0.40, -0.26),
        (0.55, 1.98, 0.52),
        0.0026,
        W_(["hips", "spine", "chest", "clav", "arm", "fore", "leg", "shin"], 0.02),
    )


@part("f", "f_fur")
def mantel():
    c = lambda p: smin(
        torus(p, (0, 1.545, 0.040), 0.195, 0.042, rot("x", 12), (1.18, 0.92)),
        ell(mirror(p), (0.215, 1.560, 0.055), (0.095, 0.045, 0.110)),
        0.06,
    )
    P, N, T = mesh(c, (-0.40, 1.40, -0.28), (0.40, 1.70, 0.36), 0.006)
    r = np.random.RandomState(1)
    p, n = scatter(P, N, T, 34000, 2, lambda q: (q[:, 1] > 1.53) * 1.0 + 0.35)
    out = p - V(0, 1.545, 0.04)
    out[:, 1] *= 0.35
    out /= ln(out)[:, None]
    D = n * 0.38 + out * 0.70 + V(0, -0.50, 0) + r.normal(0, 0.18, p.shape).astype(F)
    k = ~((p[:, 2] < -0.05) & (np.abs(p[:, 0]) < 0.12))
    p, n, D = p[k], n[k], D[k]
    P, N, T, uv, C, root = fur(p, n, D, 0.088, 0.0044, 3)
    J, W = R.weights(p, ["chest", "clav"], 0.08)
    C[:, 1] = (np.random.RandomState(4).rand(len(p))[root] > 0.55) * C[:, 3] * 0.9
    C[:, 3] = 0
    return skraw.Part(None, P, N, T, uv, C, J[root], W[root])


@part("f", "f_cloth")
def umhang():
    cut = [
        (r_, w_, d_)
        for r_, w_, d_ in zip(
            np.random.RandomState(8).rand(16),
            np.random.RandomState(9).uniform(0.005, 0.02, 16),
            np.random.RandomState(10).uniform(0.05, 0.28, 16),
        )
    ]
    hem = lambda u: (
        0.93
        + 0.07 * noise(np.stack([u * 13, 0 * u, 0 * u], 1), 1, 4, 0.65, seed=2)
        - sum(d_ * np.exp(-(((u - r_) / w_) ** 2)) for r_, w_, d_ in cut)
    )
    P, N, T, uv, u, v = cloth(cape_pos, 520, 560, 0.008, (1.6, 1.2), 3, lambda u: np.clip(hem(u), 0.3, 1))
    J, W = R.sheet_weights("cape", u, v)
    C = np.stack(
        [
            0.4 + 0.6 * st(0.0, 0.25, v),
            st(0.66, 1.0, v + noise(P, 24, 3) * 0.12) * 0.95,
            0.5 + 0.45 * noise(P, 6, 3, seed=2),
            0 * u,
        ],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


@part("f", "f_cloth")
def tuch():
    hem = lambda u: (
        0.93 - 0.10 * np.abs(u - 0.5) * 2 + 0.07 * noise(np.stack([u * 9, 0 * u, 0 * u], 1), 1, 4, 0.65, seed=5)
    )
    P, N, T, uv, u, v = cloth(tab_pos, 200, 380, 0.007, (0.25, 0.62), 3, hem)
    J, W = R.sheet_weights("tab", u, v)
    J, W = R.blend(R.weights(P, ["hips"], 0.1), (J, W), st(0, 0.12, v))
    C = np.stack(
        [0.5 + 0.5 * st(0, 0.3, v), st(0.72, 1.0, v + noise(P, 24, 3) * 0.12) * 0.9, 0.5 + 0.4 * noise(P, 7, 3), 0 * u],
        1,
    )
    return skraw.Part(None, P, N, T, uv, C, J, W)


if __name__ == "__main__":
    t = time.time()
    build("f", "waechter", R, sys.argv[1:])
    print("%.0f s" % (time.time() - t))
