"""Efeu an der Wand und Wurzeln an der Böschung"""

import numpy as np

from .netz import Netz, V, blatt, nrm, rohr, weg


def efeublatt(net, p, n, unten, s, r):
    """fünflappiges Blatt, liegt auf der Fläche mit Normale n, Spitze Richtung unten"""
    n = nrm(np.array(n, float))
    y = nrm(unten - n * (unten @ n))
    x = np.cross(y, n)
    a = (
        np.array(
            [
                (0, 0),
                (0.42, -0.10),
                (0.55, 0.22),
                (0.30, 0.34),
                (0.36, 0.72),
                (0.13, 0.62),
                (0, 1.05),
                (-0.13, 0.62),
                (-0.36, 0.72),
                (-0.30, 0.34),
                (-0.55, 0.22),
                (-0.42, -0.10),
            ]
        )
        * s
    )
    z = np.array([0.10, -0.05, -0.10, 0.06, -0.12, 0.08, -0.16, 0.08, -0.12, 0.06, -0.10, -0.05]) * s * 1.3
    P = p + x * a[:, :1] + y * a[:, 1:] + n * z[:, None]
    m = p + y * 0.30 * s + n * 0.10 * s
    P = np.vstack([P, m])
    k = np.arange(12)
    T = np.stack([k, (k + 1) % 12, np.full(12, 12)], 1)
    if np.cross(P[1] - P[0], P[12] - P[0]) @ n < 0:
        T = T[:, ::-1]
    N = nrm(n + (P - m) * 0.5 / s * 0.6)
    net.add(P, N, T, (1, 0, r.rand(), 0.12))


def efeu(seed, B=1.3, H=3.2, dicht=1.0):
    """Efeu an einer Wand: Rückseite z = 0, wächst ab y = 0 nach oben, vorne +z"""
    r = np.random.RandomState(seed)
    Z, L_ = Netz("ranke"), Netz("efeu")
    K = [
        (V(r.normal() * 0.25 * B, -0.15, 0.015), nrm(V(r.normal() * 0.35, 1, 0)), H * r.uniform(0.6, 1.1), 0.012, 0)
        for _ in range(9)
    ]
    while K:
        p, d, L, R, t = K.pop()
        n = max(int(L / 0.07), 5)
        q = [np.array(p, float)]
        w = 0
        for i in range(n - 1):
            w = 0.82 * w + r.normal() * 0.30
            a = np.arctan2(d[0], d[1]) + w * 0.16
            a = np.clip(a, -1.5, 1.5) if t == 0 else a
            d = V(np.sin(a), np.cos(a), 0)
            q.append(q[-1] + d * L / (n - 1))
            q[-1][2] = 0.010 + 0.018 * np.abs(np.sin(i * 0.9 + p[0] * 9))
        q = np.array(q)
        q = q[np.abs(q[:, 0]) < B * 1.15]
        if len(q) < 4:
            continue
        rohr(Z, q, R * (1 - np.linspace(0, 0.8, len(q))), 5, (0.7, 0, 0.5, 0))
        if t < 2:
            for m in range(int(L * (4.2 if t == 0 else 3))):
                j = r.randint(1, len(q) - 1)
                s = r.choice([-1, 1])
                K.append(
                    (
                        q[j],
                        nrm(V(s * r.uniform(0.5, 1.3), r.uniform(-0.25, 1), 0)),
                        L * r.uniform(0.15, 0.45),
                        R * 0.55,
                        t + 1,
                    )
                )
        for j in range(1, len(q)):
            for m in range(r.poisson((1.1 + 1.0 * t) * dicht)):
                e = q[j] + V(r.normal() * 0.055, r.normal() * 0.055, r.uniform(0.02, 0.09))
                efeublatt(
                    L_,
                    e,
                    V(r.normal() * 0.45, r.uniform(-0.1, 0.75), 1),
                    V(r.normal() * 0.5, -1, 0.25),
                    r.uniform(0.030, 0.075),
                    r,
                )
    return [Z.part(), L_.part()]


def wurzeln(seed, B=1.6, H=1.3):
    """Wurzelwerk, das aus einer Böschung hängt: oben bei y = 0, hängt nach −y, vorne +z"""
    r = np.random.RandomState(seed)
    Z = Netz("wurzel")
    G = Netz("drygrass")
    for k in range(34):
        x = r.uniform(-B, B)
        L = H * r.uniform(0.35, 1.1)
        q = weg(
            r, (x, r.uniform(-0.05, 0.12), -0.25), (r.normal() * 0.6, -0.15, 1), L + 0.3, 18, 0.55, (0, -2.6, -0.35)
        )
        R = r.uniform(0.006, 0.024)
        rohr(Z, q, R * (1 - np.linspace(0, 0.85, 18)), 7, (1, 0, r.rand(), 0), rauh=0.10, rng=r)
        for m in range(r.randint(2, 7)):
            e = q[r.randint(5, 17)]
            rohr(
                Z,
                weg(
                    r, e, r.normal(size=3) * V(1, 0.3, 0.6) + V(0, -0.6, 0.2), r.uniform(0.1, 0.5), 8, 0.5, (0, -1.6, 0)
                ),
                np.linspace(R * 0.4, 0.0012, 8),
                4,
                (1, 0, r.rand(), 0),
                0.15 * np.linspace(0, 1, 8),
            )
    for k in range(230):
        x = r.uniform(-B, B)
        b = r.normal(0, 0.8)
        blatt(
            G,
            (x, r.uniform(-0.02, 0.06), r.uniform(-0.25, 0.05)),
            (np.sin(b) * 0.4, r.uniform(-0.1, 0.8), 1),
            (0, 1, 0.3),
            r.uniform(0.14, 0.42),
            0.003,
            6,
            r.uniform(0.7, 1.7),
            (0.7, 0, r.rand(), 0.7),
            form=lambda u: (1 - u) ** 0.55,
        )
    return [Z.part(), G.part()]
