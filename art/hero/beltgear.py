import numpy as np

from hero_form import Form, spiral, spline
from sdf import F, V, rot
from .metal import put, animals
from .bone import at, firm, smooth_w, rock_w, lap
from .slatskirt import belly_f
from .cord import band, cords, rope
from .piece import casting
from .directory import construct


@construct
def belt():
    out = []
    w = smooth_w(["hips", "spine"], 0.06)
    th = np.linspace(0, 2 * np.pi, 181)[:-1]
    P = belly_f(th, np.full(180, 1.003) + 0.004 * np.sin(th * 2 + 1), 0.0345)
    N = P * V(1, 0, 1)
    N /= np.linalg.norm(N, axis=1)[:, None]
    out.append(band(P, N, 0.056, 0.0060, w, "h_leather", shut=True))
    for dy in (-0.0195, 0.0195):
        out.append(band(P + V(0, dy, 0) + N * 0.0058, N, 0.0075, 0.0022, w, "h_leather2", shut=True))
    K = Form(False)
    for t in np.radians([33, 52, 71, 95, 120, 145, 168, 192, 215, 240, 265, 289, 308, 327]):
        p = belly_f(np.array([t]), 1.003 + 0.004 * np.sin(t * 2 + 1), 0.0345)[0]
        n = p * V(1, 0, 1)
        n /= np.linalg.norm(n)
        x = np.cross(V(0, 1, 0), n)
        M = np.stack([x, V(0, 1, 0), n], 1)
        K.cuboid(p + n * 0.0062, (0.0145, 0.0175, 0.0026), 0.0022, 0.0004, M)
        q = spiral((0, 0), 0.0095, 0.0018, 90, 1.5, 22)
        K.curve(
            [p + n * 0.0092 + x * a + V(0, b, 0) for a, b in q], np.linspace(0.0024, 0.0014, 22), 0.0004, up=n, form=1.5
        )
        [
            K.elbow(p + n * 0.0085 + x * a * 0.0115 + V(0, b * 0.0145, 0), (0.0019,) * 3, 0.0002)
            for a in (-1, 1)
            for b in (-1, 1)
        ]
    out += casting(K, ((-0.24, 0.95, -0.2), (0.24, 1.05, 0.2)), 0.0008, 25000, {0: "h_bronze"}, w)
    out += put(animals()[1], V(0, 1.004, -0.147), (0, 0.06, -1), (0, 1, 0), 0.80, lambda P: firm(P, hips=1.0))
    th = np.linspace(0.5, 2 * np.pi + 0.42, 260)
    p = belly_f(th, 0.967 + 0.010 * np.cos(th - 1.0), 0.046)
    out.append(rope(p, 0.0056, w))
    k = belly_f(np.array([0.46]), 0.966, 0.056)[0]
    out.append(
        rope(
            spline(
                np.array(
                    [
                        k + V(*q) * 0.011
                        for q in (
                            (-1.3, 0.2, 0.3),
                            (0.2, 1.1, -0.5),
                            (1.2, 0.1, 0.1),
                            (0.1, -1.0, -0.7),
                            (-0.8, 0.4, -0.9),
                            (0.6, 0.9, -0.2),
                            (0.9, -0.7, 0.4),
                            (-0.6, -0.9, 0.1),
                            (-1.2, 0.5, -0.3),
                        )
                    ]
                ),
                80,
            ),
            0.0056,
            w,
        )
    )
    for d, L in ((-0.010, 0.23), (0.014, 0.17)):
        q = spline(
            np.array(
                [k + V(0, -0.008, 0), k + V(d * 0.6, -0.05, -0.004)]
                + [np.r_[lap(np.array(0.46 + d * 4), k[1] - L * f, 0.022)] for f in (0.45, 0.75, 1.0)]
            ),
            70,
        )
        out.append(rope(q, 0.0052, rock_w))
        out += tassel(q[-1], 0.055, 90, 0.0095, rock_w, int(L * 100))
    return out


def tassel(p, L, n, r, w, seed, mat="h_tassel"):
    g = np.random.RandomState(seed)
    a = g.uniform(0, 2 * np.pi, n)
    q = np.sqrt(g.rand(n)) * r * 0.7
    t = np.linspace(0, 1, 7)
    D = np.stack([np.cos(a), 0 * a, np.sin(a)], 1)
    way = (
        p
        + D[:, None] * (q[:, None] * (0.7 + 0.75 * t[None] ** 1.2) + g.normal(0, 0.0012, (n, 1)) * t)[..., None]
        + V(0, -1, 0) * (t[None] * L * g.uniform(0.8, 1.08, (n, 1)))[..., None]
    )
    J, W = w(p[None].astype(F))
    K = Form(False)
    K.elbow(p, (r * 0.95, r * 1.05, r * 0.95))
    K.ring(p - V(0, r * 0.95, 0), (0, 1, 0), r * 0.72, r * 0.22, r * 0.1)
    return [
        cords(
            way, np.linspace(0.0009, 0.0005, 7), (np.repeat(J, n, 0), np.repeat(W, n, 0)), sides=3, mat=mat, seed=seed
        )
    ] + casting(
        K,
        (p - r * 2.4, p + r * 2.4),
        0.0009,
        5000,
        {0: "h_bronze"},
        lambda P: (np.repeat(J, len(P), 0), np.repeat(W, len(P), 0)),
    )


@construct
def appendix():
    out = []
    t = np.radians(104)
    p = lap(np.array(t), 0.905, 0.034)
    n = p * V(1, 0, 1)
    n = n / np.linalg.norm(n)
    x = np.cross(V(0, 1, 0), n)
    M = np.stack([x, V(0, 1, 0), n], 1)
    S = Form(False)
    S.cuboid(p, (0.047, 0.050, 0.021), 0.019, 0, M)
    S.elbow(p - V(0, 0.022, 0), (0.047, 0.036, 0.028), 0.02, M)
    S.onto()
    S.cuboid(p + V(0, 0.018, 0) + n * 0.003, (0.050, 0.037, 0.0225), 0.017, 0, M)
    S.elbow(p + V(0, -0.050, 0) + n * 0.02, (0.038, 0.038, 0.05), 0.004, M, mode=1)
    S.shut(0.001)
    S.elbow(p + n * 0.0275 + V(0, -0.004, 0), (0.0075, 0.0075, 0.005), 0.0008, tag=1)
    S.rough(0.0014, 38, 3, 3)
    out += casting(S, (p - 0.085, p + 0.085), 0.0012, 20000, {0: "h_leather", 1: "h_bronze"}, at(p))
    for s in (-1, 1):
        out.append(
            band(
                [
                    p + x * s * 0.028 + V(0, h, 0) + n * (0.026 - 0.006 * (h > 0.04))
                    for h in np.linspace(-0.004, 0.088, 12)
                ],
                [n] * 12,
                0.011,
                0.0028,
                at(p),
                "h_leather2",
            )
        )
    p = lap(np.array(np.radians(243)), 0.845, 0.046)
    K = Form(False)
    K.elbow(p - V(0, 0.030, 0), (0.036, 0.038, 0.036))
    K.elbow(p + V(0, 0.020, 0), (0.023, 0.025, 0.023), 0.018)
    K.curve([p + V(0, 0.04, 0), p + V(0.002, 0.060, 0)], [0.0085, 0.0065], 0.008, smooth=False)
    K.cyl(p + V(0.002, 0.066, 0), (0, 1, 0), 0.0078, 0.006, 0.0015, tag=1)
    K.rough(0.0011, 30, 3, 6)
    out += casting(K, (p - 0.09, p + 0.09), 0.0012, 14000, {0: "h_pumpkin", 1: "h_wood"}, at(p))
    out.append(
        rope(
            spline(
                np.array([p + V(np.cos(a) * 0.0155, 0.0005 * a, np.sin(a) * 0.0155) for a in np.linspace(0, 12.5, 26)]),
                130,
            ),
            0.0022,
            at(p),
        )
    )
    out.append(
        rope(
            spline(
                np.array(
                    [
                        p + V(0.010, 0.004, 0.010),
                        p + V(0.012, 0.05, 0.008),
                        lap(np.array(np.radians(243)), 0.955, 0.028),
                    ]
                ),
                40,
            ),
            0.0024,
            at(p),
        )
    )
    for i, (a, L) in enumerate(((58, 0.115), (63.5, 0.150), (69, 0.095))):
        q0 = lap(np.array(np.radians(a)), 0.965, 0.026)
        q1 = lap(np.array(np.radians(a)), 0.965 - L, 0.020)
        n = q1 * V(1, 0, 1)
        n = n / np.linalg.norm(n)
        x = np.cross(V(0, 1, 0), n)
        r_ = rot("z", (-5, 4, -2)[i])
        M = np.stack([x, V(0, 1, 0), n], 1) @ r_
        T_ = Form(False)
        T_.cuboid(q1 - V(0, 0.028, 0), (0.0115, 0.030, 0.0024), 0.0016, 0, M)
        T_.cyl(q1 - V(0, 0.006, 0), n, 0.0028, 0.01, 0, 0.0006, mode=1)
        T_.rough(0.0004, 60)
        out += casting(T_, (q1 - V(0.04, 0.07, 0.04), q1 + V(0.04, 0.03, 0.04)), 0.0008, 2500, {0: "h_wood"}, at(q1))
        out.append(
            rope(spline(np.array([q0, (q0 + q1) / 2 + n * 0.003, q1 - V(0, 0.006, 0) + n * 0.003]), 30), 0.0016, at(q1))
        )
    return out
