"""Dünnes im Gang: Sinterhalme und Haarwurzeln, dazu der Schlauch, aus dem sie sind.
-> gang_{halme,haarwurzel}*.skraw"""

import numpy as np

from hoehle.ausgabe import M
from skraw import Part, write


def rohr(Q, R, n=7):
    """Dünner Schlauch entlang der Punkte Q mit Radien R: Ecken, Normalen, Dreiecke"""
    Q, R = np.asarray(Q, float), np.asarray(R, float)
    t = np.gradient(Q, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True).clip(1e-9)
    a = np.cross(t, [0.31, 0.13, 0.94])
    a /= np.linalg.norm(a, axis=1, keepdims=True).clip(1e-9)
    b = np.cross(t, a)
    w = np.arange(n) * 2 * np.pi / n
    N = a[:, None] * np.cos(w)[None, :, None] + b[:, None] * np.sin(w)[None, :, None]
    P = Q[:, None] + N * R[:, None, None]
    i, j = np.meshgrid(np.arange(len(Q) - 1), np.arange(n), indexing="ij")
    e = lambda k, l: (k * n + l % n).ravel()
    T = np.concatenate(
        [np.stack([e(i, j), e(i + 1, j + 1), e(i + 1, j)], 1), np.stack([e(i, j), e(i, j + 1), e(i + 1, j + 1)], 1)]
    )
    return P.reshape(-1, 3), N.reshape(-1, 3), T


def buendel(name, mat, rohre, farbe):
    P, N, T, C, o = [], [], [], [], 0
    for k, (Q, R) in enumerate(rohre):
        p, n, t = rohr(Q, R)
        P, N, T, o = P + [p], N + [n], T + [t + o], o + len(p)
        C.append(np.tile(farbe(k), (len(p), 1)))
    P, N, T = np.concatenate(P), np.concatenate(N), np.concatenate(T)
    f = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    um = (f * N[T].mean(1)).sum(1) < 0
    T[um] = T[um][:, ::-1]
    write(M + name + ".skraw", [Part(mat, P, N, T, None, np.concatenate(C))])


def halme():
    """Sinterhalme: Röhrchen, an denen der Tropfen hängt, in Schwärmen an der Decke"""
    for k, (n, weit, lang) in enumerate(((46, 0.55, 0.55), (30, 0.4, 0.95), (70, 0.95, 0.38))):
        r = np.random.default_rng(40 + k)
        X = []
        for _ in range(n):
            x, z = r.normal(0, weit * 0.5, 2)
            l = lang * r.uniform(0.15, 1) * np.exp(-((x * x + z * z) / weit**2)) + 0.04
            y = np.array([0.12, 0.0, -0.3 * l, -l * 0.8, -l])
            d = r.uniform(0.006, 0.012)
            X.append((np.column_stack([x + 0 * y, y, z + 0 * y]), d * np.array([2.6, 1.5, 1.05, 1, 0.7])))
        buendel(f"gang_halme{k}", "gang_sinter", X, lambda _: [r.uniform(0.7, 1), 0, r.random(), 1])


def haarwurzeln():
    """Was von oben durch den Fels gewachsen ist: feine Wurzeln, die in der Luft enden"""
    for k, (n, weit, lang) in enumerate(((26, 0.5, 1.5), (18, 0.28, 2.3), (34, 0.9, 0.9))):
        r = np.random.default_rng(60 + k)
        X = []
        for _ in range(n):
            x, z = r.normal(0, weit * 0.55, 2)
            l = lang * r.uniform(0.25, 1)
            t = np.linspace(0, 1, 11)
            g = np.cumsum(r.normal(0, 0.035, (11, 2)), 0)
            Q = np.column_stack([x + g[:, 0] * l, 0.15 - t * l, z + g[:, 1] * l])
            d = r.uniform(0.004, 0.013) if r.random() < 0.85 else r.uniform(0.02, 0.035)
            X.append((Q, d * (1.15 - 0.95 * t)))
            for _ in range(r.integers(0, 3)):
                a = r.integers(2, 8)
                u = np.linspace(0, 1, 6)
                w = r.normal(0, 0.16, 2)
                q = Q[a] + np.column_stack([w[0] * u, -u * l * r.uniform(0.1, 0.35), w[1] * u])
                X.append((q, d * 0.5 * (1.1 - 0.9 * u)))
        buendel(f"gang_haarwurzel{k}", "hoehle_wurzel", X, lambda _: [r.uniform(0.6, 1), 0, r.random(), 0])
