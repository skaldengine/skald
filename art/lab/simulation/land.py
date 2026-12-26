import os, struct
import numpy as np
from form import P, TARGET, fbm, noised
from skraw import Part, write

RAND = 900
STEP = 3.0
DISTANCE, COARSE = 7200, 60.0
WIDE = 21.0


def river(x):
    return 205 + 46 * np.sin(x / 212 + 0.4) + 15 * np.sin(x / 87)


def height(x, z):
    d = np.abs(z - river(x)) * 0.94
    b = WIDE + 3 * noised(x / 40, z / 40, 5)
    r = np.hypot(x * 0.92, (z - 20) * 1.02)
    land = 2.1 + 0.012 * np.maximum(d - 60, 0) + 0.5 * fbm(x / 90, z / 90, 3, 1) * np.clip(d / 80, 0, 1)
    hill = (
        np.clip((r - 560) / 900, 0, 1) ** 1.5 * (150 + 90 * fbm(x / 640, z / 640, 4, 2)) * np.clip((d - 90) / 380, 0, 1)
    )
    mountain = np.clip((r - 2300) / 4200, 0, 1) ** 1.3 * (420 + 380 * fbm(x / 1500, z / 1500, 5, 3))
    shore = np.clip((d - b) / 11, 0, 1)
    shore = shore * shore * (3 - 2 * shore)
    deep = -3.2 + 0.4 * noised(x / 15, z / 15, 9)
    return deep + (land + np.maximum(hill, 0) + np.maximum(mountain, 0) - deep) * shore


def mesh(mat, x, z, colour, hole=None):
    X, Z = np.meshgrid(x, z)
    Y = height(X, Z)
    dx, dz = np.gradient(Y, x, axis=1), np.gradient(Y, z, axis=0)
    n = np.stack([-dx, np.ones_like(Y), -dz], -1)
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    k = len(x)
    i = np.arange(k * len(z)).reshape(len(z), k)
    a, b, c, d = i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]
    t = np.stack([a, c, b, a, d, c], -1).reshape(-1, 6)
    if hole:
        m = (np.abs((X[:-1, :-1] + X[1:, 1:]) / 2) < hole) & (np.abs((Z[:-1, :-1] + Z[1:, 1:]) / 2) < hole)
        t = t[~m.reshape(-1)]
        inside = (np.abs(X) <= hole + 1) & (np.abs(Z) <= hole + 1)
        Y = np.where(inside, Y - 4, Y)
    return Part(mat, np.stack([X, Y, Z], -1).reshape(-1, 3), n.reshape(-1, 3), t.reshape(-1, 3), col=colour(X, Z, Y, n))


def ground(X, Z, Y, n):
    c = np.zeros((*X.shape, 4))
    c[..., 0] = 1
    c[..., 1] = np.clip((1.5 - Y) / 1.0 + 0.35 * noised(X / 7, Z / 7, 4), 0, 1)
    c[..., 2] = np.clip(0.25 + 0.5 * fbm(X / 50, Z / 50, 3, 6), 0, 1) * (Y > 1.5)
    return c.reshape(-1, 4)


def fields(X, Z, Y, n):
    rng = np.random.default_rng(8)
    q = rng.uniform(-DISTANCE, DISTANCE, (1400, 2))
    from scipy.spatial import cKDTree

    w = np.stack([X + 130 * noised(X / 300, Z / 300, 1), Z + 130 * noised(X / 300, Z / 300, 2)], -1).reshape(-1, 2)
    i = cKDTree(q).query(w)[1]
    bright = rng.random(len(q))[i]
    forest = np.clip((Y.reshape(-1) - 60) / 30 + 0.9 * fbm(X / 420, Z / 420, 3, 7).reshape(-1), 0, 1)
    c = np.zeros((X.size, 4))
    c[:, 0] = 1 - 0.35 * forest
    c[:, 2] = bright * (1 - forest) + 0.25 * forest
    c[:, 3] = np.where(bright > 0.45, 1, 0) * (1 - forest)
    return c


if __name__ == "__main__":
    x = np.arange(-RAND, RAND + STEP / 2, STEP)
    write(os.path.join(TARGET, "models", P + "land.skraw"), [mesh(P + "land", x, x, ground)])
    X, Z = np.meshgrid(x, x)
    with open(os.path.join(TARGET, P + "land.hgt"), "wb") as f:
        f.write(struct.pack("<4sIff", b"SKHF", len(x), -RAND, STEP) + height(X, Z).T.astype("<f4").tobytes())
    x = np.arange(-DISTANCE, DISTANCE + 1, COARSE)
    write(os.path.join(TARGET, "models", P + "distance.skraw"), [mesh(P + "distance", x, x, fields, RAND)])
