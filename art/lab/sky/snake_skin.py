import os

import numpy as np
from snake_form import EYE_S, EYE_W, JAW, ROOT, area, bell, pose, muzzle, rough, ss
from textures import keep
from textures.keep import picture, srgb

PI = np.pi
B, H = 1024, 4096


def mix(a, b, k):
    return np.asarray(a) + (np.asarray(b) - np.asarray(a)) * k[..., None]


def shelve(name, colour, high, du, dv, roughness, dark):
    os.makedirs(keep.OUT, exist_ok=True)
    gx = np.gradient(high, axis=1) / du
    gy = np.gradient(high, axis=0) / dv
    n = np.stack([-gx, -gy, np.ones_like(gx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    b8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    filled = lambda a: np.broadcast_to(np.asarray(a, np.float32), high.shape)
    p = lambda s: os.path.join(keep.OUT, f"{name}_{s}.png")
    grain = np.random.RandomState(1).uniform(-0.5, 0.5, high.shape + (1,)) / 255
    picture(b8(srgb(colour) + grain), p("base"))
    picture(b8(n * 0.5 + 0.5), p("norm"))
    picture(b8(np.stack([filled(dark), filled(roughness), filled(0)], -1)), p("orm"))
    picture(b8((high - high.min()) / max(np.ptp(high), 1e-6)), p("height"))


def scales(u, v):
    best = np.full(u.shape, -1.0, np.float32)
    who = np.zeros(u.shape, np.float32)
    for k in (0, 1):
        r = np.floor(v) - k
        c = np.floor(u - 0.5 * (r % 2))
        x = u - 0.5 * (r % 2) - c - 0.5
        y = v - r
        inside = (x / 0.56) ** 2 + (np.maximum(y - 0.7, 0) / 0.95) ** 2
        z = np.where(inside < 1, 0.25 + 0.5 * y * (1 - 0.45 * inside), -1)
        new = z > best
        best = np.where(new, z, best)
        who = np.where(new, np.sin(c * 12.9898 + r * 78.233) * 43758.5453 % 1.0, who)
    return best.clip(0, 1), who


def skin():
    t = (np.arange(H) + 0.5) / H
    w = ((np.arange(B) + 0.5) / B - 0.5) * 2 * PI
    s = pose(t)
    S, W = np.meshgrid(s, w, indexing="ij")
    P = area(S, W)
    a = np.abs(W)
    about = np.linalg.norm(np.roll(P, -1, 1) - P, axis=-1).sum(1)
    du, dv = np.broadcast_to((about / B)[:, None], S.shape).clip(2e-4), np.gradient(s)[:, None]
    n1 = rough(P * 0.55, 5, 3)
    n2 = rough(P * 3.2, 4, 5)
    belly = ss(-0.20, 0.26, a - np.radians(106) + 0.22 * n1 + 0.10 * np.sin(S * 1.7 + 2 * n1))
    wheel = about / (2 * PI)
    row = np.cumsum(np.gradient(s) / (0.105 * wheel + 0.004))[:, None]
    sch, chance = scales(np.broadcast_to((W / (2 * PI) + 0.5) * 60, S.shape), np.broadcast_to(row, S.shape))
    stark = ss(0.8, 3.4, S) * (1 - 0.92 * belly) + 0.12
    band = np.cumsum(np.gradient(s) / (0.22 * wheel + 0.02))[:, None]
    band = np.abs((band + 0.12 * (a - PI) ** 2) % 1 - 0.5) * 2
    shield = belly * ss(2.6, 4.2, S)
    opened = ss(JAW + 0.1, JAW - 0.4, S) * ss(0, 0.12, S)
    slit = opened * bell(a, muzzle(S), 0.035)
    h = 0.030 * stark * sch * np.minimum(1, wheel[:, None]) - 0.018 * shield * ss(0.80, 1.0, band) + 0.004 * n2
    c = mix((0.018, 0.045, 0.070), (0.050, 0.120, 0.150), ss(-0.5, 0.6, n1 + 0.5 * n2))
    c = mix(c, (0.010, 0.022, 0.040), 0.7 * bell(a, 0, 0.42))
    c = c * (0.72 + 0.5 * chance * ss(1, 4, S) + 0.25 * ss(0.2, 0.9, sch) * stark)[..., None]
    side = ss(0.5, 1.0, a) * (1 - belly)
    across = ss(0.30, 0.75, np.sin(S * 3.1 + 1.6 * n1 + 0.5 * np.sin(a * 5))) * ss(3.5, 6, S)
    c = mix(c, (0.085, 0.215, 0.235), 0.55 * side * across)
    bright = mix((0.46, 0.43, 0.36), (0.66, 0.62, 0.54), ss(-0.4, 0.5, n2 + n1))
    bright = bright * (1 - 0.38 * shield * ss(0.72, 1.0, band))[..., None]
    c = mix(c, bright, belly)
    patch = np.zeros(S.shape, np.float32)
    r = np.random.RandomState(12)
    for i, z in enumerate(np.arange(0.9, 41.5, 0.62)):
        for k in range(-4, 5):
            wo = k * 0.36 + (0.18 if i % 2 else 0) + r.normal(0, 0.05)
            z1 = z + r.normal(0, 0.10)
            gr = 0.085 * r.uniform(0.55, 1.35) * (0.45 + 0.55 * ss(1, 8, z)) * (0.4 + 0.6 * ss(42, 25, z))
            if abs(wo) > 1.65 or abs(abs(wo) - EYE_W) < 0.2 and abs(z1 - EYE_S) < 0.5:
                continue
            q = slice(*np.searchsorted(s, [z1 - 4 * gr, z1 + 4 * gr]))
            d = np.hypot((W[q] - wo) * wheel[q, None], (S[q] - z1) * (1 + 0.5 * ss(3, 0.5, z)))
            patch[q] = np.maximum(patch[q], ss(1.25, 0.75, d / gr))
    patch = patch * (1 - belly)
    c = mix(c, (0.62, 0.60, 0.44), 0.88 * patch)
    c = mix(c, (0.30, 0.24, 0.20), 0.6 * opened * bell(a, muzzle(S) - 0.09, 0.05))
    c = mix(c, (0.030, 0.008, 0.010), np.clip(1.3 * slit, 0, 1))
    ring = np.hypot((a - EYE_W) * wheel[:, None], S - EYE_S)
    c = mix(c, (0.012, 0.014, 0.018), ss(0.30, 0.20, ring))
    c = mix(c, (0.60, 0.42, 0.15), 0.7 * bell(ring, 0.33, 0.035))
    gill = np.zeros_like(h)
    for k in range(4):
        gill += bell(S, 3.55 + 0.34 * k + 0.25 * (a - 1.5) ** 2, 0.045) * ss(0.95, 1.15, a) * ss(2.15, 1.9, a)
    c = mix(c, (0.16, 0.035, 0.030), 0.8 * gill.clip(0, 1))
    dark = 1 - 0.45 * stark * (1 - ss(0.1, 0.45, sch)) - 0.35 * shield * ss(0.8, 1, band) - 0.7 * slit
    smooth = 0.34 + 0.16 * belly + 0.10 * n2 + 0.10 * (1 - sch) * stark
    shelve("sky_snake", c, h, du, dv, smooth.clip(0.2, 0.8), np.clip(dark - 0.5 * gill, 0.15, 1))


def fin():
    n, je = 2048, 8
    u, v = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n)
    circle = lambda f, g: np.stack([np.cos(2 * PI * v) * f, np.sin(2 * PI * v) * f, u * g], -1)
    n1, n2 = rough(circle(1.2, 6), 5, 9), rough(circle(9, 5), 4, 4)
    q = (v * je + 0.05 * n1) % 1
    fork = 0.20 * ss(0.35, 1.0, u)
    down = np.minimum(q, 1 - q)
    beam = np.maximum(bell(down, fork, 0.050), bell(down, 0, 0.055) * ss(0.5, 0.3, u))
    joint = 0.5 + 0.5 * np.sin(u * 190 + 3 * n1)
    vein = ss(0.55, 0.95, 1 - np.abs(n2) * 3.2) * (1 - beam)
    c = mix((0.020, 0.060, 0.085), (0.46, 0.125, 0.045), ss(0.05, 0.62, u + 0.10 * n1))
    c = mix(c, (0.78, 0.42, 0.14), 0.85 * ss(0.62, 0.98, u + 0.06 * n1))
    c = mix(c, (0.90, 0.80, 0.58), 0.8 * ss(0.965, 0.99, u))
    c = mix(c, c * 0.35 + np.array([0.01, 0.012, 0.016]), beam * (0.75 + 0.25 * joint))
    c = mix(c, c * 0.62, 0.6 * vein)
    h = 0.020 * beam * (1 - 0.6 * u) * (0.8 + 0.2 * joint) + 0.003 * vein + 0.002 * n2
    shelve("sky_fin", c, h, 5.0 / n, 2.4 / n, 0.40 + 0.12 * (1 - beam) + 0.05 * n2, 1 - 0.25 * beam)


def eye():
    n = 512
    x, y = np.meshgrid((np.arange(n) + 0.5) / n * 2 - 1, (np.arange(n) + 0.5) / n * 2 - 1)
    r, w = np.hypot(x, y), np.arctan2(y, x)
    fibre = rough(np.stack([np.cos(w) * 7, np.sin(w) * 7, r * 2.5], -1), 5, 2)
    c = mix((0.95, 0.60, 0.10), (0.42, 0.13, 0.02), ss(0.12, 0.46, r + 0.16 * fibre))
    c = mix(c, (0.02, 0.02, 0.025), ss(0.42, 0.47, r))
    c = mix(c, (0.004, 0.004, 0.005), ss(0.085, 0.060, np.abs(x) + 0.35 * y * y))
    shelve("sky_eye", c, 0.002 * fibre, 0.3 / n, 0.3 / n, np.full_like(r, 0.06), np.ones_like(r))


if __name__ == "__main__":
    keep.OUT = f"{ROOT}/tests/lab/textures"
    for f in (skin, fin, eye):
        f()
        print(f.__name__, flush=True)
