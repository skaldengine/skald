"""Klänge rechnen: Rauschen, Filter, Hüllkurven, Mischen, Hall und Speichern. R ist der Würfel für alle Klänge.
Wer woandershin speichert, setzt synth.OUT"""

import os
from pathlib import Path

import numpy as np
from orte import ROOT
from scipy.io import wavfile
from scipy.signal import butter, fftconvolve, sosfilt

SR = 48000

OUT = Path(ROOT) / "cache/art/sounds"
R = np.random.default_rng(1)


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
    # Neben die Datei schreiben und umbenennen: eine zweite Verknüpfung auf den alten Klang behält ihren Inhalt
    neben = OUT / f"{name}.wav.tmp"
    wavfile.write(neben, SR, ((x + d) * 32767).clip(-32768, 32767).astype(np.int16))
    os.replace(neben, OUT / f"{name}.wav")
