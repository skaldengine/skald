"""Zwei Texturen: Messing mit Patina und Kratzern, heller Kalkstein mit Poren. Kachelnd, 1024 Punkte."""

import os
import numpy as np
from PIL import Image

N = 1024


def rauschen(rng, von, bis, neigung=1.0, streck=1.0):
    """Kachelndes Rauschen mit Wellen von `von` bis `bis` je Kachel, -1 bis 1. streck > 1 zieht es in x lang"""
    f = np.fft.fftfreq(N) * N
    k = np.hypot(f[:, None], f[None] * streck)
    a = np.where((k >= von) & (k <= bis), k.clip(1) ** -neigung, 0)
    w = np.fft.ifft2(a * np.exp(2j * np.pi * rng.uniform(size=(N, N)))).real
    return w / np.abs(w).std() / 3


def normale(h, stark):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * stark
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * stark
    n = np.stack([-dx, dy, np.ones_like(h)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True) * 0.5 + 0.5


def misch(a, b, k):
    return np.array(a) * (1 - k[..., None]) + np.array(b) * k[..., None]


def stufe(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def sichern(ziel, name, farbe, h, rau, metall, ao, stark):
    p = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    p(farbe).save(os.path.join(ziel, f"{name}_base.png"))
    p(normale(h, stark)).save(os.path.join(ziel, f"{name}_norm.png"))
    p(np.stack([ao, rau, metall], -1)).save(os.path.join(ziel, f"{name}_orm.png"))
    p((h - h.min()) / np.ptp(h)).save(os.path.join(ziel, f"{name}_height.png"))


def metall(ziel):
    rng = np.random.default_rng(11)
    gross, mittel, fein = rauschen(rng, 1, 9), rauschen(rng, 6, 60), rauschen(rng, 60, 400, 0.6)
    schliff = rauschen(rng, 40, 500, 0.4, 0.08)
    kratzer = stufe(rauschen(rng, 30, 300, 0.7, 0.05), 0.62, 0.85)
    alt = stufe(gross * 0.7 + mittel * 0.5, 0.02, 0.55)
    flecken = stufe(mittel * 0.7 + fein * 0.45 + gross * 0.3, 0.48, 0.72)
    f = misch([0.93, 0.74, 0.40], [0.66, 0.44, 0.21], alt)
    f = misch(f, [0.30, 0.36, 0.28], flecken * 0.7) * (1 + 0.05 * fein)[..., None]
    f = misch(f, [0.98, 0.84, 0.55], kratzer * 0.5)
    rau = 0.20 + 0.20 * alt + 0.38 * flecken + 0.05 * schliff + 0.10 * kratzer
    h = 0.10 * schliff + 0.2 * mittel - 0.5 * flecken - 0.4 * kratzer + 0.1 * fein
    sichern(ziel, "einstellungen_metall", f, h, rau, 1 - 0.75 * flecken, 1 - 0.25 * flecken, 1.1)


def kalk(ziel):
    rng = np.random.default_rng(12)
    gross, mittel, fein = rauschen(rng, 1, 8), rauschen(rng, 6, 50), rauschen(rng, 60, 420, 0.5)
    poren = stufe(rauschen(rng, 24, 160, 0.8), 0.42, 0.72)
    adern = 1 - stufe(np.abs(rauschen(rng, 1, 14, 1.6)), 0.0, 0.05)
    f = misch([0.66, 0.60, 0.51], [0.50, 0.45, 0.39], stufe(gross + 0.4 * mittel, -0.5, 0.6))
    f = misch(f, [0.74, 0.70, 0.62], adern * 0.35) * (1 + 0.07 * fein + 0.06 * mittel)[..., None]
    f *= (1 - 0.45 * poren)[..., None]
    h = 0.5 * mittel + 0.18 * fein - 1.1 * poren + 0.2 * gross
    sichern(ziel, "einstellungen_kalk", f, h, 0.74 + 0.10 * mittel + 0.1 * poren, 0 * h, 1 - 0.5 * poren, 1.3)


def alle(ziel):
    os.makedirs(ziel, exist_ok=True)
    metall(ziel)
    kalk(ziel)
