"""Woraus die Klänge der Arena bestehen: Knall, Klicken, Blech, Stoff"""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "klang"))
from ton import R, band

T = 2 * np.pi


def zeit(sek):
    return np.arange(int(sek * R)) / R


def rausch(r, sek):
    return r.standard_normal(int(sek * R))


def ab(n, tau, ein=0.0004):
    t = np.arange(n) / R
    return np.exp(-t / tau) * (1 - np.exp(-t / ein))


def dazu(spur, t, x, db=0.0):
    """x bei t Sekunden in die Spur legen"""
    i = int(t * R)
    n = min(len(x), len(spur) - i)
    if n > 0:
        spur[i : i + n] += x[:n] * 10 ** (db / 20)
    return spur


def platte(r, f, sek, zahl=14, hell=0.6, tau=0.05, streu=0.06):
    """Schlag auf ein Stück Metall: viele unharmonische Töne, die hohen klingen kürzer"""
    t = zeit(sek)
    x = np.zeros(len(t))
    for k in range(zahl):
        g = f * (1 + k * 0.61 + 0.13 * k * k * 0.35) * (1 + r.uniform(-streu, streu))
        if g > 17000:
            break
        a = hell**k * r.uniform(0.5, 1.2)
        x += a * np.sin(T * g * t + r.uniform(0, T)) * np.exp(-t / (tau / (1 + k * 0.33)))
    return x * (1 - np.exp(-t / 0.00012))


def klick(r, f=1900, sek=0.12, tau=0.012, hart=0.8):
    """Kurzes Einrasten: Stoß aus Rauschen und ein wenig Metall"""
    x = platte(r, f, sek, 12, 0.78, tau)
    n = band(rausch(r, sek), 1200, 11000) * ab(int(sek * R), 0.0035)
    k = band(rausch(r, sek), 180, 900) * ab(int(sek * R), 0.010)
    x = x / np.abs(x).max() * 0.5 + n / np.abs(n).max() * hart + k / np.abs(k).max() * 0.5
    return x / np.abs(x).max()


def schieb(r, sek, lo=1400, hi=7500, rau=70):
    """Metall gleitet auf Metall: Rauschen, das im Takt der Riefen schwankt"""
    t = zeit(sek)
    x = band(rausch(r, sek), lo, hi)
    m = np.abs(band(rausch(r, sek), None, rau)) + 0.02
    h = np.sin(np.pi * (t / sek).clip(0, 1)) ** 0.6
    x = x * m / m.max() * h
    return x / np.abs(x).max()


def stoff(r, sek, hell=3000):
    x = band(rausch(r, sek), 250, hell, 1)
    m = np.abs(band(rausch(r, sek), None, 14)) + 0.01
    x = x * (m / m.max()) ** 1.3 * np.sin(np.pi * np.linspace(0, 1, len(x))) ** 0.5
    return x / np.abs(x).max()


def knall(r, sek, stoss, tief, koerper, hall, schaerfe=1.0, druck=2.6):
    """Schuss. stoss: Dauer des Knalls (s), tief: (Hz oben, Hz unten, Abklingen, Stärke) des Drucks in der Brust,
    koerper: (von Hz, bis Hz, Abklingen, Stärke), hall: (Abklingen, Stärke, Grenze Hz)"""
    n = int(sek * R)
    t = zeit(sek)
    # Druckwelle: hoch, unter null, zurück
    u = (t - 0.0006) / stoss
    welle = np.where(t < 0.0006, t / 0.0006, (1 - u) * np.exp(-u * 1.1))
    hoch = band(rausch(r, sek), 1800, 15000) * ab(n, stoss * 3.4, 0.0001)
    x = welle * 1.1 + hoch / np.abs(hoch).max() * 0.95 * schaerfe
    a, b, tau, st = tief
    f = b + (a - b) * np.exp(-t / (tau * 0.35))
    x += np.sin(T * np.cumsum(f) / R + 0.4) * ab(n, tau, 0.0012) * st
    lo, hi, tau, st = koerper
    k = band(rausch(r, sek), lo, hi) * ab(n, tau, 0.0006)
    x += k / np.abs(k).max() * st
    tau, st, gr = hall
    h = band(rausch(r, sek), 90, gr, 1) * np.exp(-t / tau) * (1 - np.exp(-t / 0.022))
    # Der Raum wirft einzelne Stücke zurück
    for _ in range(7):
        s = int(r.uniform(0.012, 0.09) * R)
        h[s:] += (k[: n - s] / np.abs(k).max()) * r.uniform(0.15, 0.5) * np.exp(-s / R / 0.05)
    x += h / np.abs(h).max() * st
    x = np.tanh(x * druck) / np.tanh(druck)
    aus = np.clip((sek - t) / 0.08, 0, 1)
    return x * aus
