"""Äußerste Stoffschicht rund um die Beine als Fläche"""

import numpy as np
from scipy.ndimage import gaussian_filter1d, map_coordinates, maximum_filter1d

from held_form import Strahl
from sdf import F
from .knochen import tuch


def netz_uv(n, m):
    i = (np.arange(n - 1)[:, None] * m + np.arange(m - 1)[None]).ravel()
    return np.r_[np.stack([i, i + m, i + m + 1], 1), np.stack([i, i + m + 1, i + 1], 1)]


_R = {}


def robe(th, y, off):
    """Äußerste Stoffschicht rund um die Beine als Fläche r(th, y), leicht geglättet"""
    if not _R:
        A, Y = np.meshgrid(np.linspace(0, 2 * np.pi, 181)[:-1], np.linspace(0.03, 1.03, 60), indexing="ij")
        D = np.stack([np.sin(A), 0 * A, -np.cos(A)], -1).reshape(-1, 3)
        O = np.stack([0 * Y, Y, 0 * Y + 0.015], -1).reshape(-1, 3)
        r = np.full(len(D), 0.13, F)
        for n in ("ober", "unter"):
            q = tuch(n)
            a, m = q.shape[:2]
            i = np.arange(a)[:, None]
            j = np.arange(m - 1)[None]
            x = (i * m + j).ravel()
            b = (((i + 1) % a) * m + j).ravel()
            S = Strahl(q.reshape(-1, 3), np.r_[np.stack([x, b, b + 1], 1), np.stack([x, b + 1, x + 1], 1)])
            f, h, _ = S.treffer(O + D * 0.8, -D, 0.75)
            r = np.maximum(r, np.where(h >= 0, 0.8 - f, 0))
        r = maximum_filter1d(r.reshape(A.shape), 5, axis=0, mode="wrap")
        _R["r"] = gaussian_filter1d(gaussian_filter1d(r, 2.5, axis=0, mode="wrap"), 1.5, axis=1, mode="nearest")
    th, y = np.broadcast_arrays(np.asarray(th, float), np.asarray(y, float))
    r = np.pad(_R["r"], ((0, 1), (0, 0)), "wrap")
    r = (
        map_coordinates(
            r, [(th / (2 * np.pi) * 180) % 180, np.clip((y - 0.03) / 1.0 * 59, 0, 59)], order=1, mode="nearest"
        )
        + off
    )
    return np.stack([np.sin(th) * r, y, -np.cos(th) * r + 0.015], -1)
