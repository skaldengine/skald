import os

import numpy as np
from PIL import Image

import human  # noqa: F401
from places import ROOT

N = 1024
TARGET = os.path.join(ROOT, "tests", "lab", "textures")


def field(r, long, across=None, power=1.0):
    f = np.fft.fft2(r.standard_normal((N, N)))
    y, x = np.meshgrid(np.fft.fftfreq(N), np.fft.fftfreq(N), indexing="ij")
    q = np.sqrt((x * long) ** 2 + (y * (across or long)) ** 2)
    a = np.real(np.fft.ifft2(f * np.exp(-((q * 1.6) ** (2 * power)))))
    return a / a.std()


def stage(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def scratches(r, number, long, wide, angle=None, litter=0.25):
    b = np.zeros((N, N))
    for _ in range(number):
        w = r.uniform(0, np.pi) if angle is None else angle + r.normal(0, litter)
        l = r.exponential(long) + 12
        t = np.linspace(0, 1, int(l * 1.6))
        nose = r.normal(0, 0.08)
        x = r.uniform(0, N) + np.cos(w + nose * t) * l * t
        y = r.uniform(0, N) + np.sin(w + nose * t) * l * t
        s = r.uniform(0.25, 1) * np.sin(np.pi * t) ** 0.4
        for d in range(int(wide)):
            np.maximum.at(b, ((y + d).astype(int) % N, x.astype(int) % N), s)
    return b


def normal(h, stark):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * stark
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * stark
    n = np.stack([-dx, dy, np.ones_like(h)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


def emit(name, colour, rough, metal, h, stark, ao=None):
    s = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    p = lambda k: os.path.join(TARGET, "%s_%s.png" % (name, k))
    s(colour).save(p("base"))
    s(normal(h, stark) * 0.5 + 0.5).save(p("norm"))
    ao = np.ones((N, N)) if ao is None else ao
    s(np.stack([ao, rough, np.broadcast_to(metal, (N, N))], -1)).save(p("orm"))
    g = (h - h.min()) / (h.max() - h.min())
    s(g).save(p("height"))


def blued(r):
    big, medium, fine = field(r, 260), field(r, 60), field(r, 7)
    down = stage(big * 0.7 + medium * 0.45 + fine * 0.12, 0.9, 1.9)
    k = scratches(r, 520, 90, 1) * 0.8 + scratches(r, 60, 260, 2) * 0.9
    k = np.clip(k, 0, 1)
    rust = stage(field(r, 90) * 0.6 + field(r, 16) * 0.6, 1.7, 2.5)
    c = np.array([0.215, 0.225, 0.245]) * (1 + 0.10 * medium[..., None] * 0.5 + 0.05 * fine[..., None])
    c = c + (np.array([0.50, 0.50, 0.49]) - c) * np.clip(down * 0.55 + k * 0.75, 0, 1)[..., None]
    c = c + (np.array([0.30, 0.17, 0.09]) - c) * (rust * 0.75)[..., None]
    rough = 0.36 + 0.05 * medium + 0.03 * big + 0.02 * fine - down * 0.06 + k * 0.10 + rust * 0.4
    fat = stage(field(r, 130), 0.5, 1.6)
    h = -k * 0.8 + fine * 0.10 + rust * 0.5 * fine
    emit("pvp_blued", c, np.clip(rough + fat * 0.12, 0.16, 0.95), 1 - rust * 0.8, h, 0.55)


def blank(r):
    big, fine = field(r, 220), field(r, 6)
    train = field(r, 160, 2.2)
    k = np.clip(scratches(r, 700, 120, 1, 0.0, 0.5) + scratches(r, 40, 200, 2), 0, 1)
    patch = stage(field(r, 70) * 0.7 + fine * 0.25, 1.2, 2.2)
    c = np.array([0.66, 0.65, 0.63]) * (1 + 0.05 * big[..., None] + 0.035 * train[..., None])
    c = c * (1 - 0.45 * patch[..., None] * np.array([0.8, 0.95, 1.1])) * (1 - 0.18 * k[..., None])
    rough = 0.30 + 0.05 * train + 0.04 * big + 0.25 * patch + 0.10 * k
    emit("pvp_blank", c, np.clip(rough, 0.14, 0.9), 1 - patch * 0.35, train * 0.12 - k * 0.5 + fine * 0.05, 0.6)


def walnut(r):
    y, x = np.meshgrid(np.arange(N) / N, np.arange(N) / N, indexing="ij")
    nose = field(r, 420, 150) * 0.030 + field(r, 200, 60) * 0.008
    rings = np.sin((y + nose) * 2 * np.pi * 11) * 0.5 + 0.5
    rings = rings**1.8
    pores = stage(field(r, 34, 1.6), 1.25, 2.2) * (0.4 + 0.6 * rings)
    fibre = field(r, 120, 2.6)
    patch = field(r, 200)
    bright, dark = np.array([0.42, 0.235, 0.125]), np.array([0.155, 0.075, 0.040])
    m = np.clip(0.62 - 0.42 * rings + 0.09 * fibre + 0.12 * patch, 0, 1)[..., None]
    c = dark + (bright - dark) * m
    k = np.clip(scratches(r, 130, 80, 1) + scratches(r, 25, 160, 2), 0, 1)
    dell = stage(field(r, 40) + field(r, 12) * 0.4, 2.3, 3.0)
    c = c * (1 - 0.6 * pores[..., None]) * (1 - 0.45 * dell[..., None])
    c = c + (np.array([0.46, 0.30, 0.19]) - c) * (k * 0.45)[..., None]
    grip = stage(field(r, 240), 0.2, 1.4)
    rough = 0.46 + 0.25 * pores - 0.13 * grip + 0.03 * fibre + 0.15 * k + 0.1 * dell
    emit("pvp_walnut", c, rough, 0, -pores * 0.7 - k * 0.5 - dell * 1.2 + fibre * 0.06, 0.8, 1 - 0.4 * pores)


if __name__ == "__main__":
    for i, f in enumerate((blued, blank, walnut)):
        f(np.random.RandomState(70 + i))
    b = [
        Image.open(os.path.join(TARGET, "%s_base.png" % n)).resize((600, 600))
        for n in ("pvp_blued", "pvp_blank", "pvp_walnut")
    ]
    W = Image.new("RGB", (1800, 600))
    for i, x in enumerate(b):
        W.paste(x, (i * 600, 0))
    W.save(os.path.join(ROOT, "cache", "pvp_t.png"))
