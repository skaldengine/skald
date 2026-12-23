"""Bausteine für gerechnete Klänge: Saiten, Flächen, Schläge, Filter. 48 kHz, Stereo als (n, 2)"""

import os, wave
import numpy as np
from numba import njit
from scipy.signal import butter, sosfilt, sosfiltfilt

R = 48000
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
ZIEL = os.path.join(WURZEL, "games/labor/sounds")


def lesen(p):
    with wave.open(p) as w:
        assert w.getsampwidth() == 2
        x = np.frombuffer(w.readframes(w.getnframes()), "<i2").reshape(-1, w.getnchannels()) / 32768
        return x, w.getframerate()


def schreiben(name, x, spitze=None, rms=None):
    """Mit Dreiecksrauschen auf 16 bit. `spitze`: höchster Ausschlag, `rms`: mittlere Stärke, beides in dB"""
    x = np.asarray(x, float)
    x = x[:, None] if x.ndim == 1 else x
    if spitze is not None:
        x = x * 10 ** (spitze / 20) / (np.abs(x).max() + 1e-9)
    if rms is not None:
        x = x * 10 ** (rms / 20) / (np.sqrt((x**2).mean()) + 1e-9)
        x = np.tanh(x * 1.02) / 1.02
    r = np.random.RandomState(len(x) % 9973)
    d = (r.rand(*x.shape) - r.rand(*x.shape)) / 32768
    y = np.clip(np.round((x + d) * 32767), -32767, 32767).astype("<i2")
    os.makedirs(ZIEL, exist_ok=True)
    with wave.open(os.path.join(ZIEL, name + ".wav"), "wb") as w:
        w.setnchannels(x.shape[1])
        w.setsampwidth(2)
        w.setframerate(R)
        w.writeframes(y.tobytes())


def band(x, lo=None, hi=None, n=2, null=False):
    if lo and hi:
        s = butter(n, [lo, hi], "bandpass", fs=R, output="sos")
    else:
        s = butter(n, lo or hi, "highpass" if lo else "lowpass", fs=R, output="sos")
    return (sosfiltfilt if null else sosfilt)(s, x, axis=0)


def hz(m):
    """Tonhöhe aus der MIDI-Nummer, 69 = 440 Hz"""
    return 440.0 * 2 ** ((m - 69) / 12)


@njit(cache=True)
def _saite(x, n, frac, damp, hell):
    b = np.zeros(n + 2)
    y = np.zeros(len(x))
    i, last, ap, vor = 0, 0.0, 0.0, 0.0
    for k in range(len(x)):
        v = b[i]
        f = (1 - hell) * last + hell * v
        last = v
        # Allpass für den Bruchteil einer Probe
        w = frac * (f - ap) + vor
        vor, ap = f, w
        y[k] = v + x[k]
        b[i] = x[k] + damp * w
        i = (i + 1) % n
    return y


def saite(f, sek, stark=0.7, abkling=2.5, hell=0.6, zupf=0.17, r=None):
    """Gezupfte Saite (Karplus-Strong mit Allpass)"""
    r = r or np.random.RandomState(1)
    n = int(sek * R)
    per = R / f - (1 - hell) - 0.5
    m = int(per - 0.3)
    fr = per - m
    x = np.zeros(n)
    k = int(R / f)
    a = r.uniform(-1, 1, k)
    a = band(np.concatenate([a, a, a]), hi=min(1200 + 9000 * stark, 20000))[k : 2 * k]
    a = a - np.roll(a, max(1, int(k * zupf)))
    x[:k] = a
    y = _saite(x, m, (1 - fr) / (1 + fr), 0.001 ** (1 / (f * abkling)), hell)
    return y * stark / (np.abs(y).max() + 1e-9)


def huelle(n, an, ab, halt=1.0):
    t = np.arange(n) / R
    e = np.minimum(t / max(an, 1e-4), 1) ** 1.3
    return e * np.clip((n / R - t) / ab, 0, 1) ** 1.5 * halt


def flaeche(f, sek, r, an=1.2, ab=1.8, hell=4.0, stimmen=5):
    """Weicher Streicherklang aus verstimmten Teiltönen, Stereo"""
    n = int(sek * R)
    t = np.arange(n) / R
    y = np.zeros((n, 2))
    for s in range(stimmen):
        d = f * 2 ** (r.uniform(-7, 7) / 1200)
        z = 0.0025 * np.sin(2 * np.pi * r.uniform(4.2, 5.4) * t + r.uniform(0, 6)) * np.clip(t / 1.5, 0, 1)
        ph = 2 * np.pi * np.cumsum(d * (1 + z)) / R
        w = np.zeros(n)
        for k in range(1, 15):
            if f * k > 9000:
                break
            w += np.sin(k * ph + r.uniform(0, 6)) / k ** (1 + 2.0 / hell) * np.exp(-((f * k / 2600) ** 2) * 0.5)
        p = r.uniform(0.15, 0.85)
        y += w[:, None] * np.array([np.cos(p * 1.57), np.sin(p * 1.57)])
    return y * huelle(n, an, ab)[:, None] / stimmen


def floete(f, sek, r, an=0.07, ab=0.14, stark=0.7):
    n = int(sek * R)
    t = np.arange(n) / R
    vib = 0.006 * np.sin(2 * np.pi * 5.1 * t + r.uniform(0, 6)) * np.clip((t - 0.25) / 0.5, 0, 1)
    ph = 2 * np.pi * np.cumsum(f * (1 + vib - 0.012 * np.exp(-t / 0.03))) / R
    y = np.sin(ph) + 0.28 * np.sin(2 * ph + 0.4) + 0.12 * np.sin(3 * ph) + 0.03 * np.sin(4 * ph)
    hauch = band(r.randn(n), f * 0.9, min(f * 3.2, 18000), 1) * (0.05 + 0.22 * np.exp(-t / 0.05))
    return (y * (1 + 9 * vib) + hauch) * huelle(n, an, ab, stark)


def trommel(f, sek, r, fell=0.35, tief=1.6):
    """Rahmentrommel: Moden einer Membran, die nach dem Schlag etwas tiefer wird"""
    n = int(sek * R)
    t = np.arange(n) / R
    y = np.zeros(n)
    for q, a, d in (
        (1, 1, 0.42),
        (1.59, 0.5, 0.22),
        (2.14, 0.35, 0.16),
        (2.3, 0.25, 0.13),
        (2.65, 0.2, 0.1),
        (3.5, 0.12, 0.07),
    ):
        ph = 2 * np.pi * np.cumsum(f * q * (1 + 0.10 * tief * np.exp(-t / 0.03))) / R
        y += a * np.sin(ph) * np.exp(-t / d)
    k = band(r.randn(n), 900, 6000, 1) * np.exp(-t / 0.012) * fell
    return (y + k) * np.minimum(t / 0.0015, 1)


def legen(ziel, x, t, laut=1.0, seite=0.5):
    """Mischt x bei t Sekunden dazu; was über das Ende ragt, kommt am Anfang wieder (nahtlose Schleife)"""
    if x.ndim == 1:
        x = x[:, None] * np.array([np.cos(seite * 1.5708), np.sin(seite * 1.5708)]) * 1.2
    i = (int(round(t * R)) + np.arange(len(x))) % len(ziel)
    np.add.at(ziel, i, x * laut)


def halle(x, sek=1.8, r=None, laut=0.25, dunkel=5000, rund=True):
    """Kleiner Hall auf die Musik (nicht auf Klänge im Raum, die bekommen ihren Hall von der Engine)"""
    r = r or np.random.RandomState(77)
    n = int(sek * 1.3 * R)
    t = np.arange(n) / R
    h = band(r.randn(n, 2) * (10 ** (-3 * t / sek))[:, None], 180, dunkel, 1)
    h[: int(0.012 * R)] = 0
    h /= np.sqrt((h**2).sum(0))
    m = len(x) if rund else len(x) + n
    nass = np.fft.irfft(np.fft.rfft(x, m, axis=0) * np.fft.rfft(_falten(h, m), axis=0), m, axis=0)
    y = np.zeros((m, 2))
    y[: len(x)] = x
    return y + laut * nass


def _falten(h, m):
    y = np.zeros((m, 2))
    for i in range(0, len(h), m):
        y[: len(h[i : i + m])] += h[i : i + m]
    return y
