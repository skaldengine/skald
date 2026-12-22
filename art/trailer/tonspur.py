"""Mischt Musik, Wind, Drache und Schritte zur Tonspur"""

import os

import numpy as np
from scipy.io import wavfile
from scipy.signal import resample_poly

from klang import SR, add, bp, lp, n, noise, pan
from orte import ROOT
from .ablauf import LEN, T
from .partitur import musik


def laden(name, tempo=1.0):
    sr, x = wavfile.read(os.path.join(ROOT, "cache", "art", "sounds", name + ".wav"))
    x = x.astype(float) / 32768
    x = np.stack([x, x], 1) if x.ndim == 1 else x[:, :2]
    p = int(round(1000 / tempo))
    return resample_poly(x, p * SR // 100, 1000 * sr // 100, axis=0) if (tempo != 1 or sr != SR) else x


def ton():
    m = musik()
    y = m[: n(102)] * 0.8
    y[-n(2) :] *= np.linspace(1, 0, n(2))[:, None]
    wavfile.write(
        os.path.join(ROOT, "cache", "art", "sounds", "musik_flug.wav"), SR, (np.tanh(y) * 32767).astype(np.int16)
    )
    fx = np.zeros((n(LEN + 4), 2))
    w = laden("wind")
    w = np.tile(w, (int(np.ceil(len(fx) / len(w))), 1))[: len(fx)]
    x = np.arange(len(fx)) / SR
    fx += (
        w
        * np.interp(
            x, (0, 2, 8, 24, 30, 48, 62, 72, 84, 98, 104), (0, 0.5, 0.38, 0.22, 0.12, 0.22, 0.25, 0.55, 0.5, 0.4, 0)
        )[:, None]
    )

    def an(name, wo, laut, p=0.0, tempo=1.0):
        q = laden(name, tempo)
        add(fx, q * np.array([1 - max(p, 0), 1 + min(p, 0)]), wo, laut)

    # Drache: Rauschen des Leibes beim Vorbeiflug, Ruf aus der Ferne und einmal nah
    for a, s, l, p in ((1.2, 6.0, 0.20, -0.4), (28.6, 4.5, 0.22, 0.2), (75.6, 5.0, 0.45, 0.4)):
        u = np.arange(n(s)) / n(s)
        z = lp(noise(s), 520) * np.sin(np.pi * u) ** 2 * 4 + bp(noise(s), 300, 1700) * np.sin(np.pi * u) ** 4 * 0.5
        add(fx, pan(z, p), a, l * 0.35)
    an("bruellen", 2.1, 0.30, -0.4, 0.62)
    an("bruellen", 77.2, 0.75, 0.2, 0.66)
    an("bruellen", 57.0, 0.10, -0.3, 0.6)
    for a, i in ((12.4, 1), (15.0, 2), (18.6, 3), (21.0, 1)):
        an("eis_knirscht_%d" % i, a, 0.22, (-0.4, 0.5)[i % 2], 0.8)
    f = laden("feuer")
    f = np.tile(f, (3, 1))[: n(12)]
    u = np.arange(len(f)) / len(f)
    add(fx, f * (np.sin(np.pi * u) ** 2)[:, None], 32, 0.5)
    for k in range(9):
        an("schritt_%d" % (k % 6 + 1), 48.0 + k * 0.56, 0.10 + 0.05 * np.sin(k), 0.2)
    for k, a in enumerate((60.6, 61.6, 62.6, 63.6, 64.5)):
        an("boss_schritt_%d" % (k % 4 + 1), a, 0.28 + 0.06 * k if k < 4 else 0.3, 0.3)
    y = m + fx * 0.75
    y = y[: n(LEN)]
    y *= np.interp(np.arange(len(y)) / SR, (0, 0.6, LEN - 3.5, LEN - 0.05), (0, 1, 1, 0))[:, None]
    y = np.tanh(y / np.percentile(np.abs(y), 99.9) * 0.95) * 0.86
    wavfile.write(os.path.join(T, "ton.wav"), SR, (y * 32767).astype(np.int16))
    print("Ton fertig", len(y) / SR)
