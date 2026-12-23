"""Bausteine: viele kleine Formen, krumme Stangen, Stricke, Tischbohlen"""

import numpy as np
from dorf import N9, ab, maser
from sdf import F, V, look, noise, seg, st
from werkstoff import hsh


def viele(p, L, nah=0.35, start=9.0):
    """Kleinster Abstand über viele kleine Formen. L: (Mitte, Radius, f(q)); gerechnet wird nur in der Nähe"""
    d = np.full(len(p), start, F)
    for c, r, f in L:
        q = p - np.asarray(c, F)
        m = (ab(q) < r + nah).all(1)
        if m.any():
            d[m] = np.minimum(d[m], f(q[m]))
    return d


def stange(p, a, b, r, s, krumm=0.02):
    """Geschälter Stamm: krumm, mit Astansätzen und Trockenrissen. Fern davon reicht der grobe Abstand"""
    d = seg(p, a, b)[0] - r - krumm * 1.7
    m = d < 0.035
    if m.any():
        d[m] = stange_(p[m], a, b, r, s, krumm)
    return d


def stange_(p, a, b, r, s, krumm):
    a, b = np.asarray(a, F), np.asarray(b, F)
    g = b - a
    L = np.linalg.norm(g)
    R = look(g / L)
    q = (p - a) @ R
    y = q[:, 1]
    t = np.clip(y / L, 0, 1)
    x = q[:, 0] - krumm * np.sin(t * np.pi * (1 + s % 2)) * (1 if s % 3 else -1)
    z = q[:, 2] - krumm * 0.6 * np.sin(t * 4 + s)
    w = np.arctan2(z, x)
    d = np.hypot(x, z) - r * (1.06 - 0.16 * t) - 0.05 * r * np.sin(w * 3 + s + y * 2)
    for i in range(3):
        h = L * (hsh(i, s) * 0.8 + 0.1)
        d = d - 0.22 * r * np.exp(
            -(((y - h) / (0.55 * r)) ** 2 + (np.angle(np.exp(1j * (w - hsh(s, i) * 6))) / 0.45) ** 2)
        )
    for i in range(2):
        d = d + 0.16 * r * np.exp(
            -((np.angle(np.exp(1j * (w - hsh(s, i + 5) * 6 - 0.25 * np.sin(y * 3)))) / 0.05) ** 2)
        ) * st(-0.2, 0.3, np.sin(y * (2 + i) + s))
    return np.maximum(d * 0.9, np.maximum(-y, y - L) + 0.02 * np.sin(w * 2 + s)) + maser(q, 1, s, 0.0022)


def strick(p, c, ax, r, n=5, t=0.0085):
    """n Windungen Seil um eine Achse"""
    q = (p - np.asarray(c, F)) @ look(ax)
    w = np.arctan2(q[:, 2], q[:, 0])
    y = q[:, 1] - t * 2.05 * w / (2 * np.pi) * 0
    k = np.clip(np.round(y / (2 * t)), -(n - 1) / 2, (n - 1) / 2)
    rr = np.hypot(q[:, 0], q[:, 2]) - r - 0.0025 * np.sin(k * 7)
    return np.hypot(rr, y - k * 2 * t) - t * (1 + 0.13 * np.sin(w * 16 + k * 2))


def bretter(p, x0, x1, B, dick, s):
    """Bohlen quer: B = (Mitte z, halbe Breite, Höhe, Kippung, Verlängerung links/rechts)"""
    d = N9(p)
    for i, (z, b, y, k, l, r) in enumerate(B):
        q = p - V(0, y, z)
        yy = q[:, 1] - k * q[:, 2] - 0.010 * np.sin(q[:, 0] * 1.4 + i * 2) - 0.35 * (q[:, 2] / 1.0) ** 2 * 0.3
        e = np.maximum(
            np.maximum(ab(q[:, 2] + 0.006 * np.sin(q[:, 0] * 3 + i)) - b, ab(yy) - dick),
            np.maximum(x0 - l - q[:, 0], q[:, 0] - x1 - r) + 0.012 * noise(q, V(1, 60, 60), 2, seed=i),
        )
        m = (e < 0.02) & (e < d + 0.02)
        e = e.astype(F)
        e[m] += maser(q[m], 0, s + i, 0.0032)
        d = np.minimum(d, e)
    return d
