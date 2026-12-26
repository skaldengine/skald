import os

import numpy as np
from PIL import Image

import human  # noqa: F401
from places import ROOT
import skraw

N = 256
MIDDLE = (np.arange(N) + 0.5) / N * 2 - 1
X, Y = np.meshgrid(MIDDLE, MIDDLE)
WHEEL, ANGLE = np.sqrt(X * X + Y * Y), np.arctan2(Y, X)


def wave(r, number, stark):
    return sum(stark / (k**0.8) * np.sin(k * ANGLE + r.uniform(0, 7)) for k in range(2, number))


def noise(r, long):
    f = np.fft.fft2(r.standard_normal((N, N)))
    y, x = np.meshgrid(np.fft.fftfreq(N), np.fft.fftfreq(N), indexing="ij")
    a = np.real(np.fft.ifft2(f * np.exp(-(((x * x + y * y) * long * long) * 2.5))))
    return a / a.std()


def stage(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def emit(name, colour, covers, rough, metal, h, stark):
    target = os.path.join(ROOT, "tests", "lab", "textures", name)
    s = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    s(colour).save(target + "_base.png")
    s(covers).save(target + "_alpha.png")
    dx, dy = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * stark, (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * stark
    n = np.stack([-dx, dy, np.ones_like(h)], -1)
    s(n / np.linalg.norm(n, axis=-1, keepdims=True) * 0.5 + 0.5).save(target + "_norm.png")
    ao = 1 - 0.8 * stage(-h, 0.1, 0.9)
    s(np.stack([ao, np.broadcast_to(rough, h.shape), np.broadcast_to(metal, h.shape)], -1)).save(target + "_orm.png")
    s((h - h.min()) / (h.max() - h.min())).save(target + "_height.png")


def disc(name, big):
    w = np.arange(8) * np.pi / 4 + np.pi / 8
    p = np.concatenate([[[0, 0, 0]], np.stack([np.cos(w), 0 * w, np.sin(w)], 1) * 1.02])
    uv = p[:, [0, 2]] * 0.5 + 0.5
    t = np.array([[0, 1 + (i + 1) % 8, 1 + i] for i in range(8)])
    n = np.tile([0.0, 1.0, 0.0], (9, 1))
    target = os.path.join(ROOT, "tests", "lab", "models", name + ".skraw")
    skraw.write(target, [skraw.Part(name, p * big / 2, n, t, np.clip(uv, 0, 1))])


def stone():
    r = np.random.RandomState(3)
    g = noise(r, 14)
    rand = 0.60 + wave(r, 15, 0.16) + g * 0.035
    hole = 0.17 + wave(r, 9, 0.03)
    depth = np.where(WHEEL < hole, -1.0, -0.62 * (1 - stage(WHEEL, hole, rand)) + g * 0.05)
    dust = 1 - stage(WHEEL, 0.25, 0.75)
    c = np.array([0.47, 0.45, 0.42]) * (0.86 + 0.10 * g[..., None] + 0.12 * dust[..., None])
    c = c * (0.10 + 0.90 * stage(WHEEL, hole * 0.8, hole * 1.5))[..., None]
    emit("pvp_hole_stone", c, (WHEEL < rand).astype(float), 0.92, 0.0, depth, 5.0)


def metal():
    r = np.random.RandomState(5)
    g = noise(r, 8)
    rand = 0.66 + wave(r, 12, 0.12) + g * 0.05
    hole = 0.30 + wave(r, 7, 0.035)
    roll = np.exp(-(((WHEEL - hole - 0.06) / 0.07) ** 2))
    depth = np.where(WHEEL < hole, -1.0, roll * 0.6 - 0.35 * (1 - stage(WHEEL, hole, 0.62)))
    blank = np.array([0.62, 0.61, 0.60]) * (0.85 + 0.12 * g[..., None])
    russ = stage(WHEEL, 0.42, rand)[..., None]
    c = blank * (1 - 0.72 * russ)
    c = c * (0.03 + 0.97 * stage(WHEEL, hole * 0.96, hole * 1.08))[..., None]
    emit(
        "pvp_hole_metal",
        c,
        (WHEEL < rand).astype(float),
        0.34 + 0.4 * russ[..., 0],
        1.0 - 0.7 * russ[..., 0],
        depth,
        4.0,
    )


def wood():
    r = np.random.RandomState(8)
    g, f = noise(r, 10), noise(r, 5)
    long = np.sqrt((X * 0.62) ** 2 + (Y * 1.45) ** 2)
    rand = 0.50 + wave(r, 18, 0.10) + 0.10 * np.sin(Y * 60 + g) + f * 0.03
    hole = 0.17 + wave(r, 8, 0.03)
    depth = np.where(WHEEL < hole, -1.0, -0.45 * (1 - stage(long, hole, rand)) + 0.10 * np.sin(Y * 90 + g * 1.5))
    c = np.array([0.66, 0.50, 0.33]) * (0.85 + 0.10 * np.sin(Y * 90 + g * 1.5) + 0.07 * f)[..., None]
    c = c * (0.05 + 0.95 * stage(WHEEL, hole * 0.8, hole * 1.5))[..., None]
    emit("pvp_hole_wood", c, ((long < rand) & (WHEEL < 0.97)).astype(float), 0.85, 0.0, depth, 4.0)


if __name__ == "__main__":
    for f, n, g in ((stone, "stone", 0.070), (metal, "metal", 0.034), (wood, "wood", 0.055)):
        f()
        disc("pvp_hole_" + n, g)
