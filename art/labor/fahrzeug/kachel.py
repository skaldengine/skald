"""Eine Kachel der Wiese, siehe strecke.py."""

import numpy as np
from skraw import Part
from terrain import fbm, ss


def tile(at, x0, z0, size, step, mat="fahrzeug_wiese"):
    a = np.linspace(0, size, n := int(round(size / step)) + 1)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y = at(X, Z)
    e = step
    N = np.stack(
        [(at(X - e, Z) - at(X + e, Z)) / (2 * e), np.ones_like(X), (at(X, Z - e) - at(X, Z + e)) / (2 * e)], -1
    ).reshape(-1, 3)
    # Zweite Schicht: Erde in Flecken
    earth = 0.6 * ss(0.30, 0.62, fbm(X * 0.02 + 3, Z * 0.02, 5))
    col = np.stack([np.ones_like(X), np.clip(earth, 0, 1), 0 * X, 0 * X], -1).reshape(-1, 4)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    # Schürze: Grobe und feine Kacheln liegen am Straßendamm bis zu 3,3 m auseinander
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    k = np.arange(len(ring))
    k2, o = (k + 1) % len(ring), n * n
    t = [
        q[:, [0, 1, 2]],
        q[:, [0, 2, 3]],
        np.stack([ring[k], ring[k2], o + k2], 1),
        np.stack([ring[k], o + k2, o + k], 1),
    ]
    return Part(
        mat,
        np.vstack([p, p[ring] - [0, 5.0, 0]]),
        np.vstack([N, N[ring]]),
        np.concatenate(t),
        None,
        np.vstack([col, col[ring]]),
    )
