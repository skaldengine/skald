import os

import numpy as np
from shapes import TARGET
from PIL import Image
from scipy import ndimage as nd

RUBY, COBALT, EMERALD, GOLD = (0.62, 0.012, 0.010), (0.015, 0.060, 0.60), (0.02, 0.36, 0.09), (0.86, 0.43, 0.035)
PURPLE, BRIGHT, SKY, ROSE = (0.26, 0.015, 0.23), (0.80, 0.76, 0.60), (0.12, 0.38, 0.72), (0.74, 0.27, 0.20)


class Picture:
    def __init__(s, w, h, width, height, seed):
        s.w, s.h, s.m, s.my = w, h, width / w, height / h
        y, x = np.mgrid[0:h, 0:w]
        s.x, s.y = (x + 0.5) * s.m - width / 2, (h - y - 0.5) * s.my
        s.id = np.zeros((h, w), np.int64)
        s.colour = np.zeros((h, w, 3), np.float32)
        s.rng = np.random.RandomState(seed)
        s.stroke = np.zeros((h, w), np.float32)

    def piece(s, mask, number, colour):
        number = np.broadcast_to(np.asarray(number), mask.shape)
        s.id[mask] = (number[mask].astype(np.int64) * 7919 + s.rng.randint(1, 1 << 40, dtype=np.int64)) & (
            (1 << 50) - 1
        )
        f = colour(number) if callable(colour) else np.broadcast_to(np.array(colour, np.float32), mask.shape + (3,))
        s.colour[mask] = f[mask]

    def palette(s, colours):
        t = np.array([colours[k] for k in s.rng.randint(0, len(colours), 4096)], np.float32)
        return lambda n: t[(n.astype(np.int64) * 2654435761 >> 7) & 4095]

    def finished(s, name, lead=0.0045):
        k = np.zeros((s.h, s.w), bool)
        k[:, 1:] |= s.id[:, 1:] != s.id[:, :-1]
        k[1:] |= s.id[1:] != s.id[:-1]
        d = nd.distance_transform_edt(~k, sampling=(s.my, s.m))
        _, dense = np.unique(s.id, return_inverse=True)
        je = s.rng.uniform(0.55, 1.25, dense.max() + 1)[dense].reshape(s.id.shape)
        r = lambda g, a: nd.gaussian_filter(s.rng.standard_normal((s.h, s.w)), g, mode="wrap") * g * a
        cloud = r(24, 0.55) + r(7, 0.18)
        train = nd.gaussian_filter1d(nd.gaussian_filter1d(s.rng.standard_normal((s.h, s.w)), 34, 0), 2.2, 1) * 6
        bright = je * np.clip(1 + 0.30 * cloud + 0.10 * train, 0.3, 1.7)
        rand = np.clip((d - lead) / 0.012, 0, 1)
        c = s.colour * (bright * (0.45 + 0.55 * rand))[..., None]
        c = c * (1 - 0.92 * np.clip(s.stroke, 0, 1))[..., None]
        metal = np.clip((lead - d) / (s.m * 1.2) + 0.5, 0, 1)
        blisters = (s.rng.uniform(size=(s.h, s.w)) > 0.99985).astype(np.float32)
        blisters = nd.gaussian_filter(blisters, 1.3) * 9
        high = np.where(d < lead, np.sqrt(np.clip(1 - (d / lead) ** 2, 0, 1)) * 0.0035, 0)
        high = high + (1 - metal) * (0.0016 * cloud + 0.00035 * train + 0.0006 * blisters)
        gy, gx = np.gradient(high, s.my, s.m)
        n = np.stack([-gx, gy, np.ones_like(gx)], -1)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        c = np.where(metal[..., None] > 0.5, 0.06, c).clip(0, 1)
        c = np.where(c < 0.0031308, c * 12.92, 1.055 * c.clip(1e-6) ** (1 / 2.4) - 0.055)
        orm = np.stack([np.ones_like(d), 0.05 + 0.5 * metal + 0.10 * (1 - rand), metal], -1)
        z = os.path.join(TARGET, "textures")
        b8 = lambda a: (a.clip(0, 1) * 255 + 0.5).astype(np.uint8)
        for k2, a in (
            ("base", c),
            ("norm", n * 0.5 + 0.5),
            ("orm", orm),
            ("height", np.repeat(metal[..., None], 3, -1)),
        ):
            Image.fromarray(b8(a)).save(os.path.join(z, f"glass_{name}_{k2}.png"))
        print(name, len(np.unique(dense)), "pieces", flush=True)


def ring(b, cx, cy, radii, parts, colours, turn=0.0):
    x, y = b.x - cx, b.y - cy
    r, a = np.hypot(x, y), np.arctan2(y, x) / (2 * np.pi)
    for k in range(len(radii) - 1):
        m = (r >= radii[k]) & (r < radii[k + 1])
        n = np.floor((a + turn / max(parts[k], 1) + 1) * parts[k]).astype(np.int64) % max(parts[k], 1)
        f = colours[k]
        b.piece(m, n, (lambda n, f=f: np.array(f, np.float32)[n % len(f)]) if isinstance(f[0], tuple) else f)


def blossom(b, cx, cy, r, leaves, inside, outside, core=GOLD):
    x, y = b.x - cx, b.y - cy
    q, a = np.hypot(x, y), np.arctan2(y, x)
    b.piece(q < r, np.floor((a / (2 * np.pi) + 1) * leaves + 0.5).astype(np.int64) % leaves, outside)
    w = np.abs(np.cos(a * leaves / 2))
    m = q < r * (0.34 + 0.58 * w**0.7)
    b.piece(m, np.floor((a / (2 * np.pi) + 1) * leaves + 0.5).astype(np.int64) % leaves, inside)
    b.piece(q < r * 0.30, 0, core)
    vein = np.abs(((a * leaves / (2 * np.pi)) % 1) - 0.0)
    vein = np.minimum(vein, 1 - vein) * q * 2 * np.pi / leaves
    b.stroke = np.maximum(b.stroke, m * (q > r * 0.36) * np.clip(1.6 - vein / 0.0016, 0, 1) * 0.8)


def lancet(name, seed, base, accent):
    W, H = 1.4, 4.2
    b = Picture(1024, 2048, W, H, seed)
    u, v = b.x / 0.115 + b.y / 0.17, -b.x / 0.115 + b.y / 0.17
    i, j = np.floor(u).astype(np.int64), np.floor(v).astype(np.int64)
    b.piece(np.ones_like(b.x, bool), i * 131 + j, b.palette(base))
    m = np.hypot(((u % 1) - 0.5) * 0.115, ((v % 1) - 0.5) * 0.115) < 0.019
    b.piece(m, i * 131 + j + 77777, accent[0])
    upper = H - 1.094
    R = W / 2 * 1.72
    k = np.where(b.y > upper, R - np.hypot(np.abs(b.x) + R - W / 2, b.y - upper), W / 2 - np.abs(b.x))
    k = np.minimum(k, b.y)
    run = np.where(b.y > upper, upper + np.arctan2(b.y - upper, np.abs(b.x) + R - W / 2) * R, b.y)
    run = np.where((b.y < 0.105) & (np.abs(b.x) < W / 2 - 0.105), b.x + 40, run) + (b.x > 0) * 20
    s = np.floor(run / 0.092).astype(np.int64)
    b.piece(k < 0.105, 5, BRIGHT)
    b.piece((k < 0.092) & (k > 0.030), s, lambda n: np.array([accent[1], accent[2]], np.float32)[n % 2])
    b.piece(k < 0.030, 6 + s // 3, accent[3])
    for n, y in enumerate((0.62, 1.36, 2.10, 2.84)):
        ring(
            b,
            0,
            y,
            (0, 0.205, 0.232, 0.292, 0.312),
            (1, 40, 16, 1),
            (base[0], BRIGHT, (accent[1], accent[2], accent[0], accent[2]), BRIGHT),
        )
        blossom(b, 0, y, 0.205, (8, 6, 12, 5)[n], accent[n % 2 + 1], base[(n + 1) % len(base)])
        for x in (-1, 1):
            ring(
                b, x * 0.47, y + 0.37, (0, 0.030, 0.072, 0.086), (1, 6, 1), (accent[0], (accent[2], BRIGHT), accent[3])
            )
    ring(b, 0, 3.46, (0, 0.05, 0.13, 0.15, 0.20), (1, 8, 24, 1), (GOLD, (accent[1], BRIGHT), BRIGHT, accent[2]))
    for y in np.arange(0.99, H, 0.74):
        b.piece(np.abs(b.y - y) < 0.007, 1, (0.02, 0.02, 0.02))
    b.finished(name)


def rose():
    b = Picture(2048, 2048, 3.4, 3.4, 11)
    b.y = b.y - 1.7
    x, y = b.x, b.y
    r, a = np.hypot(x, y), np.arctan2(y, x) / (2 * np.pi) + 1
    b.piece(
        np.ones_like(x, bool),
        np.floor(a * 48).astype(np.int64) + 100 * np.floor(r / 0.13).astype(np.int64),
        b.palette([COBALT, COBALT, SKY, PURPLE]),
    )
    ring(
        b,
        0,
        0,
        (1.36, 1.42, 1.56, 1.60, 1.72),
        (96, 48, 1, 36),
        ((GOLD, BRIGHT), (RUBY, COBALT, EMERALD), BRIGHT, (COBALT, RUBY)),
    )
    for k in range(12):
        w = 2 * np.pi * (k + 0.5) / 12
        c, s = np.cos(w), np.sin(w)
        l, q = x * c + y * s, -x * s + y * c
        t = np.clip((l - 0.36) / 0.72, 0, 1)
        wide = 0.175 * np.sin(np.pi * t**0.8) ** 0.75
        m = (l > 0.36) & (l < 1.08) & (np.abs(q) < wide)
        b.piece(m, np.floor(l / 0.12).astype(np.int64) * 2 + (q > 0), (RUBY if k % 2 else EMERALD))
        b.piece(m & (np.abs(q) < wide * 0.55), np.floor(l / 0.12).astype(np.int64), GOLD if k % 2 else ROSE)
        ring(b, 1.20 * c, 1.20 * s, (0, 0.045, 0.10, 0.125), (1, 6, 1), (BRIGHT, (COBALT, GOLD), RUBY), k * 0.5)
        w = 2 * np.pi * k / 12
        ring(b, 0.98 * np.cos(w), 0.98 * np.sin(w), (0, 0.03, 0.075, 0.09), (1, 5, 1), (GOLD, (PURPLE, SKY), BRIGHT))
    ring(b, 0, 0, (0, 0.24, 0.265, 0.34, 0.365), (1, 24, 24, 1), (COBALT, BRIGHT, (RUBY, GOLD), BRIGHT))
    blossom(b, 0, 0, 0.24, 12, BRIGHT, COBALT, GOLD)
    b.finished("rose", 0.0052)


def every():
    lancet("window0", 3, (COBALT, COBALT, SKY), (GOLD, RUBY, EMERALD, RUBY))
    lancet("window1", 4, (RUBY, RUBY, ROSE, PURPLE), (BRIGHT, COBALT, GOLD, COBALT))
    lancet("window2", 5, (EMERALD, SKY, EMERALD), (GOLD, PURPLE, RUBY, COBALT))
    rose()
