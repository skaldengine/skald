"""Streicher, Horn, Chor, Leier und Trommeln"""

import numpy as np

from .waffen import metal, thump
from .werkzeug import R, SR, bp, env, lp, n, noise, t


def saws(f, s, det=0.004, v=5):
    x = t(s)
    y = 0
    for i in range(v):
        q = f * (1 + det * (i - (v - 1) / 2) / v * 2) * (1 + 0.0022 * np.sin(2 * np.pi * (4.6 + 0.3 * i) * x + i))
        ph = np.cumsum(q) / SR + R.random()
        w = 2 * (ph % 1) - 1
        y = y + w
    return y / v


def strings(f, s, a=0.35, r=0.6, bright=1.0):
    """Tiefe Streicher: gestrichene Sägezähne mit Holzkörper"""
    y = saws(f, s + r, 0.006, 7)
    y = lp(y, min(f * 6 * bright + 500, 5200))
    y = y + bp(y, 230, 420) * 0.5 + bp(y, 900, 1400) * 0.25 + bp(noise(s + r), 1500, 4500) * 0.012
    x = t(s + r)
    e = np.minimum(1, x / a) ** 1.2 * np.clip((s + r - x) / r, 0, 1) ** 1.5
    return y * e


def horn(f, s, a=0.4):
    x = t(s)
    e = np.minimum(1, x / a) ** 1.5 * np.clip((s - x) / (s * 0.4), 0, 1)
    b = 1 + 3.2 * e
    ph = 2 * np.pi * f * x + 0.25 * np.sin(2 * np.pi * 4.8 * x) * np.minimum(1, x)
    y = sum(np.sin(ph * k) * np.exp(-(k - 1) / b) for k in range(1, 14))
    return y * e * 0.6


def choir(f, s, a=0.9, vowel=0):
    x = t(s)
    src = 0
    for i in range(6):
        d = 1 + R.normal() * 0.0035
        ph = (
            2
            * np.pi
            * np.cumsum(f * d * (1 + 0.005 * np.sin(2 * np.pi * R.uniform(4.6, 5.6) * x + R.random() * 6)))
            / SR
        )
        src = src + sum(np.sin(ph * k) / k**1.1 for k in range(1, int(min(28, 5000 / f)) + 1))
    F = (((520, 0.9), (980, 0.45), (2600, 0.12)), ((380, 0.9), (760, 0.35), (2400, 0.08)))[vowel]
    y = sum(bp(src, c * 0.86, c * 1.16) * g for c, g in F) + bp(noise(s), 2000, 6000) * 0.02
    return y * np.minimum(1, x / a) ** 1.4 * np.clip((s - x) / (s * 0.35), 0, 1) ** 1.3 * 0.3


def pluck(f, s=1.6, b=0.5):
    """Leier: gezupfte Saite nach Karplus-Strong"""
    p = int(SR / f)
    buf = lp(R.uniform(-1, 1, p * 4), 1500 + 5000 * b)[-p:]
    y = np.empty(n(s))
    for i in range(0, len(y), p):
        m = min(p, len(y) - i)
        y[i : i + m] = buf[:m]
        buf = (0.5 * buf + 0.5 * np.roll(buf, 1)) * 0.9965
    return y * np.exp(-t(s) / (s * 0.45))


def drum(s, f, d, click=0.4):
    return (
        thump(s, f * 2.1, f, d, 2.4)
        + bp(noise(s), f * 1.5, f * 9) * env(s, 0.001, d * 0.12) * click
        + bp(noise(s), 1500, 5000) * env(s, 0.0008, 0.008) * click * 0.4
    )


def stick(s=0.2):
    return bp(noise(s), 900, 4200) * env(s, 0.0006, 0.018) + metal(s, 830, (1, 1.7), 0.02) * 0.3


MIDI = lambda m: 440 * 2 ** ((m - 69) / 12)


def pan(x, p):
    return np.stack([x * np.cos((p + 1) * np.pi / 4), x * np.sin((p + 1) * np.pi / 4)], 1) * 1.2


def level(x, k=1.6):
    x = x / np.abs(x).max()
    return np.tanh(x * k) / np.tanh(k)
