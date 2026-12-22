"""Karstgipfel im Dunst"""

import numpy as np
from scipy.ndimage import gaussian_filter

from skraw import Part, write
from terrain import fbm, ss
from .verlauf import SPIEL, TUERME


def gipfel():
    """Karstnadeln im Dunst hinter der Klamm"""
    r = np.random.default_rng(11)
    R = 100 * np.exp(np.linspace(0, np.log(16), 520))
    th = np.linspace(0, 2 * np.pi, 2400, endpoint=False)
    RR, T = np.meshgrid(R, th, indexing="ij")
    X, Z = RR * np.cos(T), RR * np.sin(T)
    K = []
    for _ in range(190):
        a, q = r.uniform(0, 2 * np.pi), 170 * np.exp(r.uniform(0, 1.9))
        K.append(
            (q * np.cos(a), q * np.sin(a), r.uniform(18, 46) * (q / 260) ** 0.55, r.uniform(75, 190) * (q / 300) ** 0.5)
        )
    K = [k for k in K if np.hypot(k[0], k[1]) > 520] + [(a, b, c * 0.92, d * 0.97) for a, b, c, d in TUERME]

    def h(x, z):
        wx, wz = x + 13 * fbm(x * 0.013, z * 0.013, 4), z + 13 * fbm(x * 0.013 + 7, z * 0.013, 4)
        y = 18 + 14 * fbm(x * 0.008, z * 0.008, 5) + ss(100, 125, np.hypot(x, z)) * 0
        for kx, kz, b, o in K:
            n = np.hypot(x - kx, z - kz) < b * 2.4
            if not n.any():
                continue
            d = np.hypot(wx[n] - kx, (wz[n] - kz) * 1.1) / b
            rau = fbm(x[n] * 0.05, z[n] * 0.05, 5, 0.55, True)
            k = np.clip(1.15 - d + 0.16 * rau, 0, 1)
            f = ss(0, 0.42, k) * (0.80 + 0.2 * ss(0.4, 1, k)) + 0.06 * np.sin(k * 24) * ss(0, 0.3, k) * ss(0.9, 0.5, k)
            y[n] = np.maximum(y[n], 14 + o * f * (1 + 0.10 * rau))
        return y - 26 * ss(135, 100, np.hypot(x, z))

    Y = h(X, Z)
    e = np.maximum(RR * 0.0028, 0.35)
    nx = -(h(X + e, Z) - h(X - e, Z)) / (2 * e)
    nz = -(h(X, Z + e) - h(X, Z - e)) / (2 * e)
    n, m = X.shape
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    fn = np.cross(p[t[0, 1]] - p[t[0, 0]], p[t[0, 2]] - p[t[0, 0]])
    t = t if fn[1] > 0 else t[:, ::-1]
    ny = 1 / np.sqrt(1 + nx**2 + nz**2)
    gruen = ss(0.34, 0.66, ny + 0.30 * fbm(X * 0.05, Z * 0.05, 5))
    ao = np.clip(0.8 + (Y - gaussian_filter(Y, (4, 6), mode=("nearest", "wrap"))) / RR * 7, 0.4, 1)
    write(
        SPIEL + "models/gipfel.skraw",
        [
            Part(
                "gipfel",
                p,
                np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3),
                t,
                None,
                np.stack([ao, 0 * ao, 0.5 + 0.5 * fbm(X * 0.02, Z * 0.02, 3), gruen], -1).reshape(-1, 4),
            )
        ],
    )
    print("Gipfel", len(t), flush=True)
