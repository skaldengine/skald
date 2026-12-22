"""Gürtel und Lamellen"""

import numpy as np
from scipy.ndimage import gaussian_filter1d

from held_form import Form, spline
from sdf import V, rot
from ..grund import baue, hole, robe, rock_w, setzen, vorlage, zusammen
from ..ruestung import gurt_f
from ..werk import band, fest, glatt_w, gussteil, quaste, reihe, ring_auf, seil


@baue
def gurt(z):
    out = []
    w = glatt_w(["hips", "spine"], 0.06)
    th = np.linspace(0, 2 * np.pi, 181)[:-1]
    nn = lambda P: (lambda N: N / np.linalg.norm(N, axis=1)[:, None])(P * V(1, 0, 1) - V(0, 0, 0.01))
    P = gurt_f(th, np.full(180, 1.022) + 0.006 * np.sin(th * 2 + 1), 0.034)
    N = nn(P)
    out.append(band(P, N, 0.070, 0.0065, w, "o_leder", zu=True))
    [out.append(band(P + V(0, d, 0) + N * 0.006, N, 0.010, 0.0025, w, "o_bronze", zu=True)) for d in (-0.026, 0.026)]

    if z:  # nackter Leib: Wickel, der sich vom Gürtel an die Taille legt
        q = np.concatenate([p.pos for p in hole("rumpf", z)])
        aw = np.arctan2(q[:, 0], -(q[:, 2] - 0.015)) % (2 * np.pi)
        for y, f_, o, b in ((1.050, 0.55, 0.004, 0.042), (1.070, 0.22, 0.005, 0.036), (1.086, 0.0, 0.0035, 0.026)):
            m = np.abs(q[:, 1] - y) < 0.008
            r = np.array(
                [
                    np.hypot(q[m, 0], q[m, 2] - 0.015)[np.abs((aw[m] - t + np.pi) % (2 * np.pi) - np.pi) < 0.06].max(
                        initial=0.05
                    )
                    for t in th
                ]
            )
            r = gaussian_filter1d(r, 3, mode="wrap")
            G2 = gurt_f(th, np.full(180, 1.022), 0.030)
            r = r * (1 - f_) + f_ * np.hypot(G2[:, 0], G2[:, 2] - 0.015) + o
            Pq = np.stack(
                [np.sin(th) * r, y + 0.006 * np.sin(th * 2 + y * 90) + 0.003 * np.sin(th * 5), -np.cos(th) * r + 0.015],
                1,
            )
            Nq = nn(Pq) + V(0, 0.55 * (f_ > 0), 0)
            out.append(band(Pq, Nq, b, 0.0045, w, "o_seide", zu=True))
    else:
        P2 = gurt_f(th, np.full(180, 1.066) + 0.004 * np.sin(th * 3), 0.021 + 0.004 * np.sin(th * 5 + 1))
        out.append(band(P2, nn(P2), 0.040, 0.004, w, "o_seide", zu=True))
    K = Form(False)
    for i, a in enumerate(np.radians(np.arange(26, 335, 21.5))):
        p = gurt_f(np.array([a]), 1.022 + 0.006 * np.sin(a * 2 + 1), 0.034)[0]
        n = p * V(1, 0, 1)
        n /= np.linalg.norm(n)
        M = np.stack([np.cross(V(0, 1, 0), n), V(0, 1, 0), n], 1)
        K.quader(p + n * 0.0065, (0.0150, 0.0175, 0.0030), 0.003, 0.0005, M, tag=2)
        K.quader(p + n * 0.0095, (0.0095, 0.0120, 0.0022), 0.002, 0.0005, M, tag=5 if i % 2 else 1)
    out += gussteil(
        K, ((-0.24, 0.97, -0.2), (0.24, 1.07, 0.2)), 0.0009, 20000, {2: "o_bronze", 1: "o_gold", 5: "o_jade"}, w
    )
    c = gurt_f(np.array([0.0]), 1.022, 0.034)[0] - V(0, 0, 0.012)
    out += setzen(vorlage("schnalle"), rot("y", 180) @ rot("z", 3), c, 1.15, lambda P: fest(P, hips=0.75, spine=0.25))
    # Seil mit Knoten und Quasten
    t = np.linspace(0.35, 2 * np.pi + 0.25, 260)
    out.append(seil(gurt_f(t, 0.985 + 0.012 * np.cos(t - 1.0), 0.047), 0.0062, w))
    k = gurt_f(np.array([0.30]), 0.984, 0.058)[0]
    out.append(
        seil(
            spline(
                np.array(
                    [
                        k + V(*q) * 0.012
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
            0.0062,
            w,
        )
    )
    for d, L in ((-0.03, 0.26), (0.05, 0.34)):
        q = robe(np.full(12, 0.30) + d * np.linspace(0, 1, 12), np.linspace(k[1] - 0.01, k[1] - L, 12), 0.030)
        q[0] = k
        out.append(seil(spline(q, 70), 0.0056, rock_w))
        out += quaste(q[-1], 0.075, 130, 0.011, rock_w, int(L * 100))
    return zusammen(out)


@baue
def lamellen_(z):
    out = []
    w = glatt_w(["hips", "spine", "chest"], 0.06)
    g = np.random.RandomState(4)
    for i in range(4):
        y = 1.158 - 0.031 * i
        off = (0.0135, 0.0205, 0.0235, 0.0250)[i]
        f, L = ring_auf(gurt_f, y, off)
        n = int(L / 0.0275)
        s = (np.arange(n) + 0.5 * (i % 2)) * L / n
        k = (np.sin(f(s)) < 0.02) | (g.rand(n) > (0.55 if z else 0.30))
        out += reihe(gurt_f, y, off, s[k], 0.0325, 0.046, 40 + i, w, oben=i == 0, mat=("o_bronze", "o_lamelle")[i % 2])
    # Schoß: links zwei volle Tafeln, rechts Reste
    for i in range(11):
        y = 0.965 - 0.0365 * i
        f, L = ring_auf(robe, y, 0.008)
        q = np.linspace(0, L * 0.99999, 2000)
        t = np.degrees(f(q))
        wl = lambda a: np.interp(a, t, q)
        for j, (a0, a1, a) in enumerate(((27, 82, 0.45), (96, 160, 0.6), (200, 262, 0), (272, 334, 0))):
            if i > (6, 5, 9, 10)[j] - (3 if z else 0):
                continue
            s0, s1 = wl(a0), wl(a1)
            n = int(round((s1 - s0) / 0.0300))
            s = s0 + (np.arange(n) + 0.5) * (s1 - s0) / n
            s = s if i % 2 == 0 else np.r_[s - (s1 - s0) / n / 2, s1]
            k = g.rand(len(s)) > a + 0.05 * i * (a > 0) + (0.25 if z else 0)
            if k.sum():
                out += reihe(
                    robe,
                    y,
                    0.008,
                    s[k],
                    0.0355,
                    0.054,
                    60 + i * 5 + j,
                    rock_w,
                    neig=0.115,
                    oben=i == 0,
                    mat="o_lamelle" if i % 3 == 1 else "o_bronze",
                )
    for a0, a1, yu in () if z else ((198, 264, 0.600), (270, 336, 0.562)):
        a = np.radians(np.r_[np.full(30, a0), np.linspace(a0, a1, 50), np.full(30, a1)])
        y = np.r_[np.linspace(0.985, yu, 30), np.full(50, yu), np.linspace(yu, 0.985, 30)]
        P = robe(a, y, 0.014)
        N = P * V(1, 0, 1)
        N = N / np.linalg.norm(N, axis=1)[:, None]
        P = np.stack([np.convolve(np.pad(P[:, q], 3, "edge"), np.ones(7) / 7, "valid") for q in range(3)], 1)
        out.append(band(P, N, 0.018, 0.0042, rock_w, "o_leder"))
        kn = Form(False)
        [kn.ell(P[k] + N[k] * 0.0045, (0.0044,) * 3) for k in range(3, 108, 5)]
        out += gussteil(kn, ((-0.36, 0.5, -0.32), (0.36, 1.0, 0.36)), 0.0014, 9000, {0: "o_gold"}, rock_w)
    return zusammen(out)
