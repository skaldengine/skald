"""Einschusslöcher: drei Farbsätze mit Ausschnitt und je eine flache Scheibe, y zeigt von der Wand weg.
python art/labor/pvp/loecher.py"""

import os

import numpy as np
from PIL import Image

import mensch  # noqa: F401
from orte import ROOT
import skraw

N = 256
MITTE = (np.arange(N) + 0.5) / N * 2 - 1
X, Y = np.meshgrid(MITTE, MITTE)
RAD, WINKEL = np.sqrt(X * X + Y * Y), np.arctan2(Y, X)


def welle(r, zahl, stark):
    """Unregelmäßiger Rand: Summe von Wellen um den Kreis"""
    return sum(stark / (k**0.8) * np.sin(k * WINKEL + r.uniform(0, 7)) for k in range(2, zahl))


def rausch(r, lang):
    f = np.fft.fft2(r.standard_normal((N, N)))
    y, x = np.meshgrid(np.fft.fftfreq(N), np.fft.fftfreq(N), indexing="ij")
    a = np.real(np.fft.ifft2(f * np.exp(-(((x * x + y * y) * lang * lang) * 2.5))))
    return a / a.std()


def stufe(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def schreibe(name, farbe, deckt, rauh, metall, h, stark):
    ziel = os.path.join(ROOT, "games", "labor", "textures", name)
    s = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    s(np.concatenate([farbe, deckt[..., None]], -1)).save(ziel + "_base.png")
    dx, dy = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * stark, (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * stark
    n = np.stack([-dx, dy, np.ones_like(h)], -1)
    s(n / np.linalg.norm(n, axis=-1, keepdims=True) * 0.5 + 0.5).save(ziel + "_norm.png")
    ao = 1 - 0.8 * stufe(-h, 0.1, 0.9)
    s(np.stack([ao, np.broadcast_to(rauh, h.shape), np.broadcast_to(metall, h.shape)], -1)).save(ziel + "_orm.png")
    s((h - h.min()) / (h.max() - h.min())).save(ziel + "_height.png")


def scheibe(name, gross):
    """Achteck, das den Ausschnitt trägt"""
    w = np.arange(8) * np.pi / 4 + np.pi / 8
    p = np.concatenate([[[0, 0, 0]], np.stack([np.cos(w), 0 * w, np.sin(w)], 1) * 1.02])
    uv = p[:, [0, 2]] * 0.5 + 0.5
    t = np.array([[0, 1 + (i + 1) % 8, 1 + i] for i in range(8)])
    n = np.tile([0.0, 1.0, 0.0], (9, 1))
    ziel = os.path.join(ROOT, "games", "labor", "models", name + ".skraw")
    skraw.write(ziel, [skraw.Part(name, p * gross / 2, n, t, np.clip(uv, 0, 1))])


def stein():
    r = np.random.RandomState(3)
    g = rausch(r, 14)
    rand = 0.60 + welle(r, 15, 0.16) + g * 0.035
    loch = 0.17 + welle(r, 9, 0.03)
    tiefe = np.where(RAD < loch, -1.0, -0.62 * (1 - stufe(RAD, loch, rand)) + g * 0.05)
    staub = 1 - stufe(RAD, 0.25, 0.75)
    c = np.array([0.62, 0.59, 0.54]) * (0.86 + 0.10 * g[..., None] + 0.12 * staub[..., None])
    c = c * (0.10 + 0.90 * stufe(RAD, loch * 0.8, loch * 1.5))[..., None]
    schreibe("pvp_loch_stein", c, (RAD < rand).astype(float), 0.92, 0.0, tiefe, 5.0)


def metall():
    r = np.random.RandomState(5)
    g = rausch(r, 8)
    rand = 0.66 + welle(r, 12, 0.12) + g * 0.05
    loch = 0.30 + welle(r, 7, 0.035)
    wulst = np.exp(-(((RAD - loch - 0.06) / 0.07) ** 2))
    tiefe = np.where(RAD < loch, -1.0, wulst * 0.6 - 0.35 * (1 - stufe(RAD, loch, 0.62)))
    blank = np.array([0.62, 0.61, 0.60]) * (0.85 + 0.12 * g[..., None])
    russ = stufe(RAD, 0.42, rand)[..., None]
    c = blank * (1 - 0.72 * russ)
    c = c * (0.03 + 0.97 * stufe(RAD, loch * 0.96, loch * 1.08))[..., None]
    schreibe(
        "pvp_loch_metall",
        c,
        (RAD < rand).astype(float),
        0.34 + 0.4 * russ[..., 0],
        1.0 - 0.7 * russ[..., 0],
        tiefe,
        4.0,
    )


def holz():
    r = np.random.RandomState(8)
    g, f = rausch(r, 10), rausch(r, 5)
    # Splitter längs der Faser
    lang = np.sqrt((X * 0.62) ** 2 + (Y * 1.45) ** 2)
    rand = 0.50 + welle(r, 18, 0.10) + 0.10 * np.sin(Y * 60 + g) + f * 0.03
    loch = 0.17 + welle(r, 8, 0.03)
    tiefe = np.where(RAD < loch, -1.0, -0.45 * (1 - stufe(lang, loch, rand)) + 0.10 * np.sin(Y * 90 + g * 1.5))
    c = np.array([0.66, 0.50, 0.33]) * (0.85 + 0.10 * np.sin(Y * 90 + g * 1.5) + 0.07 * f)[..., None]
    c = c * (0.05 + 0.95 * stufe(RAD, loch * 0.8, loch * 1.5))[..., None]
    schreibe("pvp_loch_holz", c, ((lang < rand) & (RAD < 0.97)).astype(float), 0.85, 0.0, tiefe, 4.0)


if __name__ == "__main__":
    for f, n, g in ((stein, "stein", 0.085), (metall, "metall", 0.034), (holz, "holz", 0.055)):
        f()
        scheibe("pvp_loch_" + n, g)
