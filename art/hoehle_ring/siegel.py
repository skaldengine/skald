"""Siegel in der Mitte der Arena"""

import numpy as np

from .zeichnung import SR, Tafel, kurve


def siegelbild(n=2048):
    t = Tafel(n, n, n / (2 * SR), -SR, -SR)
    pol = lambda P, w: [(r * np.cos(w + a), r * np.sin(w + a)) for r, a in P]
    blatt = lambda f, g: [
        (1.12, -0.02),
        (1.45, -0.27 * f),
        (1.95, -0.30 * f),
        (2.25, -0.17 * f),
        (2.48 * g, 0),
        (2.25, 0.17 * f),
        (1.95, 0.30 * f),
        (1.45, 0.27 * f),
        (1.12, 0.02),
    ]
    for q, g, h in ((np.pi / 8, 1.0, 0.45), (0, 0.985, 0.75)):
        for i in range(8):
            w = i * np.pi / 4 + q
            t.flaeche(kurve(pol(blatt(1.05, g), w), False), h, 0.16, 0.03)
            t.ritz(
                pol(
                    [(1.25, -0.02)]
                    + [(1.12 + (r - 1.12) * 0.86, a * 0.72) for r, a in blatt(1.05, g)[1:-1]]
                    + [(1.25, 0.02)],
                    w,
                ),
                0.022,
                0.75,
            )
            for a in (-0.10, 0, 0.10):
                t.ritz(pol([(1.3, a * 0.5), (1.7, a), (2.08 - abs(a), a * 0.9)], w), 0.02, 0.8)
    u = np.linspace(0, 2 * np.pi, 90)
    t.flaeche(np.stack([1.10 * np.cos(u), 1.10 * np.sin(u)], 1), 0.5, 0.06, 0.03)
    for i in range(28):
        w = i * 2 * np.pi / 28
        v = u[::6]
        t.flaeche(
            np.stack([1.0 * np.cos(w) + 0.075 * np.cos(v), 1.0 * np.sin(w) + 0.075 * np.sin(v)], 1), 0.8, 0.07, 0.02
        )
    t.flaeche(np.stack([0.88 * np.cos(u), 0.88 * np.sin(u)], 1), 0.12, 0.03, 0.02)
    X, Y = np.meshgrid(*[(np.arange(n) + 0.5) / n * 2 * SR - SR] * 2)
    r, a = np.hypot(X, Y), np.arctan2(Y, X)
    for i in range(3):
        w = i * 2 * np.pi / 3
        t.strang(
            pol([(0.50, 0), (0.62, 0.55), (0.66, 1.2), (0.60, 1.8), (0.45, 2.4), (0.2, 2.9), (0.06, 3.0)], w),
            0.21,
            0.03,
            0.8,
            8,
            0.025,
        )
        t.ritz(pol([(0.56, 0.5), (0.6, 1.2), (0.52, 1.8), (0.36, 2.4)], w), 0.022, 0.75)
    ring = (r > 2.52) & (r < 3.03)
    t.H[ring] = 0.2
    t.L[ring] = 1
    for q in (2.52, 2.60, 2.95, 3.03):
        m = np.abs(r - q) < 0.014
        t.L[m] = 0
        t.H[m] *= 0.4
    t.H[((r > 2.53) & (r < 2.59)) | ((r > 2.96) & (r < 3.02))] = 0.6
    N = 28
    for i in range(N):
        P = [(0, 0), (0, 1), (0.82, 1), (0.82, 0.25), (0.32, 0.25), (0.32, 0.62), (0.55, 0.62)]
        t.ritz(
            [
                (ro * np.cos(w), ro * np.sin(w))
                for x, y in P
                for ro, w in [(2.66 + 0.23 * y, (i + x + 0.06) * 2 * np.pi / N)]
            ],
            0.030,
            3.2,
            False,
        )
    m = (r > 2.62) & (r < 2.93)
    t.L[m] = 1 - t.L[m] * 0.999
    t.H[m] = np.where(t.L[m] > 0.5, 0.6, 0.05)
    return t
