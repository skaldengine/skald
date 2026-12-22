"""Rauschen, Zellen und weiche Übergänge"""

import numpy as np

# ---------------------------------------------------------------- noise
_rs = np.random.RandomState(7)
_P = _rs.permutation(256).astype(np.int32)
_P = np.concatenate([_P, _P, _P])
_G = _rs.normal(size=(256, 3)).astype(np.float32)
_G /= np.linalg.norm(_G, axis=1)[:, None]


def perlin(p):
    """3D gradient noise, p (...,3) -> approx [-1,1]"""
    p = np.asarray(p, np.float32)
    sh = p.shape[:-1]
    p = p.reshape(-1, 3)
    out = np.empty(len(p), np.float32)
    for a in range(0, len(p), 1000000):
        q = p[a : a + 1000000]
        f0 = np.floor(q)
        i = f0.astype(np.int32) & 255
        f = q - f0
        w = f * f * f * (f * (f * 6 - 15) + 10)
        r = 0
        for dx in (0, 1):
            wx = w[:, 0] if dx else 1 - w[:, 0]
            for dy in (0, 1):
                wy = w[:, 1] if dy else 1 - w[:, 1]
                h = _P[_P[(i[:, 0] + dx) & 255] + ((i[:, 1] + dy) & 255)]
                for dz in (0, 1):
                    wz = w[:, 2] if dz else 1 - w[:, 2]
                    g = _G[_P[h + ((i[:, 2] + dz) & 255)]]
                    r = r + wx * wy * wz * (
                        (f[:, 0] - dx) * g[:, 0] + (f[:, 1] - dy) * g[:, 1] + (f[:, 2] - dz) * g[:, 2]
                    )
        out[a : a + 1000000] = r
    return out.reshape(sh) * 1.5


def fbm(p, octaves=5, lac=2.03, gain=0.5, mode=None):
    p = np.asarray(p, np.float32)
    s = 0
    a = 1
    n = 0
    for o in range(octaves):
        v = perlin(p + 17.3 * o)
        if mode == "ridge":
            v = 1 - 2 * np.abs(v)
        elif mode == "billow":
            v = 2 * np.abs(v) - 0.6
        s = s + a * v
        n += a
        a *= gain
        p = p * lac
    return s / n


def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def smin(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


# ---------------------------------------------------------------- cellular noise + natural objects
_J = np.random.RandomState(99).rand(256, 4).astype(np.float32)


def worley(p, jitter=1.0):
    """returns F1, F2, random value of the nearest cell"""
    p = np.asarray(p, np.float32)
    sh = p.shape[:-1]
    p = p.reshape(-1, 3)
    c = np.floor(p)
    f = p - c
    c = c.astype(np.int32)
    F1 = np.full(len(p), 9, np.float32)
    F2 = F1.copy()
    R = np.zeros(len(p), np.float32)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            for dz in (-1, 0, 1):
                h = _P[_P[_P[(c[:, 0] + dx) & 255] + ((c[:, 1] + dy) & 255)] + ((c[:, 2] + dz) & 255)]
                j = _J[h]
                d = np.sqrt(
                    (dx + 0.5 + jitter * (j[:, 0] - 0.5) - f[:, 0]) ** 2
                    + (dy + 0.5 + jitter * (j[:, 1] - 0.5) - f[:, 1]) ** 2
                    + (dz + 0.5 + jitter * (j[:, 2] - 0.5) - f[:, 2]) ** 2
                )
                m = d < F1
                F2 = np.where(m, F1, np.minimum(F2, d))
                R = np.where(m, j[:, 3], R)
                F1 = np.where(m, d, F1)
    return F1.reshape(sh), F2.reshape(sh), R.reshape(sh)
