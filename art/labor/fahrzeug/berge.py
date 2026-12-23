"""Berge um die Rennstrecke, siehe strecke.py."""

import os, sys

import numpy as np
from scipy.ndimage import gaussian_filter

HERE = os.path.dirname(os.path.abspath(__file__))
GAME = os.path.join(HERE, "..", "..", "..", "games", "labor")
sys.path[:0] = [os.path.join(HERE, "..", "..")]
from skraw import Part, write
from terrain import fbm, ss


def berge(land, HALF, tiles):
    """Ringe bis 9 km. Die Gipfel stammen aus dem Abtrag des Wetterlabors, weiter und höher gezogen"""
    sys.path.insert(0, os.path.join(HERE, "..", "himmel"))
    import importlib.util

    spec = importlib.util.spec_from_file_location("himmel_form", os.path.join(HERE, "..", "himmel", "form.py"))
    f = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(f)
    n, m = 420, 1800
    # Unter die letzten Kacheln der Wiese: Ohne Überlappung sieht man flach darüber hinweg durch eine Fuge
    inner = tiles - 36
    R = inner * (9000 / inner) ** np.linspace(0, 1, n)
    T = np.linspace(0, 2 * np.pi, m, endpoint=False)
    RR, TT = np.meshgrid(R, T, indexing="ij")
    q = 1 / np.maximum(np.abs(np.cos(TT)), np.abs(np.sin(TT)))
    RR = RR * (1 + (q - 1) * ss(1900, 880, RR))
    X, Z = RR * np.cos(TT), RR * np.sin(TT)
    k = 0.55

    def high(x, z):
        r = np.hypot(x, z)
        rim = land(x, z)
        peak = f.grob(x * k, z * k) * 1.35 + 40 * fbm(x * 0.004, z * 0.004, 5) + 6 * fbm(x * 0.03, z * 0.03, 4)
        return rim + (np.maximum(peak, 0) - 0.4 * rim) * ss(HALF, 3000, r)

    Y = high(X, Z)
    Y[np.maximum(np.abs(X), np.abs(Z)) < tiles - 1] -= 0.8
    e = np.maximum(RR * 0.003, 2.0)
    nx, nz = (high(X - e, Z) - high(X + e, Z)) / (2 * e), (high(X, Z - e) - high(X, Z + e)) / (2 * e)
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    if np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])[1] < 0:
        t = t[:, ::-1]
    steep = np.hypot(nx, nz)
    grass = ss(0.95, 0.5, steep + 0.35 * fbm(X * 0.007, Z * 0.007, 5)) * ss(
        1000, 520, Y + 140 * fbm(X * 0.0025, Z * 0.0025, 4)
    )
    ao = np.clip(0.82 + (Y - gaussian_filter(Y, 5, mode="nearest")) / RR * 14, 0.45, 1)
    col = np.stack([ao, 0 * ao, 0.5 + 0 * ao, grass], -1).reshape(-1, 4)
    write(
        os.path.join(GAME, "models", "fahrzeug_berge.skraw"),
        [Part("fahrzeug_berg", pos, np.stack([nx, 0 * nx + 1, nz], -1).reshape(-1, 3), t, None, col)],
    )
