import os
import numpy as np
from PIL import Image

N = 1024


def noises(rng, since, till, slope=1.0, stretch=1.0):
    f = np.fft.fftfreq(N) * N
    k = np.hypot(f[:, None], f[None] * stretch)
    a = np.where((k >= since) & (k <= till), k.clip(1) ** -slope, 0)
    w = np.fft.ifft2(a * np.exp(2j * np.pi * rng.uniform(size=(N, N)))).real
    return w / np.abs(w).std() / 3


def normal(h, stark):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * stark
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * stark
    n = np.stack([-dx, dy, np.ones_like(h)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True) * 0.5 + 0.5


def mix(a, b, k):
    return np.array(a) * (1 - k[..., None]) + np.array(b) * k[..., None]


def stage(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def backup(target, name, colour, h, rough, metal, ao, stark):
    p = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    p(colour).save(os.path.join(target, f"{name}_base.png"))
    p(normal(h, stark)).save(os.path.join(target, f"{name}_norm.png"))
    p(np.stack([ao, rough, metal], -1)).save(os.path.join(target, f"{name}_orm.png"))
    p((h - h.min()) / np.ptp(h)).save(os.path.join(target, f"{name}_height.png"))


def metal(target):
    rng = np.random.default_rng(11)
    big, medium, fine = noises(rng, 1, 9), noises(rng, 6, 60), noises(rng, 60, 400, 0.6)
    polish = noises(rng, 40, 500, 0.4, 0.08)
    scratches = stage(noises(rng, 30, 300, 0.7, 0.05), 0.62, 0.85)
    alt = stage(big * 0.7 + medium * 0.5, 0.02, 0.55)
    patches = stage(medium * 0.7 + fine * 0.45 + big * 0.3, 0.48, 0.72)
    f = mix([0.93, 0.74, 0.40], [0.66, 0.44, 0.21], alt)
    f = mix(f, [0.30, 0.36, 0.28], patches * 0.7) * (1 + 0.05 * fine)[..., None]
    f = mix(f, [0.98, 0.84, 0.55], scratches * 0.5)
    rough = 0.20 + 0.20 * alt + 0.38 * patches + 0.05 * polish + 0.10 * scratches
    h = 0.10 * polish + 0.2 * medium - 0.5 * patches - 0.4 * scratches + 0.1 * fine
    backup(target, "settings_metal", f, h, rough, 1 - 0.75 * patches, 1 - 0.25 * patches, 1.1)


def lime(target):
    rng = np.random.default_rng(12)
    big, medium, fine = noises(rng, 1, 8), noises(rng, 6, 50), noises(rng, 60, 420, 0.5)
    pores = stage(noises(rng, 24, 160, 0.8), 0.42, 0.72)
    veins = 1 - stage(np.abs(noises(rng, 1, 14, 1.6)), 0.0, 0.05)
    f = mix([0.66, 0.60, 0.51], [0.50, 0.45, 0.39], stage(big + 0.4 * medium, -0.5, 0.6))
    f = mix(f, [0.74, 0.70, 0.62], veins * 0.35) * (1 + 0.07 * fine + 0.06 * medium)[..., None]
    f *= (1 - 0.45 * pores)[..., None]
    h = 0.5 * medium + 0.18 * fine - 1.1 * pores + 0.2 * big
    backup(target, "settings_lime", f, h, 0.74 + 0.10 * medium + 0.1 * pores, 0 * h, 1 - 0.5 * pores, 1.3)


def every(target):
    os.makedirs(target, exist_ok=True)
    metal(target)
    lime(target)
