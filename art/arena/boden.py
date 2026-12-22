"""Gepflasterter Platz mit Bannkreis"""

import os

import numpy as np

import skraw
from figure import OUT
from sdf import F, V, ln, noise, st
from .gestein import hsh
from .runen import rune, strich

# ---------------- Platz: Steinplatten in Ringen, Fugen, Brüche, Bannkreis
RINGE = np.array([0, 0.95, 1.75, 2.62, 3.45, 4.15, 4.95, 5.95, 6.9, 7.95, 8.9, 10.0, 11.0, 12.1, 13.1])
ZAHL = np.array([1, 7, 11, 16, 22, 26, 30, 34, 40, 44, 50, 56, 60, 66])


def kreis(x, z):
    """Abstand zu den Linien des Bannkreises"""
    r = np.hypot(x, z)
    a = np.arctan2(z, x)
    e = np.minimum.reduce([np.abs(r - q) for q in (3.50, 4.10, 4.98, 5.10)])
    n = 40
    k = a * n / (2 * np.pi)
    i = np.floor(k)
    u = (k - i - 0.5) * 2 * np.pi / n * 3.8
    e = np.minimum(
        e,
        np.minimum.reduce(
            [np.where((i * 7 + np.floor(i / 3)) % 10 == g, rune(u, r - 3.8, g, 0.13, 0.19), 9.0) for g in range(10)]
        ),
    )
    for k in range(7):  # siebenzackiger Stern
        t0, t1 = 2 * np.pi * k * 3 / 7 + 0.224, 2 * np.pi * (k + 1) * 3 / 7 + 0.224
        m = np.abs(strich(x, z, (3.5 * np.cos(t0), 3.5 * np.sin(t0), 3.5 * np.cos(t1), 3.5 * np.sin(t1))))
        e = np.minimum(e, m)
    for k in range(8):
        t = np.pi / 4 * k
        e = np.minimum(e, strich(x, z, (5.1 * np.cos(t), 5.1 * np.sin(t), 6.8 * np.cos(t), 6.8 * np.sin(t))))
        e = np.minimum(e, np.abs(np.hypot(x - 7.1 * np.cos(t), z - 7.1 * np.sin(t)) - 0.30))
    return e


def platz_h(x, z, voll=True):
    p = np.stack([x, 0 * x, z], 1).astype(F)
    wx = x + 0.030 * noise(p, 1.7, 3, seed=1)
    wz = z + 0.030 * noise(p, 1.7, 3, seed=2)
    r = np.hypot(wx, wz)
    i = np.clip(np.searchsorted(RINGE, r) - 1, 0, len(ZAHL) - 1)
    n = ZAHL[i]
    a = (np.arctan2(wz, wx) / (2 * np.pi) + 0.37 * np.sin(i * 5.1)) % 1 * n
    j = np.floor(a)
    er = np.minimum(r - RINGE[i], RINGE[i + 1] - r)
    ea = np.where(n > 1, np.minimum(a - j, 1 - a + j) * 2 * np.pi * r / n, 9)
    e = np.minimum(er, ea)
    k = hsh(i, j, 1)
    k2 = hsh(i, j, 2)
    k3 = hsh(i, j, 3)
    # gebrochene Platten: eine Linie quer hindurch, beide Hälften leicht versetzt
    am = (j + 0.5) / n * 2 * np.pi
    rm = (RINGE[i] + RINGE[i + 1]) / 2
    lu = (a - j - 0.5) * 2 * np.pi * r / n
    lv = r - rm
    c = lu * np.cos(k2 * 6.3) + lv * np.sin(k2 * 6.3) + 0.09 * noise(p, 3.5, 4, 0.6, seed=5) + (k3 - 0.5) * 0.2
    br = k2 > 0.55
    e = np.where(br, np.minimum(e, np.abs(c) * 1.6 + 0.004), e)
    seite = np.where(br, np.sign(c), 0)
    h = (k - 0.5) * 0.020 + seite * 0.006 * (k3 - 0.3) + (lu * (k3 - 0.5) + lv * (k2 - 0.5)) * 0.022
    weg = (k3 > 0.93) & (r > 2.6)
    h = np.where(weg, h - 0.075, h)
    worn = noise(p, 2.4, 4, 0.6, seed=8)
    h = (
        h
        - 0.040 * np.exp(-((np.maximum(e - 0.004, 0) / 0.010) ** 2))
        - 0.010 * np.exp(-((e / (0.030 + 0.025 * np.clip(worn, 0, 1))) ** 2))
    )
    h = (
        h
        + 0.0045 * worn
        + 0.0024 * noise(p, 11, 4, 0.6, seed=9)
        + 0.0012 * noise(p, 55, 2, seed=10)
        - 0.010 * np.clip(noise(p, 6.5, 3, seed=11) - 0.42, 0, 1) * 2
    )
    h = h - 0.05 * st(11.6, 12.9, r + 0.5 * noise(p, 0.8, 3, seed=12))
    g = kreis(x, z)
    return h, g, e, k


def platz(H=0.017, R=12.9):
    a = np.arange(-R, R + H, H)
    X, Z = np.meshgrid(a, a, indexing="ij")
    n = len(a)
    x, z = X.ravel(), Z.ravel()
    keep = np.hypot(x, z) < R
    out = [np.zeros(n * n, F) for _ in range(4)]
    idx = np.flatnonzero(keep)
    for c in range(0, len(idx), 400000):
        q = idx[c : c + 400000]
        for o, v in zip(out, platz_h(x[q], z[q])):
            o[q] = v
    h, g, e, k = out
    h = h - 0.016 * st(0.017, 0.008, g)
    y = (h + 0.004).reshape(n, n)
    gx, gz = np.gradient(y, H)
    N = np.stack([-gx, np.ones_like(gx), -gz], -1).reshape(-1, 3)
    N /= ln(N)[:, None]
    P = np.stack([x, y.ravel(), z], 1).astype(F)
    i = np.arange(n * n).reshape(n, n)
    K = keep.reshape(n, n)
    m = K[:-1, :-1] & K[1:, :-1] & K[1:, 1:] & K[:-1, 1:]
    q = np.stack([i[:-1, :-1][m], i[:-1, 1:][m], i[1:, 1:][m], i[1:, :-1][m]], 1)
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    used = np.flatnonzero(keep)
    mp = np.full(n * n, -1)
    mp[used] = np.arange(len(used))
    T = mp[T]
    P, N = P[used], N[used]
    e, k = e[used], k[used]
    C = np.zeros((len(P), 4), F)
    C[:, 0] = np.clip(0.45 + 0.55 * st(0, 0.035, e), 0, 1)
    C[:, 1] = np.maximum(
        0.85 * st(0.030, 0.004, e) * st(-0.35, 0.1, noise(P, 1.2, 3, seed=14)),
        0.60 * st(0.05, 0.5, noise(P, 0.7, 5, 0.6, seed=13)),
    )
    C[:, 2] = 0.25 + 0.5 * k
    parts = [skraw.Part("platte", P, N, T, None, C)]
    skraw.write(os.path.join(OUT, "platz.skraw"), parts)
    # Leuchtende Füllung der Rillen: dasselbe Raster, nur wo die Linien laufen
    H2 = 0.011
    a = np.arange(-7.6, 7.6, H2)
    n = len(a)
    X, Z = np.meshgrid(a, a, indexing="ij")
    x, z = X.ravel(), Z.ravel()
    g = np.concatenate([kreis(x[c : c + 400000], z[c : c + 400000]) for c in range(0, len(x), 400000)])
    K = (g < 0.0165).reshape(n, n)
    m = K[:-1, :-1] & K[1:, :-1] & K[1:, 1:] & K[:-1, 1:]
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1][m], i[:-1, 1:][m], i[1:, 1:][m], i[1:, :-1][m]], 1)
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    used = np.unique(T)
    mp = np.full(n * n, -1)
    mp[used] = np.arange(len(used))
    T = mp[T]
    h = platz_h(x[used], z[used])[0]
    P = np.stack([x[used], h - 0.0055, z[used]], 1).astype(F)
    C = np.tile(V(1, 0, 0.5, 0), (len(P), 1))
    skraw.write(
        os.path.join(OUT, "bannkreis.skraw"), [skraw.Part("bann", P, np.tile(V(0, 1, 0), (len(P), 1)), T, None, C)]
    )
