"""Textur der Haarkarten: python art/labor/gesichter/haartextur.py → games/labor/textures/gesichter_haar_*.png"""

import numpy as np

from haut import png, zu_srgb
from kopf import weich

rng = np.random.default_rng(21)


def textur(n=2048):
    """Acht Spalten: links dichte Strähnen, rechts einzelne Haare; die letzte ist ein einziges volles Haar"""
    ss, b = 2, n // 8
    A, C, X, O = (np.zeros((n, n), np.float32) for _ in range(4))
    y = (np.arange(n) + 0.5) / n
    for s, zahl in enumerate((34, 30, 26, 20, 13, 9, 5, 0)):
        gx = np.arange(b) + 0.5
        if s == 7:
            A[:, s * b : s * b + b], C[:, s * b : s * b + b], O[:, s * b : s * b + b] = 1, 0.8, 1
            X[:, s * b : s * b + b] = (gx / b * 2 - 1) * 0.8
            continue
        for k in range(zahl):
            tiefe = k / max(zahl - 1, 1)
            m = (
                b * (0.5 + rng.normal(0, 0.20))
                + b * 0.05 * np.sin(y * rng.uniform(2, 7) + rng.uniform(0, 6))
                + b * rng.normal(0, 0.12) * y**2
            )
            m = np.clip(m, 4, b - 4)
            w = rng.uniform(1.9, 3.4) * (1 - 0.55 * y**2) * weich((rng.uniform(0.50, 1.02) - y) / 0.22)
            x = (gx[None] - m[:, None]) / np.maximum(w, 0.05)[:, None]
            da = (np.abs(x) < 1) & (w > 0.3)[:, None]
            f = slice(s * b, s * b + b)
            hell = rng.uniform(0.62, 1.0) * (1 + 0.08 * np.sin(y * 40 + k))[:, None]
            A[:, f] = np.where(da, 1, np.maximum(A[:, f], np.clip(1.6 - np.abs(x), 0, 1) * (w > 0.3)[:, None]))
            C[:, f] = np.where(np.abs(x) < 1.6, hell, C[:, f])
            X[:, f] = np.where(da, np.broadcast_to(x, (n, b)) * 0.8, X[:, f])
            O[:, f] = np.where(np.abs(x) < 1.6, 0.45 + 0.55 * tiefe, O[:, f])
    C = np.where(C > 0, C, 0.7)
    png("haar_base", zu_srgb(C[..., None] * np.float32([1.0, 0.965, 0.90])))
    png("haar_alpha", A)
    png("haar_height", np.full((n, n), 0.5))
    png("haar_norm", np.stack([X * 0.5 + 0.5, np.full((n, n), 0.5)], 2))
    png("haar_orm", np.stack([np.where(O > 0, O, 0.6), np.full((n, n), 0.36), np.zeros((n, n))], 2))


if __name__ == "__main__":
    textur()
