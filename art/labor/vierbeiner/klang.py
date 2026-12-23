"""Stimmen und Hufe, ganz gerechnet: Stimmlippen (Obertöne mit Zittern) durch Formanten, Schläge aus gedämpften Tönen
und Rauschen. python art/labor/vierbeiner/klang.py -> games/labor/sounds/vierbeiner_*.wav"""

import os
import wave

import grund as G
import numpy as np
from scipy.signal import fftconvolve, lfilter

R = 48000
ORT = os.path.join(G.ZIEL, "sounds")


def zeit(s):
    return np.arange(int(s * R)) / R


def weg(t, *punkte):
    """Weicher Verlauf durch (Zeit, Wert)"""
    from scipy.interpolate import PchipInterpolator

    a, b = zip(*punkte)
    return PchipInterpolator(a, b)(np.clip(t, a[0], a[-1]))


def langsam(rng, n, hz):
    """Zufälliges Schwanken mit etwa `hz` Wechseln je Sekunde, −1..1"""
    k = max(4, int(n / R * hz) + 3)
    return np.interp(np.linspace(0, k - 1, n), np.arange(k), rng.uniform(-1, 1, k))


def band(x, f, q):
    w = 2 * np.pi * np.clip(f, 20, R * 0.45) / R
    a = np.sin(w) / (2 * q)
    return lfilter([a, 0, -a], [1 + a, -2 * np.cos(w), 1 - a], x)


def stimme(f0, rau, rng, steil=1.2, sub=0.0):
    """Obertöne von f0 (Hz je Abtastwert). rau: Zittern der Stimmlippen, sub: Unterton bei halber Frequenz"""
    n = len(f0)
    f = f0 * (1 + rau * (0.6 * langsam(rng, n, 60) + 0.4 * langsam(rng, n, 180)))
    p = np.cumsum(f) / R
    out = np.zeros(n)
    for k in range(1, 40):
        out += np.where(f0 * k < 15000, 1, 0) * np.sin(2 * np.pi * k * p + k * 0.7) / k**steil
    if sub > 0:
        out *= 1 + sub * np.sin(np.pi * p + 1)
        out += sub * 0.5 * np.sin(np.pi * p)
    return out


def rachen(x, formanten, rest=0.12):
    return rest * x + sum(g * band(x, f, q) for f, q, g in formanten)


def hall(x, s, nass, rng, hell=0.25):
    """Tal: spätes, dunkles Echo"""
    t = zeit(s)
    h = rng.normal(size=len(t)) * np.exp(-6.9 * t / s)
    h = lfilter([hell], [1, hell - 1], h)
    for d, a in ((0.21, 0.5), (0.37, 0.35), (0.62, 0.2)):
        h[int(d * R)] += a * np.abs(h).max() * 3
    y = fftconvolve(np.concatenate([x, np.zeros(len(t))]), h)[: len(x) + len(t)]
    return np.concatenate([x, np.zeros(len(t))]) / np.abs(x).max() + nass * y / np.abs(y).max()


def sichern(name, x, laut=0.8):
    x = x - x.mean()
    n = min(len(x) // 8, 200)
    x[:n] *= np.linspace(0, 1, n)
    x[-n * 4 :] *= np.linspace(1, 0, n * 4)
    x = np.tanh(x / np.abs(x).max() * 1.15) * laut
    with wave.open(os.path.join(ORT, f"vierbeiner_{name}.wav"), "wb") as w:
        w.setnchannels(1), w.setsampwidth(2), w.setframerate(R)
        w.writeframes((x * 32000).astype("<i2").tobytes())
    print(name, f"{len(x) / R:.2f} s")


def heulen(rng, hoch):
    s = 4.0
    t = zeit(s)
    f = hoch * weg(t, (0, 0.62), (0.45, 0.98), (0.9, 1.08), (1.8, 1.0), (2.6, 1.03), (3.3, 0.9), (4.0, 0.60))
    f *= 1 + 0.008 * np.sin(2 * np.pi * 5.1 * t) * weg(t, (0, 0), (1.2, 1), (4, 1.5))
    x = stimme(f, 0.004, rng, 2.0) + 0.02 * rng.normal(size=len(t))
    x = rachen(x, ((520, 3, 1.0), (980, 5, 0.55), (2400, 6, 0.12)), 0.05)
    x *= weg(t, (0, 0), (0.35, 0.7), (1.0, 1), (2.8, 0.85), (3.6, 0.4), (4.0, 0))
    return hall(x, 2.6, 0.42, rng)


def knurren(rng, s=1.6):
    t = zeit(s)
    f = 68 * weg(t, (0, 0.9), (0.5, 1.1), (1.1, 1.0), (s, 0.85)) * (1 + 0.05 * langsam(rng, len(t), 9))
    x = stimme(f, 0.09, rng, 0.75, 0.7) * (1 + 0.5 * langsam(rng, len(t), 26)) + 0.6 * rng.normal(size=len(t))
    x = rachen(x, ((330, 2.2, 1.0), (720, 3, 0.8), (1700, 3, 0.35), (3100, 3, 0.16)), 0.03)
    return x * weg(t, (0, 0), (0.18, 0.8), (0.7, 1), (1.2, 0.8), (s, 0))


def biss(rng):
    t = zeit(0.42)
    x = stimme(150 * weg(t, (0, 1.2), (0.1, 1.7), (0.42, 0.8)), 0.08, rng, 0.8, 0.6) + 0.8 * rng.normal(size=len(t))
    x = rachen(x, ((620, 2, 1), (1500, 2.5, 0.8), (2900, 3, 0.4)), 0.05) * weg(
        t, (0, 0), (0.05, 1), (0.16, 0.7), (0.42, 0)
    )
    z = np.clip(t - 0.17, 0, 1)
    klapp = (
        (t > 0.17)
        * np.exp(-z * 190)
        * (np.sin(2 * np.pi * 1450 * z) + 0.7 * np.sin(2 * np.pi * 2680 * z) + rng.normal(size=len(t)) * 0.8)
    )
    return x / np.abs(x).max() + 1.1 * klapp / np.abs(klapp).max()


def jaulen(rng):
    t = zeit(0.5)
    f = 640 * weg(t, (0, 0.8), (0.06, 1.5), (0.2, 1.25), (0.5, 0.65))
    x = rachen(
        stimme(f, 0.015, rng, 1.3) + 0.05 * rng.normal(size=len(t)), ((900, 3, 1), (1900, 4, 0.6), (3300, 5, 0.3))
    )
    return x * weg(t, (0, 0), (0.03, 1), (0.22, 0.7), (0.5, 0))


def huf(rng, hart):
    t = zeit(0.24)
    ton = lambda f, d, a: a * np.exp(-t * d) * np.sin(2 * np.pi * f * rng.uniform(0.94, 1.06) * t + rng.uniform(0, 1))
    r = rng.normal(size=len(t))
    if hart:
        x = (
            ton(620, 75, 0.8)
            + ton(1130, 95, 0.9)
            + ton(2350, 150, 0.6)
            + ton(190, 45, 0.6)
            + 0.5 * band(r, 3200, 1.2) * np.exp(-t * 170)
        )
    else:
        x = (
            ton(64, 24, 1.3)
            + ton(118, 38, 0.8)
            + 0.8 * lfilter([0.09], [1, -0.91], r) * np.exp(-t * 36)
            + 0.10 * band(r, 1500, 0.8) * np.exp(-t * 28)
        )
    return x


def schnauben(rng):
    t = zeit(0.75)
    r = rng.normal(size=len(t)) * (1 + 0.85 * np.sin(2 * np.pi * np.cumsum(24 + 5 * langsam(rng, len(t), 8)) / R))
    x = rachen(r, ((260, 1.5, 1), (900, 2, 0.5), (2100, 2, 0.35)), 0.06)
    return x * weg(t, (0, 0), (0.05, 1), (0.35, 0.65), (0.75, 0))


def wiehern(rng):
    t = zeit(1.7)
    f = 820 * weg(t, (0, 0.7), (0.18, 1.28), (0.5, 1.15), (1.0, 0.85), (1.7, 0.42))
    f *= 1 + weg(t, (0, 0), (0.25, 0.05), (0.8, 0.10), (1.7, 0.13)) * np.sin(2 * np.pi * 11.5 * t)
    x = stimme(f, 0.03, rng, 0.9, 0.35) + 0.25 * rng.normal(size=len(t))
    x = rachen(x, ((950, 2.5, 1), (1900, 3, 0.9), (3400, 3, 0.45)), 0.06)
    x *= (0.75 + 0.25 * np.sin(2 * np.pi * 11.5 * t + 0.5)) * weg(
        t, (0, 0), (0.08, 0.9), (0.6, 1), (1.2, 0.6), (1.7, 0)
    )
    return hall(x, 1.2, 0.16, rng)


if __name__ == "__main__":
    os.makedirs(ORT, exist_ok=True)
    rng = np.random.default_rng(11)
    for i, h in enumerate((430, 505, 380, 560), 1):
        sichern(f"heulen_{i}", heulen(rng, h), 0.7)
    for i in range(1, 4):
        sichern(f"knurren_{i}", knurren(rng, 1.3 + 0.25 * i), 0.7)
        sichern(f"biss_{i}", biss(rng))
        sichern(f"jaulen_{i}", jaulen(rng), 0.6)
    for i in range(1, 6):
        sichern(f"huf_{i}", huf(rng, False), 0.7)
        sichern(f"huf_stein_{i}", huf(rng, True), 0.6)
    for i in range(1, 3):
        sichern(f"schnauben_{i}", schnauben(rng), 0.5)
        sichern(f"wiehern_{i}", wiehern(rng), 0.7)
