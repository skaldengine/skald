"""Alle Klänge und die Musik von Winterwacht, komplett berechnet. Ausgabe: cache/art/sounds/*.wav
Aufruf: python klang.py [name …]"""

import sys, zlib
from pathlib import Path
from multiprocessing import Pool
import numpy as np
from scipy.signal import butter, sosfilt, sosfiltfilt, fftconvolve, resample_poly
from scipy.io import wavfile

SR = 48000
OUT = Path(__file__).resolve().parent.parent / "cache/art/sounds"
R = np.random.default_rng(1)


# ------------------------------------------------------------------ Werkzeug
def n(s):
    return int(round(s * SR))


def t(s):
    return np.arange(n(s)) / SR


def noise(s):
    return R.standard_normal(n(s))


def bp(x, lo, hi, o=2):
    lo, hi = max(lo, 12), min(hi, SR * 0.49)
    return sosfilt(butter(o, [lo, hi], "band", fs=SR, output="sos"), x, axis=0)


def lp(x, f, o=2):
    return sosfilt(butter(o, min(f, SR * 0.49), "low", fs=SR, output="sos"), x, axis=0)


def hp(x, f, o=2):
    return sosfilt(butter(o, f, "high", fs=SR, output="sos"), x, axis=0)


def env(s, a, d, p=1.0):
    """Anstieg a Sekunden, danach exponentiell mit Zeitkonstante d"""
    x = t(s)
    e = np.exp(-np.maximum(x - a, 0) / d)
    return np.where(x < a, (x / max(a, 1e-4)) ** p, e) * np.minimum(1, (s - x) / 0.01).clip(0, 1)


def bell(x, c, w):
    return np.exp(-(((x - c) / w) ** 2))


def curve(s, *pts):
    k = np.array(pts, float)
    return np.interp(np.linspace(0, 1, n(s)), k[:, 0], k[:, 1])


def sine(f):
    return np.sin(2 * np.pi * np.cumsum(f) / SR)


def add(dst, x, at, g=1.0):
    i = n(at)
    e = min(len(dst), i + len(x))
    if e > i:
        dst[i:e] += x[: e - i] * g
    return dst


def addw(dst, x, at, g=1.0):
    """Wie add, aber über das Ende hinaus wieder an den Anfang: ergibt nahtlose Schleifen"""
    i = (n(at) + np.arange(len(x))) % len(dst)
    np.add.at(dst, i, x * g)
    return dst


def sweep(x, f, q=1.2, block=256):
    """Bandpass mit wandernder Mittenfrequenz (Zustandsfilter)"""
    lo = bd = 0.0
    y = np.empty_like(x)
    f = np.broadcast_to(f, x.shape)
    g = 2 * np.sin(np.pi * np.minimum(f, SR / 7) / SR)
    d = 1 / q
    for i in range(len(x)):
        lo += g[i] * bd
        h = x[i] - lo - d * bd
        bd += g[i] * h
        y[i] = bd
    return y * d


def sat(x, k):
    return np.tanh(x * k) / np.tanh(k)


def stereo(x, w=0.0006):
    d = n(w)
    return np.stack([x, np.concatenate([np.zeros(d), x[:-d]]) if d else x], 1)


_ir = {}


def hall(x, s=2.4, wet=0.25, dark=4200, pre=0.018, wrap=False):
    if x.ndim == 1:
        x = np.stack([x, x], 1)
    k = (s, dark)
    if k not in _ir:
        r = np.random.default_rng(5)
        m = n(s)
        e = np.exp(-np.arange(m) / SR * 6.9 / s)
        h = r.standard_normal((m, 2)) * e[:, None]
        h = bp(h, 140, dark)
        early = np.zeros((m, 2))
        for i in range(14):
            early[n(0.006 + 0.06 * r.random()), i % 2] += r.uniform(0.3, 1) * (-1) ** i
        h = h / np.sqrt((h**2).sum(0)) + early * 0.16
        _ir[k] = h
    h = _ir[k]
    p = n(pre)
    y = np.stack([fftconvolve(x[:, c], h[:, c]) for c in (0, 1)], 1)
    if wrap:
        o = x * (1 - wet * 0.3)
        i = (np.arange(len(y)) + p) % len(x)
        z = np.zeros_like(x)
        np.add.at(z, i, y)
        return o + z * wet
    o = np.zeros((len(y) + p, 2))
    o[: len(x)] = x * (1 - wet * 0.3)
    o[p:] += y * wet
    return o


def save(name, x, peak=0.89, trim=True):
    if x.ndim == 1:
        x = np.stack([x, x], 1)
    x = x - x.mean(0)
    if trim:
        a = np.abs(x).max(1)
        e = np.nonzero(a > a.max() * 1e-3)[0][-1] + 1
        x = x[:e]
        k = min(n(0.02), len(x))
        x[-k:] *= np.linspace(1, 0, k)[:, None]
    x = x / np.abs(x).max() * peak
    OUT.mkdir(parents=True, exist_ok=True)
    d = R.uniform(-1, 1, x.shape) / 32768
    wavfile.write(OUT / f"{name}.wav", SR, ((x + d) * 32767).clip(-32768, 32767).astype(np.int16))


# ------------------------------------------------------------------ Schwert und Kampf
def swing(s, lo, hi, body=0.5, sharp=0.5):
    x = t(s) / s
    e = bell(x, 0.42, 0.17) + 0.25 * bell(x, 0.6, 0.22)
    f = lo + (hi - lo) * bell(x, 0.42, 0.22)
    y = (
        sweep(noise(s), f, 2.2) * e
        + sweep(noise(s), f * 0.42, 1.6) * e * body * 1.4
        + hp(noise(s), 5200) * bell(x, 0.40, 0.08) * sharp * 0.30
    )
    # Klinge singt leise mit
    y += (
        sum(np.sin(2 * np.pi * f0 * t(s) + p) for f0, p in ((1870, 0), (3110, 1), (4730, 2)))
        * bell(x, 0.5, 0.2)
        * 0.012
        * sharp
    )
    return y


def metal(s, base, ratio, decay, bright=1.0):
    x = t(s)
    y = 0
    for i, r in enumerate(ratio):
        f = base * r
        a = bright**i / (1 + i * 0.35)
        y = y + a * np.sin(2 * np.pi * f * x * (1 + R.normal() * 0.0008) + R.uniform(0, 6)) * np.exp(
            -x / (decay / (1 + i * 0.28))
        ) * (1 + 0.18 * np.sin(2 * np.pi * R.uniform(3, 9) * x))
    return y


STAHL = (1, 1.51, 2.32, 2.76, 3.64, 4.21, 5.40, 6.13, 7.77, 8.93)
EIS = (1, 1.27, 1.93, 2.41, 3.17, 4.03, 5.11, 6.47, 8.02)


def shards(s, cnt, lo, hi, dec=0.05, spread=0.35):
    y = np.zeros(n(s))
    for _ in range(cnt):
        a = R.exponential(spread)
        f = np.exp(R.uniform(np.log(lo), np.log(hi)))
        d = R.uniform(0.3, 1.4) * dec
        add(y, metal(min(d * 6, s), f, EIS[:4], d, 0.8) * R.uniform(0.05, 0.5), a)
    return y


def thump(s, f0, f1, d, drive=1.5):
    return sat(sine(f1 + (f0 - f1) * np.exp(-t(s) / (d * 0.22))) * env(s, 0.002, d), drive)


def hieb(i):
    save(f"hieb_{i}", stereo(swing((0.34, 0.38, 0.31)[i - 1], 420, (2300, 2000, 2700)[i - 1]), 0.0004))


def hieb_schwer(i):
    save(
        f"hieb_schwer_{i}",
        hall(
            swing(0.62, 160, 1350, 1.2, 0.7) + 0.5 * lp(noise(0.62), 120) * bell(t(0.62) / 0.62, 0.45, 0.16) * 3,
            1.0,
            0.08,
        ),
    )


def boss_hieb(i):
    save(
        f"boss_hieb_{i}",
        hall(
            swing(0.95, 70, 700, 1.6, 0.3) + 1.4 * bp(noise(0.95), 30, 110) * bell(t(0.95) / 0.95, 0.45, 0.2), 1.6, 0.14
        ),
    )


def treffer_eis(i):
    s = 0.9
    y = (
        thump(s, 210, 62, 0.10) * 0.9
        + bp(noise(s), 900, 7800) * env(s, 0.001, 0.022) * 1.0
        + shards(s, 26, 1500, 8200, 0.035, 0.07) * 1.1
        + metal(s, 620 * R.uniform(0.9, 1.1), EIS, 0.10, 0.8) * 0.35
    )
    save(f"treffer_eis_{i}", hall(sat(y, 1.4), 1.4, 0.13))


def treffer_held(i):
    s = 0.55
    y = (
        thump(s, 170, 52, 0.11, 2.2)
        + bp(noise(s), 180, 1500) * env(s, 0.002, 0.045) * 0.8
        + bp(noise(s), 2200, 5200) * env(s, 0.001, 0.013) * 0.5
    )
    save(f"treffer_held_{i}", hall(y, 1.0, 0.07))


def klirren(i):
    s = 1.7
    y = (
        metal(s, (940, 1130)[i - 1], STAHL, 0.42, 0.92)
        + bp(noise(s), 2600, 12000) * env(s, 0.0005, 0.012) * 2.2
        + thump(s, 260, 90, 0.05) * 0.7
    )
    save(f"klirren_{i}", hall(y, 1.6, 0.16))


def ausweichen(i):
    s = 0.42
    x = t(s) / s
    y = (
        sweep(noise(s), 260 + 700 * bell(x, 0.35, 0.2), 1.0) * bell(x, 0.36, 0.2)
        + bp(noise(s), 1500, 6000) * bell(x, 0.72, 0.12) * 0.28
    )
    save(f"ausweichen_{i}", stereo(y))


def perfekt():
    s = 1.6
    x = t(s)
    y = (
        sum(
            np.sin(2 * np.pi * f * x) * np.exp(-x / d) * a
            for f, d, a in ((587, 0.7, 0.5), (880, 0.6, 0.4), (1174, 0.5, 0.3), (2349, 0.3, 0.12))
        )
        * np.minimum(1, x / 0.03)
        + sweep(noise(s), 3000 * np.exp(-x * 3) + 200, 3) * env(s, 0.01, 0.3) * 0.5
    )
    save("perfekt", hall(y, 2.6, 0.4))


def ziehen():
    s = 2.6
    x = t(s)
    scrape = (
        sweep(noise(s), 2300 + 3800 * np.minimum(x / 0.55, 1) ** 1.6, 5)
        * curve(s, (0, 0), (0.02, 0.5), (0.2, 1), (0.235, 0), (1, 0))
        * (1 + 0.5 * np.sin(2 * np.pi * 74 * x))
    )
    y = (
        scrape * 1.6
        + hp(noise(s), 6000) * curve(s, (0, 0), (0.05, 0.15), (0.21, 0.35), (0.24, 0), (1, 0))
        + add(np.zeros(n(s)), metal(2.0, 1240, STAHL, 0.75, 0.93), 0.53, 0.42)
        + add(np.zeros(n(s)), shards(0.8, 18, 2500, 9000, 0.03, 0.12), 0.5, 0.5)
    )
    save("ziehen", hall(y, 2.8, 0.3))


# ------------------------------------------------------------------ Schritte, Stoff, Schnee
def crunch(s, dens, lo, hi, d):
    """Schnee knirscht: viele winzige Brüche, dichter beim Aufsetzen"""
    y = np.zeros(n(s))
    for _ in range(int(dens * s)):
        a = s * (R.beta(1.5, 3.2))
        g = R.exponential(0.5) * (1 - a / s) ** 1.2
        k = R.uniform(0.0008, 0.006)
        add(y, bp(noise(k * 5), lo * R.uniform(0.7, 1.3), hi * R.uniform(0.6, 1.1), 1) * np.exp(-t(k * 5) / k), a, g)
    return y * np.minimum(1, t(s) / 0.012) + bp(noise(s), 220, 900) * env(s, 0.015, d) * 0.4


def schritt(i):
    save(f"schritt_{i}", stereo(crunch(0.30, 900, 900, 5200, 0.05) + thump(0.30, 95, 55, 0.035) * 0.35, 0.0003), 0.8)


def boss_schritt(i):
    save(
        f"boss_schritt_{i}",
        hall(
            crunch(0.8, 700, 350, 3200, 0.12) * 0.7
            + thump(0.8, 78, 30, 0.20, 2.6) * 1.4
            + bp(noise(0.8), 40, 160) * env(0.8, 0.004, 0.12) * 1.1
            + shards(0.8, 6, 900, 3800, 0.03, 0.1) * 0.3,
            1.8,
            0.16,
        ),
    )


def stampfer():
    s = 3.2
    y = thump(s, 96, 24, 0.62, 3.2) * 1.5 + bp(noise(s), 28, 190) * env(s, 0.003, 0.38) * 2.2
    y = add(y, crunch(1.5, 1000, 260, 4000, 0.25), 0, 0.9)
    y = add(y, shards(2.4, 60, 700, 6000, 0.05, 0.4), 0.02, 0.7)
    y += bp(noise(s), 300, 2400) * env(s, 0.002, 0.09) * 1.3
    save("stampfer", hall(sat(y, 1.6), 3.4, 0.28))


# ------------------------------------------------------------------ Eis und Boss
def eis_knirscht(i):
    s = 2.2
    x = t(s)
    y = np.zeros(n(s))
    for _ in range(26):
        a = R.uniform(0, 1.7)
        d = R.uniform(0.02, 0.14)
        f = R.uniform(180, 1500)
        m = n(d * 5)
        q = np.arange(m) / SR
        add(y, np.sin(2 * np.pi * f * (q + 0.6 * d * np.exp(-q / d))) * np.exp(-q / d) * R.uniform(0.1, 0.8), a)
    y += (
        bp(noise(s), 60, 260)
        * (0.4 + 0.6 * np.abs(np.sin(5 * x + 2 * np.sin(3 * x))))
        * curve(s, (0, 0), (0.2, 0.7), (0.8, 0.5), (1, 0))
    )
    save(f"eis_knirscht_{i}", hall(y + shards(s, 14, 1200, 6000, 0.03, 0.7) * 0.4, 2.2, 0.24))


def eis_bricht():
    s = 4.0
    y = np.zeros(n(s))
    for k, a in enumerate((0, 0.09, 0.17, 0.34, 0.61)):
        y = add(
            y,
            bp(noise(1.2), 240, 6500) * env(1.2, 0.001, 0.05 + 0.05 * (k == 3)) + thump(1.2, 180, 42, 0.16, 2.4) * 0.8,
            a,
            (0.6, 0.5, 0.7, 1.4, 0.5)[k],
        )
    y = add(y, shards(3.4, 210, 900, 9000, 0.06, 0.75), 0.05, 0.8)
    y = add(y, crunch(2.0, 700, 300, 3500, 0.3), 0.35, 0.7)
    save("eis_bricht", hall(sat(y, 1.5), 3.6, 0.27))


def voice(s, f0, form, rough=0.5, breath=0.3, sub=0.5):
    """Riesige Kehle: Stimmlippen mit Untertönen, geformt von wandernden Formanten"""
    x = t(s)
    jit = lp(noise(s), 26) * 9
    f = f0 * (1 + jit * 0.10 * rough)
    ph = 2 * np.pi * np.cumsum(f) / SR
    src = sum(np.sin(ph * k + 0.3 * k) / k**0.75 for k in range(1, 34))
    src = src + sub * sum(np.sin(ph * k * 0.5 + k) / k for k in (1, 3, 5, 7))
    src = sat(src * (1 + rough * 0.8 * np.sin(ph * 0.25) * (1 + jit)), 0.9)
    src = src + noise(s) * breath * (1 + 0.8 * np.sin(ph * 0.5))
    y = sum(sweep(src, fc, q) * a for fc, q, a in form)
    return y + lp(src, 150) * 0.3


def bruellen():
    s = 3.6
    x = np.linspace(0, 1, n(s))
    f0 = np.interp(x, (0, 0.12, 0.45, 0.8, 1), (48, 82, 74, 52, 36))
    e = np.interp(x, (0, 0.05, 0.2, 0.62, 1), (0, 0.7, 1, 0.75, 0)) ** 1.3
    form = (
        (np.interp(x, (0, 0.2, 0.6, 1), (260, 620, 540, 280)), 5, 1.0),
        (np.interp(x, (0, 0.25, 0.7, 1), (720, 1150, 980, 600)), 6, 0.75),
        (np.interp(x, (0, 1), (2300, 1900)), 6, 0.30),
        (np.full(n(s), 3400.0), 5, 0.16),
    )
    y = voice(s, f0, form, 1.0, 0.65, 0.9) * e
    y = (
        y
        + resample_poly(voice(s * 0.5, f0[::2], tuple((f[::2], q, a) for f, q, a in form), 1, 0.5, 0.6), 2, 1)[: n(s)]
        * e
        * 0.7
    )
    save("bruellen", hall(sat(y / np.abs(y).max() * 2.2, 1.4), 4.2, 0.34, 3200))


def boss_laut(i):
    s = (0.8, 1.0, 0.7)[i - 1]
    x = np.linspace(0, 1, n(s))
    y = voice(
        s,
        np.interp(x, (0, 0.2, 1), (60, 86, 44)),
        (
            (np.interp(x, (0, 0.3, 1), (320, 560, 300)), 5, 1.0),
            (np.interp(x, (0, 0.3, 1), (800, 1000, 640)), 6, 0.6),
            (np.full(n(s), 2200.0), 5, 0.2),
        ),
        0.9,
        0.5,
        0.8,
    ) * np.interp(x, (0, 0.08, 0.4, 1), (0, 1, 0.7, 0))
    save(f"boss_laut_{i}", hall(sat(y / np.abs(y).max() * 2, 1.2), 2.6, 0.22, 3200))


def boss_schmerz(i):
    s = 0.9
    x = np.linspace(0, 1, n(s))
    y = voice(
        s,
        np.interp(x, (0, 0.15, 1), (95, 120, 50)),
        (
            (np.interp(x, (0, 0.2, 1), (500, 760, 340)), 5, 1.0),
            (np.interp(x, (0, 1), (1300, 800)), 6, 0.7),
            (np.full(n(s), 2500.0), 5, 0.3),
        ),
        1,
        0.7,
        0.6,
    ) * np.interp(x, (0, 0.04, 0.4, 1), (0, 1, 0.6, 0))
    save(f"boss_schmerz_{i}", hall(sat(y / np.abs(y).max() * 2, 1.4), 2.6, 0.22, 3600))


def boss_atem(i):
    s = 1.9
    x = np.linspace(0, 1, n(s))
    y = (
        sweep(noise(s), np.interp(x, (0, 0.4, 1), (300, 620, 260)), 2.4) * np.sin(np.pi * x) ** 1.6
        + voice(s, np.full(n(s), 38.0), ((np.full(n(s), 260.0), 4, 0.5),), 1, 0.4) * np.sin(np.pi * x) ** 2 * 0.3
    )
    save(f"boss_atem_{i}", hall(y, 2, 0.2, 3000))


def held_laut(i):
    s = (0.30, 0.34, 0.28)[i - 1]
    x = np.linspace(0, 1, n(s))
    f = np.interp(x, (0, 0.25, 1), ((125, 165, 118), (135, 190, 125), (118, 150, 105))[i - 1])
    src = sum(np.sin(2 * np.pi * np.cumsum(f) / SR * k) / k for k in range(1, 26)) + noise(s) * 0.9
    y = (
        sweep(src, np.interp(x, (0, 1), (640, 520)), 7)
        + 0.55 * sweep(src, np.interp(x, (0, 1), (1180, 1010)), 8)
        + 0.25 * sweep(src, 2500.0, 7)
    )
    save(f"held_laut_{i}", hall(y * np.interp(x, (0, 0.1, 0.45, 1), (0, 1, 0.6, 0)), 1.0, 0.06))


def held_schmerz(i):
    s = 0.42
    x = np.linspace(0, 1, n(s))
    f = np.interp(x, (0, 0.15, 1), (170, 215, 120)) * (1 + lp(noise(s), 30) * 0.4)
    src = sum(np.sin(2 * np.pi * np.cumsum(f) / SR * k) / k**0.9 for k in range(1, 26)) + noise(s) * 0.8
    y = (
        sweep(src, np.interp(x, (0, 1), (760, 540)), 6)
        + 0.6 * sweep(src, np.interp(x, (0, 1), (1320, 1050)), 8)
        + 0.3 * sweep(src, 2600.0, 7)
    )
    save(f"held_schmerz_{i}", hall(y * np.interp(x, (0, 0.06, 0.5, 1), (0, 1, 0.55, 0)), 1.0, 0.06))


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


# ------------------------------------------------------------------ Oberfläche und Erzählung
def ui_auswahl():
    save("ui_auswahl", hall(metal(0.5, 1450, (1, 2.01), 0.07) * 0.5 + thump(0.5, 320, 200, 0.02) * 0.5, 0.8, 0.1), 0.5)


def heilen():
    s = 2.4
    x = t(s)
    y = (
        sum(
            np.sin(2 * np.pi * f * x * (1 + 0.001 * np.sin(2 * np.pi * 5 * x)))
            * np.exp(-np.maximum(x - a, 0) / 0.7)
            * np.clip((x - a) / 0.12, 0, 1)
            for f, a in ((293.7, 0), (440, 0.10), (587.3, 0.22), (880, 0.36))
        )
        + sweep(noise(s), 900 + 2400 * np.minimum(x / 1.2, 1), 4) * env(s, 0.5, 0.4) * 0.4
    )
    save("heilen", hall(y, 2.8, 0.4), 0.7)


def quest():
    y = np.zeros(n(3))
    for f, a in ((146.8, 0), (220, 0.02), (293.7, 0.5), (440, 0.52)):
        y = add(y, horn(f, 1.8, 0.5), a, 0.5)
    save("quest", hall(y, 3, 0.35), 0.7)


def herz():
    save("herz", add(thump(0.9, 74, 40, 0.09) * 0.9, thump(0.5, 64, 36, 0.08), 0.24, 0.7), 0.9)


def boss_name():
    y = drum(3.0, 44, 0.8) * 1.2
    for f in (73.4, 110, 146.8, 155.6):
        y = add(np.pad(y, (0, max(0, n(4.4) - len(y)))), horn(f, 3.4, 1.0), 0.05, 0.45)
    save("boss_name", hall(y, 4, 0.35))


# ------------------------------------------------------------------ Instrumente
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


def musik_ruhe():
    """Lagerfeuer: Leier über weitem Bordun, d-Moll, 72 Schläge"""
    b = 60 / 72
    bars = 20
    L = bars * 4 * b
    y = np.zeros((n(L), 2))
    chords = [(38, 45, 53, 57), (34, 41, 53, 58), (41, 48, 53, 57), (36, 43, 52, 55)] * 5
    for i, c in enumerate(chords):
        a = i * 4 * b
        for j, m in enumerate(c):
            addw(
                y, pan(strings(MIDI(m), 4 * b + 0.8, 1.6, 1.4, 0.55), (-0.5, 0.4, -0.2, 0.5)[j]), a, 0.16 if j else 0.24
            )
        if i >= 8:
            for j, m in enumerate(c[2:]):
                addw(y, pan(choir(MIDI(m + 12), 4 * b + 1.2, 1.6, 1), (-0.6, 0.6)[j]), a, 0.12)
    mel = [
        (0, 62),
        (1, 65),
        (1.5, 64),
        (2, 62),
        (3, 57),
        (4, 58),
        (5, 62),
        (6, 65),
        (7, 64),
        (8, 60),
        (9, 65),
        (9.5, 67),
        (10, 69),
        (11.5, 67),
        (12, 64),
        (13, 60),
        (14, 62),
        (15, 57),
    ]
    arp = {0: (50, 57, 62, 65), 1: (46, 53, 58, 62), 2: (53, 57, 60, 65), 3: (48, 55, 60, 64)}
    for r in range(5):
        for q, m in mel:
            if r in (0, 1, 3) or q % 2 == 0:
                h = R.uniform(0, 0.018)
                addw(y, pan(pluck(MIDI(m), 2.6, 0.5), 0.15), (r * 16 + q) * b + h, 0.34 * R.uniform(0.8, 1.1))
        if r >= 1:
            for k in range(32):
                addw(
                    y,
                    pan(pluck(MIDI(arp[k // 8][(0, 2, 1, 3, 2, 3, 1, 2)[k % 8]]), 1.6, 0.25), -0.35),
                    (r * 16 + k * 0.5) * b + R.uniform(0, 0.012),
                    0.13 * R.uniform(0.7, 1.1),
                )
    save("musik_ruhe", level(hall(y, 4.5, 0.38, 5200, wrap=True), 1.1), 0.7, False)


def kampf(name, phase):
    """Kampf: Trommeln, treibende Streicher, Hörner. Phase 2 schneller Puls, Chor, mehr Reibung"""
    bpm = 112 if phase == 1 else 126
    b = 60 / bpm
    bars = 32
    L = bars * 4 * b
    dr = np.zeros((n(L), 2))
    st = np.zeros((n(L), 2))
    br = np.zeros((n(L), 2))
    root = [38, 38, 34, 36] if phase == 1 else [38, 39, 34, 33]
    low = [drum(1.4, 46, 0.34, 0.5) for _ in range(3)]
    mid = [drum(0.7, 82, 0.13, 0.7) for _ in range(4)]
    tick = [stick() for _ in range(4)]
    cells = {k: strings(MIDI(k), 0.13, 0.012, 0.09, 1.5) for k in range(26, 70)}
    for i in range(bars):
        a = i * 4 * b
        sec = i // 8
        r = root[(i // 2) % 4]
        pat = (0, 1.5, 2, 3.5) if phase == 1 else (0, 0.75, 1.5, 2, 2.75, 3.5)
        for k in pat:
            addw(dr, pan(low[R.integers(3)], 0), a + k * b, 1.0 if k == 0 else 0.72)
        for k in (1, 2.5, 3) if phase == 1 else (0.5, 1, 1.25, 2.5, 3, 3.25, 3.75):
            addw(dr, pan(mid[R.integers(4)], (-0.4, 0.4)[int(k * 4) % 2]), a + k * b, 0.5 * R.uniform(0.7, 1))
        for k in range(8 if phase == 1 else 16):
            addw(
                dr,
                pan(tick[R.integers(4)], 0.5),
                a + k * 4 * b / (8 if phase == 1 else 16),
                0.10 * (1.5 if k % 4 == 0 else 0.8),
            )
        if i % 8 == 7:
            for k in range(8):
                addw(dr, pan(mid[k % 4], -0.6 + k * 0.17), a + (2 + k * 0.25) * b, 0.3 + 0.09 * k)
        ost = (0, 0, 12, 0, 7, 0, 8, 7) if phase == 1 else (0, 12, 0, 13, 0, 12, 7, 8)
        div = 8 if phase == 1 else 16
        if sec > 0 or phase == 2 or i >= 4:
            for k in range(div):
                m = r + ost[k % 8]
                addw(st, pan(cells[m], -0.35), a + k * 4 * b / div, 0.55 * (1.25 if k % 4 == 0 else 0.8))
                addw(st, pan(cells[min(m + 12, 69)], 0.35), a + k * 4 * b / div, 0.30 * (1.2 if k % 4 == 0 else 0.8))
        if i % 2 == 0:
            for j, m in enumerate((r, r + 7, r + 12)):
                addw(
                    st, pan(strings(MIDI(m - (12 if j == 0 else 0)), 8 * b, 0.3, 0.5, 0.7), (0, -0.3, 0.3)[j]), a, 0.28
                )
    th = (
        [
            (0, 62, 2),
            (2, 65, 1),
            (3, 64, 1),
            (4, 62, 3),
            (7, 57, 1),
            (8, 58, 2),
            (10, 62, 1),
            (11, 65, 1),
            (12, 64, 2),
            (14, 60, 2),
        ]
        if phase == 1
        else [
            (0, 62, 1.5),
            (1.5, 63, 0.5),
            (2, 65, 2),
            (4, 63, 2),
            (6, 62, 1),
            (7, 58, 1),
            (8, 57, 3),
            (11, 58, 1),
            (12, 57, 1),
            (13, 55, 1),
            (14, 49, 2),
        ]
    )
    for s0 in (8, 16, 24) if phase == 1 else (0, 8, 16, 24):
        for w in (0, 16):
            for q, m, d in th:
                for o, g in ((-12, 0.42), (0, 0.20 if s0 >= 16 or phase == 2 else 0)):
                    if g:
                        addw(br, pan(horn(MIDI(m + o), d * b + 0.5, 0.09), -0.15), (s0 * 4 + w + q) * b, g)
    if phase == 2 or True:
        for i in range(0, bars, 2):
            if phase == 2 or i >= 16:
                r = root[(i // 2) % 4]
                for j, m in enumerate((r + 24, r + 27 if phase == 2 else r + 31, r + 36)):
                    addw(br, pan(choir(MIDI(m), 8 * b, 0.25, 0), (-0.6, 0, 0.6)[j]), i * 4 * b, 0.20)
    y = (
        hall(dr, 2.4, 0.20, 4200, wrap=True) * 0.95
        + hall(st, 2.2, 0.20, 5200, wrap=True) * 0.62
        + hall(br, 3.2, 0.34, 5200, wrap=True) * 0.85
    )
    save(name, level(y, 2.0), 0.8, False)


def musik_kampf1():
    kampf("musik_kampf1", 1)


def musik_kampf2():
    kampf("musik_kampf2", 2)


def musik_ende():
    b = 60 / 60
    L = 16 * 4 * b
    y = np.zeros((n(L), 2))
    ch = [
        (38, 50, 57, 62, 65),
        (34, 50, 58, 62, 65),
        (41, 48, 57, 60, 65),
        (36, 48, 55, 60, 64),
        (38, 50, 57, 62, 66),
        (43, 50, 58, 62, 67),
        (34, 46, 58, 62, 65),
        (33, 45, 57, 61, 64),
    ] * 2
    for i, c in enumerate(ch):
        for j, m in enumerate(c):
            addw(y, pan(strings(MIDI(m), 4 * b + 0.6, 1.1, 1.2, 0.8), -0.6 + j * 0.3), i * 4 * b, 0.20)
            if j > 1:
                addw(y, pan(choir(MIDI(m), 4 * b + 0.8, 1.2, 0), 0.6 - j * 0.3), i * 4 * b, 0.16)
    mel = [
        (0, 69, 3),
        (3, 67, 1),
        (4, 65, 3),
        (7, 62, 1),
        (8, 60, 2),
        (10, 65, 2),
        (12, 64, 4),
        (16, 66, 3),
        (19, 69, 1),
        (20, 70, 3),
        (23, 67, 1),
        (24, 65, 2),
        (26, 62, 2),
        (28, 61, 2),
        (30, 64, 2),
    ]
    for r in (0, 1):
        for q, m, d in mel:
            addw(y, pan(horn(MIDI(m), d * b + 0.8, 0.25), 0.1), (r * 32 + q) * b, 0.30)
            addw(y, pan(pluck(MIDI(m + 12), 2.4, 0.5), -0.3), (r * 32 + q) * b, 0.16)
    save("musik_ende", level(hall(y, 4.6, 0.4, 5600, wrap=True), 1.2), 0.75, False)


def musik_erwachen():
    """Unter der Zwischenszene: tiefes Beben, anschwellender Chor"""
    L = 26.0
    y = np.zeros((n(L), 2))
    x = t(L)
    for m, a, g in (
        (26, 0, 0.5),
        (38, 0, 0.4),
        (39, 7, 0.3),
        (45, 11, 0.3),
        (50, 14, 0.3),
        (51, 16, 0.3),
        (57, 18, 0.25),
    ):
        add(y, pan(strings(MIDI(m), L - a - 2.2, 5, 2, 0.6), R.uniform(-0.5, 0.5)), a, g)
    for m, a in ((62, 9), (63, 12), (69, 16), (74, 18)):
        add(y, pan(choir(MIDI(m), L - a - 1, 4, 0), R.uniform(-0.7, 0.7)), a, 0.3)
    for k in range(9):
        add(y, pan(drum(2.4, 38, 0.7, 0.4), 0), 2 + k * 2.4, 0.35 + k * 0.06)
    save("musik_erwachen", level(hall(y, 4.6, 0.4), 1.5), 0.75)


JOBS = {
    **{
        f"{f.__name__}_{i}": (f, i)
        for f, c in (
            (hieb, 3),
            (hieb_schwer, 2),
            (boss_hieb, 2),
            (treffer_eis, 4),
            (treffer_held, 3),
            (klirren, 2),
            (ausweichen, 2),
            (schritt, 6),
            (boss_schritt, 4),
            (eis_knirscht, 3),
            (boss_laut, 3),
            (boss_schmerz, 2),
            (boss_atem, 2),
            (held_laut, 3),
            (held_schmerz, 2),
        )
        for i in range(1, c + 1)
    },
    **{
        f.__name__: (f, None)
        for f in (
            perfekt,
            ziehen,
            stampfer,
            eis_bricht,
            bruellen,
            zerfall,
            eiswelle,
            feuer,
            ui_auswahl,
            heilen,
            quest,
            herz,
            boss_name,
            musik_ruhe,
            musik_kampf1,
            musik_kampf2,
            musik_ende,
            musik_erwachen,
        )
    },
    "wind": (lambda: wind("wind", 24, 1.0, 0.16), None),
    "sturm": (lambda: wind("sturm", 20, 1.5, 0.34), None),
}


def job(k):
    global R
    R = np.random.default_rng(zlib.crc32(k.encode()))
    f, i = JOBS[k]
    f(i) if i else f()
    return k


if __name__ == "__main__":
    want = sys.argv[1:]
    ks = [k for k in JOBS if not want or any(k.startswith(w) for w in want)]
    ks.sort(key=lambda k: not k.startswith("musik"))
    with Pool(8) as p:
        for k in p.imap_unordered(job, ks):
            print(k, flush=True)
