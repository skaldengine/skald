"""Zerfall, Eiswelle, Wind und Feuer"""

import numpy as np

from .schritte import crunch
from .waffen import shards, thump
from .werkzeug import R, SR, add, addw, bp, curve, env, hall, n, noise, sat, save, t


def zerfall():
    s = 5.5
    y = np.zeros(n(s))
    y = add(y, shards(5.2, 420, 700, 9500, 0.07, 1.5), 0, 0.7)
    y = add(y, crunch(4, 500, 300, 4000, 0.8), 0.1, 0.6)
    for a in (0, 0.5, 0.9, 1.7):
        y = add(y, thump(1.6, 120, 34, 0.3, 2) + bp(noise(1.6), 60, 900) * env(1.6, 0.004, 0.16), a, 0.7)
    save("zerfall", hall(sat(y, 1.3), 4.2, 0.32))


def eiswelle():
    s = 2.8
    x = t(s)
    y = np.zeros(n(s))
    for i in range(16):
        y = add(
            y,
            bp(noise(0.5), 500, 7000) * env(0.5, 0.001, 0.03) + thump(0.5, 240, 70, 0.06),
            0.05 + i * 0.085,
            1 - i * 0.045,
        )
    y = add(y, shards(2.4, 120, 1300, 9000, 0.05, 0.6), 0.05, 0.6) + bp(noise(s), 40, 220) * curve(
        s, (0, 0), (0.1, 1), (0.5, 0.6), (1, 0)
    )
    save("eiswelle", hall(sat(y, 1.4), 2.8, 0.24))


# ------------------------------------------------------------------ Umgebung (nahtlose Schleifen)
def loop_noise(s, lo, hi, tilt=0):
    m = n(s)
    f = np.fft.rfftfreq(m, 1 / SR)
    a = (
        np.exp(-(((np.log2(np.maximum(f, 1)) - np.log2((lo * hi) ** 0.5)) / (np.log2(hi / lo) * 0.5)) ** 2))
        * np.maximum(f, 20) ** tilt
    )
    y = np.fft.irfft(a * np.exp(2j * np.pi * R.random(len(f))), m)
    return y / y.std()


def lfo(s, k, lo, hi):
    x = np.linspace(0, 1, n(s), endpoint=False)
    y = sum(np.sin(2 * np.pi * (x * j + R.random())) / j**0.6 for j in range(1, k))
    y = (y - y.min()) / np.ptp(y)
    return lo + (hi - lo) * y


def wind(name, s, low, howl):
    ch = []
    for _ in range(2):
        g = lfo(s, 9, 0.25, 1) ** 1.6
        y = loop_noise(s, 90, 520, -0.2) * g * low + loop_noise(s, 1200, 6500) * g**2 * 0.10
        for c in (410, 560, 730):
            w = lfo(s, 7, 0, 1) ** 3
            base = loop_noise(s, c * 0.94, c * 1.06)
            y = y + base * w * howl
        ch.append(y)
    save(name, np.stack(ch, 1), 0.7, False)


def feuer():
    s = 12
    ch = []
    pops = [
        (R.uniform(0, s), R.exponential(0.35), R.uniform(700, 4200), R.uniform(0.001, 0.006), R.uniform(0.25, 0.75))
        for _ in range(190)
    ]
    for c in range(2):
        y = (
            loop_noise(s, 70, 420, -0.3) * lfo(s, 60, 0.5, 1) * 0.16
            + loop_noise(s, 900, 5000) * lfo(s, 90, 0.1, 1) ** 2 * 0.035
        )
        for a, g, f, d, p in pops:
            addw(y, bp(noise(d * 8), f * 0.6, f * 1.8, 1) * np.exp(-t(d * 8) / d), a, g * (p if c else 1 - p) * 2.4)
        ch.append(y)
    save("feuer", hall(np.stack(ch, 1), 1, 0.05, wrap=True), 0.8, False)
