"""Arenaboden und Höhlenschale"""

import numpy as np

import skraw
from sdf import F, V, ln, noise, st
from .werkzeug import OUT, R, farbe


def boden():
    # Platten in Ringen, Fugen 1–3 cm tief, Kanten leicht verworfen, innerhalb ±1.5 cm
    n = 520
    r = np.concatenate([np.linspace(0.02, 22, n), np.linspace(22.2, 46, 60)])
    m = 1100
    a = np.linspace(0, 2 * np.pi, m, endpoint=False)
    G, A = np.meshgrid(r, a, indexing="ij")
    g, w = G.ravel().astype(F), A.ravel().astype(F)
    P = np.stack([np.sin(w) * g, 0 * g, np.cos(w) * g], 1).astype(F)
    q = P * V(1, 0, 1)
    gw = g + noise(q, 0.7, 2, seed=1) * 0.05
    kr = np.array([0, 1.4, 2.6, 4.1, 5.8, 7.6, 9.5, 11.5, 13.6, 15.8, 18.1, 20.5, 60])
    i = np.searchsorted(kr, gw, "right") - 1
    i = i.clip(0, 11)
    zahl = np.array([1, 8, 12, 16, 22, 28, 34, 40, 46, 52, 60, 66])
    vers = R.uniform(0, 6, 12)
    t = (w + vers[i] + noise(q, 0.9, 2, seed=5) * 0.03 / np.maximum(g, 1) * 3) / (2 * np.pi) * zahl[i]
    s = np.floor(t)
    ft = np.abs(t - s - 0.5) * 2
    bw = 2 * np.pi * np.maximum(g, 0.3) / zahl[i]
    dq = (1 - ft) * 0.5 * bw
    dr = np.minimum(gw - kr[i], kr[(i + 1).clip(0, 12)] - gw)
    d = np.minimum(np.where(zahl[i] > 1, dq, 9), np.where(i == 0, kr[1] - gw, dr))
    d = d + noise(q, 9, 3, seed=8) * 0.012
    h_ = np.sin(i * 12.9898 + (s % zahl[i]) * 78.233) * 43758.5453
    h_ = h_ - np.floor(h_)
    y = (
        -0.026 * (1 - st(0.0, 0.045, d))
        + (h_ - 0.5) * 0.014
        + noise(q, 3.1, 3, seed=2) * 0.004
        + noise(q, 24, 2, seed=4) * 0.0012
    )
    # Rinne in der Mitte und bei r = 17 ein Runenband
    band = np.exp(-(((g - 16.95) / 0.05) ** 2)) + np.exp(-(((g - 0.95) / 0.03) ** 2))
    y = y - 0.012 * band
    y = np.where(g > 22, noise(q, 0.25, 4, seed=11) * 0.5 * st(22, 30, g) + 0.02 * g * st(24, 40, g), y)
    P[:, 1] = y
    idx = np.arange(len(r) * m).reshape(len(r), m)
    a_, b_ = idx[:-1], idx[1:]
    an, bn = np.roll(a_, -1, 1), np.roll(b_, -1, 1)
    T = np.concatenate([np.stack([a_, b_, bn], -1).reshape(-1, 3), np.stack([a_, bn, an], -1).reshape(-1, 3)])
    Y = P.reshape(len(r), m, 3)
    du = np.gradient(Y, axis=0)
    dv = np.roll(Y, -1, 1) - np.roll(Y, 1, 1)
    N = np.cross(dv, du).reshape(-1, 3)
    N = N * np.sign(N[:, 1:2])
    N /= ln(N)[:, None].clip(1e-9)
    C = farbe(P, ao=0.45 + 0.55 * st(-0.02, 0.004, y), var=np.clip(0.25 + 0.5 * h_ + 0.2 * noise(q, 2, 3), 0, 1))
    C[:, 3] = np.clip(0.75 * (1 - st(0.0, 0.10, d)) + 0.6 * st(0.1, 0.6, noise(q, 0.35, 3, seed=21)), 0, 1) * (g < 40)
    T = T.astype(np.uint32)
    c = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])[:, 1] < 0
    T[c] = T[c][:, ::-1]
    skraw.write(OUT + "kampfboden.skraw", [skraw.Part("stone", P, N.astype(F), T, None, C)])


def hoehle():
    # Schale mit Öffnung oben, von innen gesehen
    n, m = 300, 720
    v = np.linspace(-0.12, 0.985, n)
    a = np.linspace(0, 2 * np.pi, m, endpoint=False)
    G, A = np.meshgrid(v, a, indexing="ij")
    v, w = G.ravel(), A.ravel()
    c = np.cos(v * np.pi / 2)
    d = np.stack([np.sin(w) * c, np.sin(v * np.pi / 2) * 1.28, np.cos(w) * c], 1).astype(F)
    rad = (
        40
        + 7 * noise(d, 1.6, 3, seed=5)
        + 3.2 * np.abs(noise(d * V(1, 0.35, 1), 4.2, 4, seed=6)) * 2
        + 1.1 * noise(d, 13, 4, seed=7)
    )
    P = (d * rad[:, None]).astype(F)
    P[:, 1] -= 1.0
    o = ln(P[:, [0, 2]]) > 8.5 + 1.6 * noise(d, 5, 3, seed=9)
    idx = np.arange(n * m).reshape(n, m)
    a_, b_ = idx[:-1], idx[1:]
    an, bn = np.roll(a_, -1, 1), np.roll(b_, -1, 1)
    T = np.concatenate([np.stack([a_, bn, b_], -1).reshape(-1, 3), np.stack([a_, an, bn], -1).reshape(-1, 3)])
    T = T[(o[T].all(1)) | (P[T].mean(1)[:, 1] < 25)].astype(np.uint32)
    f = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]])
    k = (f * (P[T].mean(1) - V(0, 12, 0))).sum(1) > 0
    T[k] = T[k][:, ::-1]
    f[k] *= -1
    N = np.zeros_like(P)
    for j in range(3):
        np.add.at(N, T[:, j], f)
    N /= ln(N)[:, None].clip(1e-9)
    u, i = np.unique(T, return_inverse=True)
    C = farbe(P, ao=np.clip(0.75 + 0.25 * noise(d, 6, 2), 0.3, 1))
    C[:, 3] = 0.5 * st(0.2, 0.7, N[:, 1])
    skraw.write(OUT + "kampfhoehle.skraw", [skraw.Part("fels", P[u], N[u], i.reshape(-1, 3), None, C[u])])
