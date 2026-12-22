"""Gezackte Risse und Spalten im Boden"""

import numpy as np

import skraw
from sdf import F, V, ln
from .werkzeug import OUT, flach


def strahl(p0, ri, L, b0, r, k=26):
    """gezackter Riss als schmales Band"""
    p = np.array(p0, F)
    w = ri
    Q = []
    for i in range(k + 1):
        Q.append(p.copy())
        w += r.normal(0, 0.34) + 0.12 * (ri - w)
        p = p + V(np.sin(w), 0, np.cos(w)) * L / k
    Q = np.array(Q)
    t = np.gradient(Q, axis=0)
    s = np.stack([t[:, 2], 0 * t[:, 0], -t[:, 0]], 1)
    s /= ln(s)[:, None].clip(1e-6)
    u = np.linspace(0, 1, k + 1)
    b = b0 * (1 - u) ** 0.8 * (1 + 0.5 * r.uniform(-1, 1, k + 1)) + 0.002
    P = np.concatenate([Q - s * b[:, None], Q + s * b[:, None]])
    i = np.arange(k)
    T = np.concatenate([np.stack([i, i + 1, i + k + 2], 1), np.stack([i, i + k + 2, i + k + 1], 1)])
    return P, T, Q


def band(L, name, mat="glutriss"):
    P = []
    T = []
    o = 0
    for p, t in L:
        P.append(p)
        T.append(t + o)
        o += len(p)
    P = np.concatenate(P)
    P[:, 1] += 0.012
    skraw.write(OUT + name + ".skraw", [flach(P, np.concatenate(T), mat)])


def riss():
    # Einschlag: Radius 1, sternförmig verzweigt
    r = np.random.RandomState(3)
    L = []
    for i in range(11):
        a = i / 11 * 2 * np.pi + r.normal(0, 0.15)
        p, t, q = strahl((np.sin(a) * 0.06, 0, np.cos(a) * 0.06), a, r.uniform(0.6, 1.05), 0.024, r)
        L.append((p, t))
        for k in (8, 15):
            s = r.choice((-1, 1))
            p, t, _ = strahl(q[k], a + s * r.uniform(0.5, 1.0), r.uniform(0.2, 0.42), 0.011, r, 12)
            L.append((p, t))
    band(L, "riss")


def spalt():
    # langer Riss nach vorn (-z), 1 m lang: im Spiel aneinandergesetzt
    r = np.random.RandomState(5)
    L = []
    n = 40
    z = -np.linspace(0, 1, n)
    x = np.cumsum(r.normal(0, 0.016, n))
    x = x - np.linspace(0, x[-1], n)
    b = 0.030 * (1 + 0.6 * r.uniform(-1, 1, n))
    P = np.concatenate([np.stack([x - b, 0 * x, z], 1), np.stack([x + b, 0 * x, z], 1)])
    i = np.arange(n - 1)
    T = np.concatenate([np.stack([i, i + 1, i + n + 1], 1), np.stack([i, i + n + 1, i + n], 1)])
    L.append((P.astype(F), T))
    for k in range(3, 38, 5):
        s = r.choice((-1, 1))
        p, t, _ = strahl((x[k], 0, z[k]), np.pi + s * r.uniform(0.6, 1.2), r.uniform(0.18, 0.5), 0.012, r, 14)
        L.append((p, t))
    band(L, "spalt")
