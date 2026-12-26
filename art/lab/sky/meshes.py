import struct

import numpy as np
from scipy.ndimage import gaussian_filter
from skraw import Part, write

from form import ROOT, fbm, height, ss

OUT = ROOT + "/tests/lab/"
RAND = 256.0


def grid(a, b):
    i = np.arange(a * b).reshape(a, b)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    return np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])


def tile(x0, z0, size, step):
    n = int(round(size / step)) + 1
    e = min(step, 0.1)
    a = np.linspace(0, size, n)
    X, Z = np.meshgrid(x0 + a, z0 + a, indexing="ij")
    Y, earth, trail = height(X, Z)
    nx = -(height(X + e, Z)[0] - height(X - e, Z)[0]) / (2 * e)
    nz = -(height(X, Z + e)[0] - height(X, Z - e)[0]) / (2 * e)
    core = max(0.6 / step, 0.8)
    rand = np.minimum(np.minimum(X - x0, x0 + size - X), np.minimum(Z - z0, z0 + size - Z))
    ao = np.clip(1 + (Y - gaussian_filter(Y, core, mode="nearest")) * 5 * ss(0, 1.2, rand), 0.55, 1)
    colourful = 0.5 + 0.5 * fbm(X * 0.09, Z * 0.09, 4)
    p = np.stack([X, Y, Z], -1).reshape(-1, 3)
    c = np.stack([ao, earth, colourful * 0, 0 * ao], -1).reshape(-1, 4)
    nr = np.stack([nx, np.ones_like(nx), nz], -1).reshape(-1, 3)
    i = np.arange(n * n).reshape(n, n)
    ring = np.concatenate([i[:-1, 0], i[-1, :-1], i[:0:-1, -1], i[0, :0:-1]])
    k = np.arange(len(ring))
    k2, o = (k + 1) % len(ring), n * n
    t = [grid(n, n), np.stack([ring[k], ring[k2], o + k2], 1), np.stack([ring[k], o + k2, o + k], 1)]
    return Part(
        "sky_ground",
        np.vstack([p, p[ring] - [0, 0.8, 0]]),
        np.vstack([nr, nr[ring]]),
        np.concatenate(t),
        None,
        np.vstack([c, c[ring]]),
    )


def valley():
    S = 32
    near, fern = [], []
    for i in range(int(-RAND / S), int(RAND / S)):
        for j in range(int(-RAND / S), int(RAND / S)):
            d = np.hypot(max(abs(i * S + 16) - 16, 0), max(abs(j * S + 16 - 10) - 16, 0))
            step = 0.2 if d < 40 else 0.4 if d < 80 else 0.8
            (near if d < 40 else fern).append(tile(float(i * S), float(j * S), S, step))
    write(OUT + "models/sky_meadow.skraw", near)
    write(OUT + "models/sky_valley.skraw", fern)


def mountains():
    n, m = 620, 2400
    R = 250 * (5950 / 250) ** np.linspace(0, 1, n)
    T = np.linspace(0, 2 * np.pi, m, endpoint=False)
    RR, TT = np.meshgrid(R, T, indexing="ij")
    q = 1 / np.maximum(np.abs(np.cos(TT)), np.abs(np.sin(TT)))
    RR = RR * (1 + (q - 1) * ss(700, 260, RR))
    X, Z = RR * np.cos(TT), RR * np.sin(TT)
    Y = height(X, Z)[0]
    Y[np.maximum(np.abs(X), np.abs(Z)) < RAND] -= 0.6
    e = np.maximum(RR * 0.0022, 0.4)
    nx = -(height(X + e, Z)[0] - height(X - e, Z)[0]) / (2 * e)
    nz = -(height(X, Z + e)[0] - height(X, Z - e)[0]) / (2 * e)
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = i[:-1], np.roll(i, -1, 1)[:-1], np.roll(i, -1, 1)[1:], i[1:]
    t = np.concatenate([np.stack([a, b, c], -1).reshape(-1, 3), np.stack([a, c, d], -1).reshape(-1, 3)])
    pos = np.stack([X, Y, Z], -1).reshape(-1, 3)
    if np.cross(pos[t[0, 1]] - pos[t[0, 0]], pos[t[0, 2]] - pos[t[0, 0]])[1] < 0:
        t = t[:, ::-1]
    steep = np.hypot(nx, nz)
    grass = ss(0.95, 0.55, steep + 0.35 * fbm(X * 0.012, Z * 0.012, 5))
    grass = grass * ss(760, 430, Y + 130 * fbm(X * 0.004, Z * 0.004, 4))
    ao = np.clip(0.8 + (Y - gaussian_filter(Y, 5, mode="nearest")) / RR * 14, 0.45, 1)
    col = np.stack([ao, 0 * ao, 0.5 + 0 * ao, grass], -1).reshape(-1, 4)
    nr = np.stack([nx, 0 * nx + 1, nz], -1).reshape(-1, 3)
    border = int(np.searchsorted(R, 1100))
    fern = t.min(1) // m >= border
    for name, k in (("mountains", ~fern), ("distance", fern)):
        q, new = np.unique(t[k], return_inverse=True)
        part = Part("sky_mountain", pos[q], nr[q], new.reshape(-1, 3), None, col[q])
        write(OUT + f"models/sky_{name}.skraw", [part])


def heights():
    a = np.arange(-RAND, RAND + 0.01, 0.5)
    X, Z = np.meshgrid(a, a, indexing="ij")
    Y = height(X, Z)[0].astype("<f4")
    with open(OUT + "sky_valley.hgt", "wb") as f:
        f.write(struct.pack("<4sIff", b"SKHF", len(a), -RAND, 0.5) + Y.tobytes())
    print("heights", Y.shape, Y.min(), Y.max(), flush=True)
