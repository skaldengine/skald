import os
import sys

import numpy as np
from numba import njit
from scipy.ndimage import gaussian_filter, map_coordinates

ART = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ROOT = os.path.dirname(ART)
sys.path.insert(0, ART)
from heights import fbm, ss

N, STEP = 1536, 8.0
HALF = N * STEP / 2
SEE = (-14.0, -92.0, 62.0, 40.0)
SEE_Y = -1.35
HUT = (17.0, 14.0, 9.5)
WAY = np.array([(31, 60), (22, 44), (12, 32), (7.5, 20), (6, 8), (3, -6), (-2, -22), (-6, -38), (-9, -50)], float)


def way_points():
    t = np.linspace(0, len(WAY) - 1.001, 900)
    i = t.astype(int)
    f = (t - i)[:, None]
    p = np.pad(WAY, ((1, 2), (0, 0)), mode="edge")
    a, b, c, d = p[i], p[i + 1], p[i + 2], p[i + 3]
    return 0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f**2 + (3 * b - a - 3 * c + d) * f**3)


ROUTE = way_points()


def way(x, z):
    from scipy.spatial import cKDTree

    q = np.stack([np.ravel(x), np.ravel(z)], 1)
    d, i = cKDTree(ROUTE).query(q)
    t = np.gradient(ROUTE, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    s = (q[:, 0] - ROUTE[i, 0]) * -t[i, 1] + (q[:, 1] - ROUTE[i, 1]) * t[i, 0]
    return d.reshape(np.shape(x)), s.reshape(np.shape(x))


def see(x, z):
    r = np.hypot((x - SEE[0]) / SEE[2], (z - SEE[1]) / SEE[3])
    return r * (1 + 0.24 * fbm(x * 0.018 + 4, z * 0.018, 4)) + 0.02 * fbm(x * 0.16, z * 0.16, 3)


def middle(x, z):
    y = 2.6 * fbm(x * 0.010 + 3, z * 0.010, 4) + 0.7 * fbm(x * 0.035, z * 0.035 + 8, 4)
    y = y + 3.2 * np.exp(-(((x - 6) / 34) ** 2) - ((z - 30) / 30) ** 2)
    y = y + 0.055 * np.clip(np.abs(x) - 60, 0, 400) + 0.012 * np.clip(-z - 120, 0, 400)
    s = see(x, z)
    y = y + (SEE_Y + 0.35 - y) * ss(1.45, 1.02, s)
    return y - 5.0 * ss(1.06, 0.45, s) - 0.5 * ss(1.02, 0.94, s)


@njit(cache=True)
def erosion(h, guard, dx, rounded, k, dt, uplift):
    n = h.shape[0]
    nn = n * n
    hf = h.ravel().copy()
    pf, uf = guard.ravel(), uplift.ravel()
    target = np.empty(nn, np.int64)
    far = np.empty(nn)
    for _ in range(rounded):
        for c in range(nn):
            i, j = c // n, c % n
            target[c], far[c] = c, dx
            if i == 0 or j == 0 or i == n - 1 or j == n - 1:
                continue
            best = 0.0
            for a in range(-1, 2):
                for b in range(-1, 2):
                    if a or b:
                        q = (i + a) * n + j + b
                        w = dx * (1.41421 if a and b else 1.0)
                        g = (hf[c] - hf[q]) / w
                        if g > best:
                            best = g
                            target[c], far[c] = q, w
        sequence = np.argsort(hf)
        area = np.full(nn, dx * dx)
        for m in range(nn - 1, -1, -1):
            c = sequence[m]
            if target[c] != c:
                area[target[c]] += area[c]
        for m in range(nn):
            c = sequence[m]
            if target[c] == c:
                continue
            f = k * dt * area[c] ** 0.45 / far[c] * (1 - pf[c])
            hf[c] = (hf[c] + uf[c] * dt + f * hf[target[c]]) / (1 + f)
    return hf.reshape(n, n)


@njit(cache=True)
def sliding(h, dx, rounded, steep):
    n = h.shape[0]
    for _ in range(rounded):
        d = np.zeros_like(h)
        for i in range(1, n - 1):
            for j in range(1, n - 1):
                for a, b in ((1, 0), (0, 1), (1, 1), (1, -1)):
                    w = dx * (1.41421 if a and b else 1.0)
                    u = h[i, j] - h[i + a, j + b]
                    v = abs(u) - steep * w
                    if v > 0:
                        s = 0.12 * v * (1 if u > 0 else -1)
                        d[i, j] -= s
                        d[i + a, j + b] += s
        h = h + d
    return h


def valleyfloor(Y, X, Z, axis):
    k = ss(330, 90, np.abs(X - axis) + 110 * fbm(X * 0.0023 + 7, Z * 0.0023, 4))
    smooth = gaussian_filter(Y, 9) + 5 * fbm(X * 0.0045, Z * 0.0045 + 3, 5) * ss(350, 700, np.hypot(X, Z))
    return Y + (smooth - Y) * k


def mountains():
    file = os.path.join(ROOT, "cache", "sky_mountains.npy")
    if os.path.exists(file):
        return np.load(file)
    a = (np.arange(N) + 0.5) * STEP - HALF
    X, Z = np.meshgrid(a, a, indexing="ij")
    axis = 260 * np.sin(Z / 1500 + 0.6) * ss(150, 1500, np.abs(Z))
    u = np.abs(X - axis) + 190 * fbm(X * 0.0011, Z * 0.0011 + 5, 4)
    far = 1 + 1.7 * ss(300, 4500, Z)
    hang = ss(130, 2300 * far, u)
    chain = np.clip(0.55 + 0.75 * fbm(X * 0.00042 + 2, Z * 0.00042, 5, 0.5, True), 0.05, 1.4)
    Y = 1500 * hang**0.85 * chain * (1 - 0.62 * ss(700, 4500, Z)) + ss(400, 5500, -Z) * 560
    Y = Y + 160 * fbm(X * 0.0016, Z * 0.0016, 6, 0.55) * ss(100, 700, u)
    Y = Y + 0.02 * u
    inside = ss(520, 300, np.hypot(X, Z * 0.95))
    Y = Y + (middle(X, Z) - Y) * inside
    lift = 0.9 * hang * chain
    Y = erosion(Y, inside, STEP, 46, 0.055, 1.0, lift)
    Y = valleyfloor(sliding(Y, STEP, 24, 1.05), X, Z, axis)
    Y = np.maximum(Y, -20)
    np.save(file, Y.astype(np.float32))
    return Y


FIELD = None


def coarse(x, z):
    global FIELD
    if FIELD is None:
        FIELD = mountains().astype(np.float64)
    return map_coordinates(FIELD, [(x + HALF) / STEP - 0.5, (z + HALF) / STEP - 0.5], order=3, mode="nearest")


def height(x, z):
    r = np.hypot(x, z * 0.95)
    near = ss(470, 270, r)
    y = coarse(x, z) * (1 - near) + middle(x, z) * near
    rock = ss(300, 900, r)
    y = y + rock * (9 * fbm(x * 0.021, z * 0.021, 6, 0.55, True) + 3 * fbm(x * 0.09, z * 0.09, 4))
    y = y + (1 - rock) * (0.16 * fbm(x * 0.16, z * 0.16, 5) + 0.045 * fbm(x * 0.8, z * 0.8, 4))
    s = see(x, z)
    d, side = way(x, z)
    wob = 0.5 * fbm(x * 0.5, z * 0.5, 4)
    square = np.hypot(x - HUT[0], z - HUT[1])
    y = y + (middle(np.array([HUT[0]]), np.array([HUT[1]]))[0] - 0.05 - y) * ss(HUT[2], HUT[2] - 4, square)
    kick = np.maximum(ss(1.9, 0.7, d + wob), 0.8 * ss(7.6, 5.2, square + 2 * wob))
    trail = np.exp(-(((np.abs(side + 0.2 * fbm(x * 0.15, z * 0.15, 3)) - 0.66) / 0.20) ** 2)) * ss(2.2, 1.2, d)
    y = y - 0.10 * kick - 0.085 * trail * (0.65 + 0.7 * fbm(x * 0.35, z * 0.35, 4))
    y = y - 0.11 * kick * ss(0.14, 0.42, fbm(x * 0.42 + 9, z * 0.42, 3))
    y = y + 0.014 * kick * fbm(x * 3, z * 3, 4)
    shore = ss(1.16, 1.02, s)
    earth = np.maximum(kick, shore)
    earth = np.maximum(earth, 0.7 * ss(0.42, 0.66, fbm(x * 0.12 + 30, z * 0.12, 5, 0.55)) * (r < 420))
    return y, earth, trail
