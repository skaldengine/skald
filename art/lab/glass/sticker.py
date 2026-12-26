import os

import numpy as np
from shapes import TARGET
from PIL import Image
from scipy import ndimage as nd

N = 512


class Form:
    def __init__(s, seed, n=N):
        s.n, s.rng = n, np.random.RandomState(seed)
        y, x = np.mgrid[0:n, 0:n]
        s.x, s.y = (x + 0.5) / n * 2 - 1, 1 - (y + 0.5) / n * 2
        s.r, s.a = np.hypot(s.x, s.y), np.arctan2(s.y, s.x)

    def rough(s, g):
        a = nd.gaussian_filter(s.rng.standard_normal((s.n, s.n)), g * s.n, mode="wrap")
        return a / a.std()

    def fbm(s, g, stages=4):
        return sum(s.rough(g / 2**k) * 0.55**k for k in range(stages)) / 1.4

    def down(s, d, width=0.01):
        return np.clip(0.5 - d / width, 0, 1)

    def rand(s):
        return np.clip((1 - np.maximum(abs(s.x), abs(s.y))) / 0.06, 0, 1)


def drops(s, thickness):
    return sum(np.exp(-((s.x - x) ** 2 + (s.y - y) ** 2) / (2 * (r * 0.62) ** 2)) for x, y, r in thickness)


def blood(k):
    s = Form(100 + k)
    u = s.rng.uniform
    d = [(u(-0.12, 0.12), u(-0.12, 0.12), u(0.14, 0.26)) for _ in range(5)]
    main = u(-np.pi, np.pi)
    f = drops(s, d)
    for _ in range(170):
        w = main + s.rng.normal(0, 0.55 if k % 2 else 2.0)
        l = abs(s.rng.normal(0.18, 0.30)) + 0.2
        if l > 0.92:
            continue
        g = u(0.008, 0.05) * (1.15 - l)
        x, y = l * np.cos(w), l * np.sin(w)
        long = 1 + 3.5 * l * u(0.2, 1)
        q, p = (s.x - x) * np.cos(w) + (s.y - y) * np.sin(w), -(s.x - x) * np.sin(w) + (s.y - y) * np.cos(w)
        f += np.exp(-((q / long) ** 2 + p**2) / (2 * g**2)) * 1.1
    f += 0.05 * s.fbm(0.05)
    a = np.clip((f - 0.42) / 0.05, 0, 1) * s.rand()
    deep = np.clip((f - 0.42) / 0.9, 0, 1)
    high = np.sqrt(np.clip((f - 0.40) * 1.6, 0, 1)) * 0.02
    dry = np.clip(0.5 + 0.5 * s.fbm(0.06), 0, 1)
    c = np.array([0.17, 0.006, 0.004]) * (1 - 0.72 * deep[..., None]) * (0.75 + 0.5 * dry[..., None])
    rough = 0.16 + 0.22 * (1 - deep) + 0.12 * dry
    return c, a, high, rough, 0 * a, np.ones_like(a)


def moss(k):
    s = Form(200 + k)
    f = 0.66 - s.r ** 1.5 + 0.27 * s.fbm(0.10) + 0.10 * s.rough(0.012)
    a = np.clip(f / 0.16, 0, 1) * s.rand()
    padding = np.clip(0.5 + 0.4 * s.fbm(0.035), 0, 1)
    blade = s.rough(0.0032)
    high = np.clip(f, 0, 0.5) ** 0.5 * 0.035 + padding * 0.02 + blade * 0.0035
    t = np.clip(0.45 + 0.35 * s.fbm(0.07) + 0.16 * blade, 0, 1)[..., None]
    c = np.array([0.018, 0.032, 0.006]) * (1 - t) + np.array([0.115, 0.155, 0.022]) * t
    c *= (0.45 + 0.75 * padding)[..., None]
    a *= np.clip(0.62 + 0.75 * padding + 0.10 * blade, 0, 1)
    return c, a, high, 0.88 + 0 * a, 0 * a, 0.45 + 0.55 * padding


def cracks(k):
    s = Form(300 + k)
    picture = np.zeros((s.n, s.n), np.float32)
    boughs = [(0.0, 0.0, s.rng.uniform(-0.2, 0.2) + i * 2 * np.pi / 7, 1.0) for i in range(7)]
    while boughs:
        x, y, w, b = boughs.pop()
        while b > 0.12 and max(abs(x), abs(y)) < 0.94:
            w += s.rng.normal(0, 0.13) + (s.rng.uniform(-0.7, 0.7) if s.rng.uniform() < 0.05 else 0)
            x, y, b = x + 0.008 * np.cos(w), y + 0.008 * np.sin(w), b * 0.9905
            i, j = int((1 - y) / 2 * s.n), int((x + 1) / 2 * s.n)
            picture[i, j] = max(picture[i, j], b)
            if s.rng.uniform() < 0.017:
                boughs.append((x, y, w + s.rng.choice([-1, 1]) * s.rng.uniform(0.4, 1.1), b * 0.72))
    d, (iy, ix) = nd.distance_transform_edt(picture == 0, return_indices=True)
    wide = picture[iy, ix] * 5.5 * (1 + 0.35 * s.rough(0.01))
    core = np.clip(wide * 0.5 - d + 0.5, 0, 1)
    chunk = np.clip(1 - s.r / 0.22 + 0.35 * s.fbm(0.05), 0, 1)
    yard = np.exp(-d / (3 + 9 * picture[iy, ix]))
    a = np.clip(core + chunk * 1.6 + 0.35 * yard, 0, 1) * s.rand()
    high = -core * 0.02 - np.clip(chunk, 0, 1) * 0.03 * (1 + 0.4 * s.rough(0.012))
    c = np.array([0.030, 0.027, 0.024]) * (1 - 0.7 * core[..., None]) + 0.05 * chunk[..., None] * (
        1 - core[..., None]
    )
    return c, a, high, 0.9 + 0 * a, np.clip(core * 1.5, 0, 1), 1 - 0.8 * core - 0.3 * chunk


def puddle(k):
    s = Form(400 + k)
    f = 0.66 - s.r + 0.26 * s.fbm(0.16, 3)
    a = np.clip(f / 0.10, 0, 1) * s.rand()
    return np.zeros((s.n, s.n, 3)) + 0.03, a, 0 * a, 0.05 + 0 * a, 0 * a, 1 + 0 * a


def ban(_):
    s = Form(500, 1024)
    e = 0.004
    line = lambda d, b: s.down(abs(d) - b, 2 * e)
    f = line(s.r - 0.93, 0.008) + line(s.r - 0.74, 0.006) + line(s.r - 0.70, 0.003) + line(s.r - 0.30, 0.006)

    def corner(n, sprung, r, turn, b):
        p = [(r * np.cos(turn + 2 * np.pi * i / n), r * np.sin(turn + 2 * np.pi * i / n)) for i in range(n)]
        return sum(track(p[i], p[(i + sprung) % n], b) for i in range(n))

    def track(p, q, b):
        px, py = s.x - p[0], s.y - p[1]
        dx, dy = q[0] - p[0], q[1] - p[1]
        t = np.clip((px * dx + py * dy) / (dx * dx + dy * dy), 0, 1)
        return line(np.hypot(px - t * dx, py - t * dy), b)

    f = f + corner(7, 3, 0.70, np.pi / 2, 0.0035) + corner(7, 1, 0.30, -np.pi / 2, 0.003)
    for i in range(21):
        w = 2 * np.pi * (i + 0.5) / 21
        o, v = np.array([np.cos(w), np.sin(w)]), np.array([-np.sin(w), np.cos(w)])
        pt = lambda u, h: tuple(o * (0.835 + 0.062 * h) + v * 0.045 * u)
        grid = [pt(u, h) for u in (-1, 0, 1) for h in (-1, 0, 1)]
        f = f + track(pt(0, -1), pt(0, 1), 0.0045)
        for _ in range(3):
            p, q = s.rng.choice(9, 2, replace=False)
            f = f + track(grid[p], grid[q], 0.004)
    f = np.clip(f, 0, 1)
    erode = np.clip(1.5 + 0.7 * s.fbm(0.03) + 0.35 * s.rough(0.004), 0, 1)
    f *= erode
    russ = np.clip(nd.gaussian_filter(f, 9) * 1.4, 0, 1) * np.clip(0.8 + 0.3 * s.fbm(0.05), 0, 1)
    a = np.clip(f + 0.55 * russ, 0, 1) * s.rand()
    c = np.zeros((s.n, s.n, 3)) + np.array([0.012, 0.010, 0.010])
    return c, a, -f * 0.006, 0.85 - 0.3 * f, f, 1 - 0.5 * f


def leaf(name, form, number=2):
    parts = [form(k) for k in range(number * number)]
    n = len(parts[0][1])
    leg = lambda i: np.vstack([np.hstack([parts[z * number + k][i] for k in range(number)]) for z in range(number)])
    c, a, high, rough, glut, ao = (leg(i) for i in range(6))
    gy, gx = np.gradient(high * n / 2)
    m = np.stack([-gx, gy, np.ones_like(gx)], -1)
    m /= np.linalg.norm(m, axis=-1, keepdims=True)
    c = np.clip(c, 0, 1)
    c = np.where(c < 0.0031308, c * 12.92, 1.055 * c.clip(1e-6) ** (1 / 2.4) - 0.055)
    b8 = lambda v: (np.clip(v, 0, 1) * 255 + 0.5).astype(np.uint8)
    grey = lambda v: np.repeat(b8(v)[..., None], 3, -1)
    pictures = dict(
        base=b8(c), norm=b8(m * 0.5 + 0.5), orm=b8(np.stack([ao, rough, 0 * a], -1)), alpha=grey(a), mask=grey(glut)
    )
    pictures["height"] = pictures["alpha"]
    for k, v in pictures.items():
        Image.fromarray(v).save(os.path.join(TARGET, "textures", f"glass_{name}_{k}.png"))
    print("glass_" + name, v.shape, flush=True)


def every():
    leaf("blood", blood)
    leaf("moss", moss)
    leaf("cracks", cracks)
    leaf("puddle", puddle)
    leaf("ban", ban, 1)
