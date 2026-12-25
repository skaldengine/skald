from pathlib import Path

import numpy as np
from PIL import Image


def rgb(text):
    t = text.lstrip("#")
    return np.array([int(t[i : i + 2], 16) / 255 for i in (0, 2, 4)])


def ramp(text):
    return np.array([rgb(c) for c in text.split()])


def grid(w, h):
    y, x = np.mgrid[0:h, 0:w]
    return x + 0.5, y + 0.5


def smooth(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def _corner(ix, iy, seed):
    h = (ix.astype(np.int64) * 374761393 + iy.astype(np.int64) * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / 0xFFFFFF


def noise(x, y, period=0, seed=0):
    ix, iy = np.floor(x), np.floor(y)
    fx, fy = x - ix, y - iy
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)

    def at(dx, dy):
        a, b = ix + dx, iy + dy
        if period:
            a, b = a % period, b % period
        return _corner(a, b, seed)

    top = at(0, 0) * (1 - fx) + at(1, 0) * fx
    low = at(0, 1) * (1 - fx) + at(1, 1) * fx
    return top * (1 - fy) + low * fy


def fbm(x, y, octaves=4, period=0, seed=0):
    out, amp, total = 0, 1.0, 0
    for i in range(octaves):
        out = out + noise(x * 2**i, y * 2**i, period * 2**i, seed + i * 17) * amp
        total += amp
        amp *= 0.5
    return out / total


def cells(x, y, period, seed=0):
    ix, iy = np.floor(x), np.floor(y)
    best = np.full(x.shape, 9.0)
    second = np.full(x.shape, 9.0)
    ident = np.zeros(x.shape)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            a, b = ix + dx, iy + dy
            wa, wb = (a % period, b % period) if period else (a, b)
            px = a + 0.15 + 0.7 * _corner(wa, wb, seed)
            py = b + 0.15 + 0.7 * _corner(wa, wb, seed + 5)
            d = np.hypot(x - px, y - py)
            new = d < best
            second = np.where(new, best, np.minimum(second, d))
            ident = np.where(new, _corner(wa, wb, seed + 9), ident)
            best = np.where(new, d, best)
    return best, second - best, ident


def pick(colors, v):
    i = np.clip((np.asarray(v) * len(colors)).astype(int), 0, len(colors) - 1)
    return colors[i]


def blend(colors, v):
    t = np.clip(np.asarray(v), 0, 1) * (len(colors) - 1)
    i = np.clip(t.astype(int), 0, len(colors) - 2)
    k = (t - i)[..., None]
    return colors[i] * (1 - k) + colors[i + 1] * k


def normals(height, strength=1.0):
    h = np.pad(height, 1, mode="edge")
    dx = (h[1:-1, 2:] - h[1:-1, :-2]) * 0.5 * strength
    dy = (h[2:, 1:-1] - h[:-2, 1:-1]) * 0.5 * strength
    n = np.stack([-dx, dy, np.ones_like(dx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return n * 0.5 + 0.5


def image(color, alpha):
    a = np.clip(np.asarray(alpha, float), 0, 1)
    if a.ndim == 0:
        a = np.full(color.shape[:2], float(a))
    return np.dstack([np.clip(color, 0, 1), a])


def flat_normal(alpha):
    n = np.zeros(alpha.shape + (3,)) + [0.5, 0.5, 1.0]
    return image(n, np.ones(alpha.shape))


def save(path, img):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    data = (np.clip(img, 0, 1) * 255 + 0.5).astype(np.uint8)
    im = Image.fromarray(data, "RGBA")
    im.save(path, optimize=True)


def save_normal(path, img):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    data = np.rint(np.clip(img[..., :3], 0, 1) * 63) * 255 / 63
    Image.fromarray(np.rint(data).astype(np.uint8), "RGB").save(path, optimize=True)


def save_color(path, img):
    data = np.rint(np.clip(img, 0, 1) * 255).astype(np.uint8)
    data[..., :3] = data[..., :3] // 3 * 3
    data[data[..., 3] == 0] = 0
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(data, "RGBA").save(path, optimize=True)


def save_glow(path, img):
    data = np.rint(np.clip(img[..., :3], 0, 1) * 63) * 255 / 63
    Image.fromarray(np.rint(data).astype(np.uint8), "RGB").quantize(96, dither=0).save(path, optimize=True)


def save_ramp(path, colors, v, a, steps=42, clear=6):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    t = np.repeat(np.linspace(0, 1, steps), clear)
    q = np.tile(np.linspace(0, 1, clear), steps)
    index = np.rint(np.clip(v, 0, 1) * (steps - 1)) * clear + np.rint(np.clip(a, 0, 1) * (clear - 1))
    im = Image.fromarray(np.where(a < 0.5 / clear, 0, index).astype(np.uint8), "P")
    im.putpalette((np.clip(blend(colors, t), 0, 1) * 255 + 0.5).astype(np.uint8).tobytes())
    im.save(path, optimize=True, transparency=bytes((q * 255 + 0.5).astype(np.uint8)))


def sheet(frames, columns=None):
    columns = columns or len(frames)
    h, w = frames[0].shape[:2]
    rows = -(-len(frames) // columns)
    out = np.zeros((rows * h, columns * w, 4))
    for i, f in enumerate(frames):
        y, x = i // columns * h, i % columns * w
        out[y : y + h, x : x + w] = f
    return out


def over(low, top):
    a, b = top[..., 3:], low[..., 3:]
    alpha = a + b * (1 - a)
    color = (top[..., :3] * a + low[..., :3] * b * (1 - a)) / np.maximum(alpha, 1e-6)
    return np.dstack([color, alpha])


def art(text, colors):
    rows = [r for r in text.strip("\n").split("\n")]
    w = max(len(r) for r in rows)
    out = np.zeros((len(rows), w, 4))
    for y, r in enumerate(rows):
        for x, c in enumerate(r):
            if c not in ". ":
                out[y, x] = [*rgb(colors[c]), 1]
    return out


def paste(base, part, x, y):
    h, w = part.shape[:2]
    H, W = base.shape[:2]
    x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + w, W), min(y + h, H)
    if x0 < x1 and y0 < y1:
        base[y0:y1, x0:x1] = over(base[y0:y1, x0:x1], part[y0 - y : y1 - y, x0 - x : x1 - x])
    return base


def rim(img, color):
    a = img[..., 3] > 0.5
    p = np.pad(a, 1)
    near = p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    edge = near & ~a
    out = img.copy()
    out[edge] = [*rgb(color), 1]
    return out
