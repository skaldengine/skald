"""Legt einen Textursatz ab: Farbe, Normale, Verdeckung/Rauheit/Metall, Höhe"""

import os

import numpy as np
from PIL import Image

from orte import ROOT
from .muster import F

OUT = os.path.join(ROOT, "cache", "art", "textures")


def bild(a, pfad):
    """Neben die Datei schreiben und umbenennen: eine zweite Verknüpfung auf das alte Bild behält ihren Inhalt"""
    Image.fromarray(a).save(pfad + ".tmp", "PNG", compress_level=1)
    os.replace(pfad + ".tmp", pfad)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def save(name, T, col, h, rough, metal=0.0, size=1.0, depth=0.01, ao=1.0, mask=None, extra_n=None):
    """h: 0..1, depth: Höhenunterschied in Metern bei Kachelgröße `size`. Wer woandershin will, setzt speichern.OUT"""
    n = T.n
    h = np.broadcast_to(h, (n, n)).astype(F)
    k = depth / size * n / 2
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
    nx, ny = -gx, -gy
    if extra_n is not None:
        nx = nx + extra_n[0]
        ny = ny + extra_n[1]
    l = 1 / np.sqrt(nx * nx + ny * ny + 1)
    nx, ny = nx * l, ny * l
    # Verdeckung aus der Höhe auf mehreren Größen
    occ = 0
    for r, w in ((3, 0.8), (10, 0.9), (32, 0.8), (90, 0.5)):
        occ = occ + w * np.clip((T.blur(h, r) - h) * depth / size * 2048 / (r * 1.6), 0, 1)
    occ = np.clip(1 - occ * 0.75 * ao, 0.12, 1)
    os.makedirs(OUT, exist_ok=True)
    P = lambda s: os.path.join(OUT, f"{name}_{s}.png")
    to8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    full = lambda a: np.broadcast_to(np.asarray(a, F), (n, n))
    dith = np.random.RandomState(1).uniform(-0.5, 0.5, (n, n, 1)) / 255
    bild(to8(srgb(np.broadcast_to(col, (n, n, 3))) + dith), P("base"))
    bild(to8(np.stack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, np.ones_like(nx)], -1)), P("norm"))
    bild(to8(np.stack([occ, full(rough), full(metal)], -1)), P("orm"))
    bild(to8(h), P("height"))
    if mask is not None:
        bild(to8(full(mask)), P("mask"))
