import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "sound"))
from tone import R, band

T = 2 * np.pi


def time(seconds):
    return np.arange(int(seconds * R)) / R


def noise(r, seconds):
    return r.standard_normal(int(seconds * R))


def down(n, tau, into=0.0004):
    t = np.arange(n) / R
    return np.exp(-t / tau) * (1 - np.exp(-t / into))


def extra(channel, t, x, db=0.0):
    i = int(t * R)
    n = min(len(x), len(channel) - i)
    if n > 0:
        channel[i : i + n] += x[:n] * 10 ** (db / 20)
    return channel


def slab(r, f, seconds, number=14, bright=0.6, tau=0.05, litter=0.06):
    t = time(seconds)
    x = np.zeros(len(t))
    for k in range(number):
        g = f * (1 + k * 0.61 + 0.13 * k * k * 0.35) * (1 + r.uniform(-litter, litter))
        if g > 17000:
            break
        a = bright**k * r.uniform(0.5, 1.2)
        x += a * np.sin(T * g * t + r.uniform(0, T)) * np.exp(-t / (tau / (1 + k * 0.33)))
    return x * (1 - np.exp(-t / 0.00012))


def click(r, f=1900, seconds=0.12, tau=0.012, hart=0.8):
    x = slab(r, f, seconds, 12, 0.78, tau)
    n = band(noise(r, seconds), 1200, 11000) * down(int(seconds * R), 0.0035)
    k = band(noise(r, seconds), 180, 900) * down(int(seconds * R), 0.010)
    x = x / np.abs(x).max() * 0.5 + n / np.abs(n).max() * hart + k / np.abs(k).max() * 0.5
    return x / np.abs(x).max()


def slide(r, seconds, lo=1400, hi=7500, rough=70):
    t = time(seconds)
    x = band(noise(r, seconds), lo, hi)
    m = np.abs(band(noise(r, seconds), None, rough)) + 0.02
    h = np.sin(np.pi * (t / seconds).clip(0, 1)) ** 0.6
    x = x * m / m.max() * h
    return x / np.abs(x).max()


def textile(r, seconds, bright=3000):
    x = band(noise(r, seconds), 250, bright, 1)
    m = np.abs(band(noise(r, seconds), None, 14)) + 0.01
    x = x * (m / m.max()) ** 1.3 * np.sin(np.pi * np.linspace(0, 1, len(x))) ** 0.5
    return x / np.abs(x).max()


def bang(r, seconds, push, deep, body, hall, sharpness=1.0, pressure=2.6):
    n = int(seconds * R)
    t = time(seconds)
    u = (t - 0.0006) / push
    wave = np.where(t < 0.0006, t / 0.0006, (1 - u) * np.exp(-u * 1.1))
    high = band(noise(r, seconds), 1800, 15000) * down(n, push * 3.4, 0.0001)
    x = wave * 1.1 + high / np.abs(high).max() * 0.95 * sharpness
    a, b, tau, st = deep
    f = b + (a - b) * np.exp(-t / (tau * 0.35))
    x += np.sin(T * np.cumsum(f) / R + 0.4) * down(n, tau, 0.0012) * st
    lo, hi, tau, st = body
    k = band(noise(r, seconds), lo, hi) * down(n, tau, 0.0006)
    x += k / np.abs(k).max() * st
    tau, st, gr = hall
    h = band(noise(r, seconds), 90, gr, 1) * np.exp(-t / tau) * (1 - np.exp(-t / 0.022))
    for _ in range(7):
        s = int(r.uniform(0.012, 0.09) * R)
        h[s:] += (k[: n - s] / np.abs(k).max()) * r.uniform(0.15, 0.5) * np.exp(-s / R / 0.05)
    x += h / np.abs(h).max() * st
    x = np.tanh(x * pressure) / np.tanh(pressure)
    off = np.clip((seconds - t) / 0.08, 0, 1)
    return x * off
