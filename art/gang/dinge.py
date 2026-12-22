"""Kleine Dinge im Gang: Tropfsteinsäulen, Sinterbecken, Steinmännchen, Gebetsschnur, das
Netz für das Wasserlicht und die grobe Hülle, an der Kamera und Funken anstoßen. -> games/klamm/models/gang_*.skraw"""

import numpy as np

import hoehle_form as form
from hoehle.ausgabe import GROB, M
from hoehle_dinge.werkstatt import fest
from sdf import F, ell, mesh as netz, noise, smin, st
from skraw import Part, write
from .faeden import haarwurzeln, halme, rohr
from .linie import lage
from .netze import HALLE, TEILE, teil

SINT = lambda P, N: 0.55 + 0.6 * noise(P, (0.9, 0.12, 0.9), 3, 0.5, 7)


def saeulen():
    """Zapfen und Stumpf sind zusammengewachsen"""
    for k, (H, R) in enumerate(((5.4, 0.30), (4.6, 0.22), (6.2, 0.40))):

        def f(p, H=H, R=R, k=k):
            x, y, z = p.T
            t = y / H
            d = None
            for i, (a, b, g) in enumerate(((0, 0, 1), (1.5, 0.5, 0.55), (-0.9, 1.3, 0.42))):
                e = np.hypot(x - a * R - 0.05 * np.sin(y * 1.7 + i), z - b * R - 0.05 * np.cos(y * 1.3 + i * 2))
                w = np.arctan2(z - b * R, x - a * R)
                weit = 0.50 + 1.1 * np.exp(-np.maximum(t, 0) * 7) + 1.25 * np.exp(-np.maximum(1 - t, 0) * 6)
                weit = weit + 0.10 * np.sin(y * 3.1 + 2 * noise(p, 0.7, 2, 0.5, i)) + 0.07 * np.sin(w * 9 + y)
                e = (e - R * g * weit) * 0.7
                if i:
                    e = np.maximum(e, np.minimum(y - H * (0.35 + 0.1 * i), H * (0.62 + 0.1 * i) - y))
                d = e if d is None else smin(d, e, R * 0.5)
            d = d + 0.07 * R * noise(p, (3 / R * 0.4, 0.9, 3 / R * 0.4), 4, 0.5, k)
            return np.maximum(np.maximum(d, -0.7 - y), y - H - 0.9)

        w = R * 4.2
        fest(
            f"gang_saeule{k}",
            f,
            (-w, -0.8, -w),
            (w, H + 1, w),
            0.035,
            "gang_sinter",
            SINT,
            R=(0.06, 0.2, 0.6),
            grow=2.6,
        )


def becken():
    """Sinterbecken: runde Schalen, die einander überlappen, zur Wand (z = 0) hin höher. In jeder steht Wasser"""
    for k, (b, t, zahl) in enumerate(((3.6, 1.8, 17), (2.6, 1.4, 11))):
        r = np.random.default_rng(100 + k)
        a, dh = 0.017 * GROB, 0.055
        X, Z = np.meshgrid(np.arange(-b / 2 - 0.3, b / 2 + 0.3, a), np.arange(-0.4, t + 0.3, a), indexing="ij")
        p = np.stack([X.ravel(), 0 * X.ravel(), Z.ravel()], 1).astype(F)
        n = lambda f, o, s: noise(p, f, o, 0.5, s + 50 * k).reshape(X.shape)
        # Schalen: Mitte, Radius, Stufe. Die äußeren liegen tief und sind klein
        S = []
        for i in range(zahl):
            z = t * 0.82 * (i / zahl) ** 0.8
            S.append(
                (
                    r.uniform(-1, 1) * b * 0.42 * (1 - 0.35 * z / t),
                    z,
                    r.uniform(0.20, 0.42) * (1.35 - 0.5 * z / t),
                    max(0, round(2.7 * (1 - z / t) + r.normal(0, 0.45))),
                )
            )
        Y, G, Q = np.full(X.shape, -0.06), np.full(X.shape, -1), np.zeros(X.shape)
        krumm = 0.15 * n(1.9, 2, 1) + 0.02 * n(7, 2, 2)
        for x, z, R, h in S:
            d = np.hypot(X - x, (Z - z) * 1.15) - R + krumm
            rand = np.exp(-((d / 0.062) ** 2))
            innen = (h + 0.45) * dh + 0.42 * dh * rand - 0.02 * st(0, -0.2, d)
            hang = (h + 0.87) * dh * np.exp(-np.maximum(d, 0) / (0.11 + 0.05 * h)) - 0.06 * st(0.05, 0.4, d)
            y = np.where(d < 0, innen, hang)
            vorn = y > Y
            Y, G, Q = np.where(vorn, y, Y), np.where(vorn, np.where(d < -0.03, h, -1), G), np.where(vorn, rand, Q)
        Y = Y + 0.008 * n(7, 3, 3)
        P = np.stack([X, Y, Z], -1).reshape(-1, 3)
        i = np.arange(X.size).reshape(X.shape)
        e, f, g, h = (w.ravel() for w in (i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]))
        T = np.concatenate([np.stack([e, g, f], 1), np.stack([e, h, g], 1)])
        T = T[(Y.ravel()[T] > -0.05).any(1)]
        nx, nz = np.gradient(Y, a, a)
        N = np.stack([-nx, np.ones_like(nx), -nz], -1).reshape(-1, 3)
        N /= np.linalg.norm(N, axis=1, keepdims=True)
        ao = np.clip(0.55 + 0.45 * Q, 0.3, 1).ravel()
        C = np.stack([ao, 0 * ao, 0.5 + 0.5 * n(1.5, 2, 5).ravel(), np.clip(0.55 + 0.6 * n(2, 2, 6).ravel(), 0, 1)], 1)
        teile = [Part("gang_sinter", P, N, T, None, C)]
        G = G.ravel()
        W = T[(G[T].min(1) >= 0) & (G[T].max(1) == G[T].min(1))]
        v, w = np.unique(W, return_inverse=True)
        O = P[v].copy()
        O[:, 1] = (G[v] + 0.60) * dh
        N = np.tile([0, 1.0, 0], (len(v), 1))
        teile.append(Part("gang_becken", O, N, w.reshape(-1, 3), None, np.tile([1.0, 0, 0.5, 0], (len(v), 1))))
        write(M + f"gang_becken{k}.skraw", teile)


def steinmaennchen():
    """Wer hier durchging, hat einen Stein dazugelegt"""
    for k, (n, breit) in enumerate(((6, 0.20), (5, 0.15), (7, 0.26))):
        r = np.random.default_rng(80 + k)
        S, y, R = [], 0.0, breit
        for i in range(n):
            h = R * r.uniform(0.34, 0.55)
            S.append(
                (
                    r.normal(0, 0.10 * R),
                    y + h * 0.86,
                    r.normal(0, 0.10 * R),
                    R,
                    h,
                    R * r.uniform(0.7, 0.95),
                    r.uniform(0, 3),
                    i,
                )
            )
            y += h * 1.72
            R *= r.uniform(0.70, 0.88)

        def f(p, S=S):
            d = None
            for x, y, z, a, h, c, w, i in S:
                co, si = np.cos(w), np.sin(w)
                D = np.array([[co, 0, si], [0.08 * si, 1, 0.05], [-si, 0, co]], F)
                e = ell(p, (x, y, z), (a, h, c), D)
                e = (
                    e * 0.8
                    + 0.09 * a * noise(p, 1.5 / a, 3, 0.5, i)
                    + 0.05 * a * np.abs(noise(p, 0.8 / a, 2, 0.5, i + 9))
                )
                d = e if d is None else np.minimum(d, e)
            return d

        w = breit * 1.5
        fest(
            f"gang_steinmann{k}", f, (-w, -0.05, -w), (w, y + 0.06, w), 0.008, "gang_kiesel", None, R=(0.01, 0.04, 0.12)
        )


def fahnen():
    """Kurze Gebetsschnur quer durch den Gang, von der Nässe ausgeblichen und zerschlissen"""
    r = np.random.default_rng(12)
    L, durch = 4.4, 0.55
    y = lambda x: -4 * durch * (x / L) * (1 - x / L)
    x = np.linspace(0, L, 40)
    P, N, T = rohr(np.column_stack([x, y(x), 0 * x]), np.full(40, 0.006), 6)
    lose = lambda q: 0.05 * np.sin(np.pi * np.clip(q / L, 0, 1))
    teile = [Part("hoehle_seil", P, N, T, None, np.column_stack([np.ones((len(P), 1)), 0 * P[:, :2], lose(P[:, :1])]))]
    farben = ("blau", "weiss", "rot", "gruen", "gelb")
    V = {f: [] for f in farben}
    for k, m in enumerate(np.arange(0.25, L - 0.2, 0.235)):
        if r.random() < 0.18:
            continue  # abgefallen
        b, h = 0.19, 0.24 * r.uniform(0.55, 1.0)
        u, v = np.meshgrid(np.linspace(0, 1, 9), np.linspace(0, 1, 11), indexing="ij")
        saum = h * (1 - 0.28 * np.abs(np.interp(u[:, 0], np.linspace(0, 1, 6), r.random(6)))[:, None] * v)
        X = m + b * (u - 0.5) * (1 - 0.08 * v)
        Z = 0.035 * v * np.sin(u * 7 + k) + r.normal(0, 0.05) * v
        Q = np.stack([X, y(X) - v * saum, Z], -1).reshape(-1, 3)
        i = np.arange(99).reshape(9, 11)
        a, c, d, e = (w.ravel() for w in (i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]))
        t = np.concatenate([np.stack([a, c, d], 1), np.stack([a, d, e], 1)])
        n = np.tile([0, 0, 1.0], (99, 1))
        if np.cross(Q[t[0, 1]] - Q[t[0, 0]], Q[t[0, 2]] - Q[t[0, 0]])[2] < 0:
            t = t[:, ::-1]
        V[farben[k % 5]].append(
            (Q, n, t, np.stack([0.75 - 0.2 * v, 0 * v, 0 * v + r.random(), lose(X) + 0.10 * v], -1).reshape(-1, 4))
        )
    for f, W in V.items():
        o = np.cumsum([0] + [len(w[0]) for w in W])
        teile.append(
            Part(
                "hoehle_tuch_" + f,
                *(np.concatenate([w[j] for w in W]) for j in (0, 1)),
                np.concatenate([w[2] + a for w, a in zip(W, o)]),
                None,
                np.concatenate([w[3] for w in W]),
            )
        )
    write(M + "gang_fahnen.skraw", teile)


def wassernetz():
    """Hohlkugel aus unregelmäßigen Maschen. Ein Licht darin wirft das Netz, das die Sonne durch Wellen zeichnet"""
    r = np.random.default_rng(3)
    from scipy.spatial import SphericalVoronoi

    q = r.normal(size=(170, 3))
    q /= np.linalg.norm(q, axis=1, keepdims=True)
    V = SphericalVoronoi(q)
    V.sort_vertices_of_regions()
    P, T, o = [], [], 0
    for c, reg in zip(q, V.regions):
        # Jede Zelle wird bis auf den hellen Saum am Rand gefüllt: durch die Säume fällt das Licht
        e = V.vertices[reg]
        k = len(e)
        fein = np.concatenate(
            [e[i] + (e[(i + 1) % k] - e[i]) * np.linspace(0, 1, 5, endpoint=False)[:, None] for i in range(k)]
        )
        for _ in range(2):
            fein = (np.roll(fein, 1, 0) + 2 * fein + np.roll(fein, -1, 0)) / 4
        s = c + (fein - c) * r.uniform(0.74, 0.90)
        s = np.vstack([c, s / np.linalg.norm(s, axis=1, keepdims=True)])
        m = len(fein)
        P.append(s)
        T.append(np.stack([np.zeros(m, int), 1 + np.arange(m), 1 + (np.arange(m) + 1) % m], 1) + o)
        o += m + 1
    P, T = np.concatenate(P), np.concatenate(T)
    write(
        M + "gang_wassernetz.skraw",
        [Part("gang_schwarz", P * 0.30, P, T, None, np.tile([1.0, 0, 0.5, 0], (len(P), 1)))],
    )


def huelle():
    """Grobe Wand für die Physik, unsichtbar. In beiden Szenen dieselbe"""
    P, N, T = netz(form.hohl, (-24, -3.4, HALLE - 6), (17, 14.5, 126.5), 0.32, B=8, grow=2.4)
    N, T = -N, T[:, ::-1].copy()
    m = P[T].mean(1)
    s, u, _ = lage(m[:, 0], m[:, 2])
    from .linie import bei

    T, s = [a[(m[:, 1] > bei(s)[:, 2] + 0.05) & (m[:, 2] > HALLE - 5)] for a in (T, s)]
    w = teil(s)
    for k, name in enumerate(TEILE):
        v, t = np.unique(T[w == k], return_inverse=True)
        C = np.tile([1.0, 0, 0.5, 0], (len(v), 1))
        write(M + f"gang_huelle_{name}.skraw", [Part("gang_fels", P[v], N[v], t.reshape(-1, 3), None, C)])


def ding():
    halme()
    haarwurzeln()
    saeulen()
    becken()
    steinmaennchen()
    fahnen()
    wassernetz()
    huelle()
