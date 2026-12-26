import os, struct, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)) + "/../..")
import numba
import numpy as np
from scipy.ndimage import gaussian_filter, zoom

from noises import noise
from skraw import Part, write

GAME, HALF, N = "tests/lab/", 1024.0, 2049
F = np.float32


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def brook(z):
    return 46 * np.sin(z / 171.0) + 21 * np.sin(z / 67.0 + 1.3) + 5 * np.sin(z / 23.0)


def rough(X, Z, f, o, seed, g=0.5):
    p = np.stack([X, np.full_like(X, 3.7), Z], -1).reshape(-1, 3)
    return noise(p, f, o, g, seed).reshape(X.shape)


def ridge(X, Z, f, o, seed):
    s, a, t = 0, 1.0, 0
    for k in range(o):
        c, d = np.cos(0.6 + 2.4 * k), np.sin(0.6 + 2.4 * k)
        s = s + a * (1 - np.abs(rough(X * c - Z * d, X * d + Z * c, f * 2.03**k, 1, seed + k)) * 2.2)
        t += a
        a *= 0.5
    return s / t


@numba.njit(fastmath=True)
def regen(h, drops, life, sowing):
    np.random.seed(sowing)
    n = h.shape[0]
    for _ in range(drops):
        x, y = np.random.random() * (n - 4) + 1, np.random.random() * (n - 4) + 1
        dx, dy, v, w, last = 0.0, 0.0, 1.0, 1.0, 0.0
        for _ in range(life):
            i, j = int(x), int(y)
            u, t = x - i, y - j
            a, b, c, d = h[i, j], h[i + 1, j], h[i, j + 1], h[i + 1, j + 1]
            gx, gy = (b - a) * (1 - t) + (d - c) * t, (c - a) * (1 - u) + (d - b) * u
            dx, dy = dx * 0.12 - gx * 0.88, dy * 0.12 - gy * 0.88
            l = np.sqrt(dx * dx + dy * dy)
            if l < 1e-6:
                break
            dx, dy = dx / l, dy / l
            here = a * (1 - u) * (1 - t) + b * u * (1 - t) + c * (1 - u) * t + d * u * t
            x, y = x + dx, y + dy
            if x < 1 or y < 1 or x >= n - 3 or y >= n - 3:
                break
            k, m = int(x), int(y)
            p, q = x - k, y - m
            there = h[k, m] * (1 - p) * (1 - q) + h[k + 1, m] * p * (1 - q) + h[k, m + 1] * (1 - p) * q
            fall = there + h[k + 1, m + 1] * p * q - here
            can = min(max(-fall, 0.02) * v * w * 5.0, 4.0)
            if last > can or fall > 0:
                lay = min(last, fall, 0.2) if fall > 0 else min((last - can) * 0.25, 0.2)
                last -= lay
                h[i, j] += lay * (1 - u) * (1 - t)
                h[i + 1, j] += lay * u * (1 - t)
                h[i, j + 1] += lay * (1 - u) * t
                h[i + 1, j + 1] += lay * u * t
            else:
                take = min((can - last) * 0.3, -fall, 0.2)
                last += take
                for r in range(-2, 3):
                    for s in range(-2, 3):
                        g = max(0.0, 2.6 - np.sqrt(r * r + s * s)) / 26.65
                        e, f = min(max(i + r, 0), n - 1), min(max(j + s, 0), n - 1)
                        h[e, f] -= take * g
            v = min(np.sqrt(max(v * v - fall * 4.0, 0.01)), 5.0)
            w *= 0.985
    return h


def heights():
    n = N // 2 + 1
    a = np.linspace(-HALF, HALF, n)
    X, Z = np.meshgrid(a, a, indexing="ij")
    U, V = 0.8 * X - 0.6 * Z, 0.6 * X + 0.8 * Z
    wx, wz = X + 130 * rough(U, V, 1 / 300, 4, 5), Z + 130 * rough(U, V, 1 / 300, 4, 9)
    near = ss(40, 200, np.abs(X - brook(Z)))
    d = np.abs(X + (wx - X) * near - brook(Z))
    hang = ss(70, 620, d) * 300 + ss(500, 1000, d) * 150
    closing = ss(560, 1000, -wz) * 330 + ss(700, 1020, wz) * 200
    h = np.maximum(hang, closing) + 0.35 * np.minimum(hang, closing)
    rock = ss(60, 330, np.maximum(d, (np.abs(wz) - 430) * 1.2))
    h += rock * (150 * ridge(wx, wz, 1 / 330, 6, 21) - 40) + 5 * rough(X, Z, 1 / 90, 4, 40) * (0.3 + rock)
    h = regen(h.astype(np.float64), 2_500_000, 130, 4)
    h = gaussian_filter(h, 0.6)
    h = zoom(h, N / n, order=3, mode="nearest")[:N, :N]
    a = np.linspace(-HALF, HALF, N)
    X, Z = np.meshgrid(a, a, indexing="ij")
    steep = np.hypot(*np.gradient(h))
    h += rough(X, Z, 1 / 14, 4, 60) * (0.45 + 2.6 * ss(0.5, 1.2, steep)) + 0.12 * rough(X, Z, 1 / 3.2, 2, 61)
    d = np.abs(X - brook(Z)) + 1.6 * rough(X, Z, 1 / 9, 3, 70)
    h -= 1.7 * ss(8.5, 3.0, d) + 0.8 * ss(22, 6, d)
    return X, Z, h - h[N // 2 + int(brook(0.0)), N // 2], d


def ground(X, Z, h, d):
    gx, gz = np.gradient(h)
    nrm = np.stack([-gx, np.ones_like(h), -gz], -1).reshape(-1, 3)
    bright = np.clip(1 + (h - gaussian_filter(h, 5)) * 0.35, 0.45, 1)
    gravel = ss(7.2, 4.6, d + 1.5 * rough(X, Z, 1 / 2.6, 3, 80))
    gravel = np.maximum(gravel, ss(0.30, 0.42, rough(X, Z, 1 / 38, 4, 83)) * 0.9)
    moss = np.clip(ss(-0.12, 0.25, rough(X, Z, 1 / 21, 4, 90)) * (1 - gravel), 0, 1)
    colour = np.stack([bright, gravel, moss, np.zeros_like(h)], -1).reshape(-1, 4)
    i = np.arange(N * N, dtype=np.uint32).reshape(N, N)
    a, b, c, e = i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]
    q = np.abs(h[:-1, :-1] - h[1:, 1:]) < np.abs(h[:-1, 1:] - h[1:, :-1])
    one = np.where(q[..., None], np.stack([a, b, c], -1), np.stack([a, b, e], -1))
    two = np.where(q[..., None], np.stack([a, c, e], -1), np.stack([b, c, e], -1))
    tris = np.concatenate([one.reshape(-1, 3), two.reshape(-1, 3)])
    place = np.stack([X, h, Z], -1).reshape(-1, 3)
    write(GAME + "models/geometry_valley.skraw", [Part("geometry_ground", place, nrm, tris, None, colour)])


if __name__ == "__main__":
    X, Z, h, d = heights()
    print("heights", h.min(), h.max(), flush=True)
    assert -200 < h.min() and h.max() < 1200, "The erosion got out of hand"
    ground(X, Z, h, d)
    head = struct.pack("<4sIff", b"SKHF", N, -HALF, 2 * HALF / (N - 1))
    with open(GAME + "geometry.hgt.tmp", "wb") as f:
        f.write(head + h.astype("<f4").tobytes())
    os.replace(GAME + "geometry.hgt.tmp", GAME + "geometry.hgt")
    if len(sys.argv) > 1:
        from PIL import Image

        gx, gz = np.gradient(h)
        l = np.clip((0.5 - 0.6 * gx + 0.3 * gz) / np.sqrt(1 + gx * gx + gz * gz), 0, 1)
        Image.fromarray((l.T[::2, ::2] * 255).astype(np.uint8)).save(sys.argv[1])
