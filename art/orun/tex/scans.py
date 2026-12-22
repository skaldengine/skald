"""Umgesetzte CC0-Scans: Rinde, Moos, Sinter, Leinen"""

import os

import numpy as np

import textures as X
from orte import ROOT
from sdf import F
from textures import srgb

FUND = os.path.join(ROOT, "cache", "fund")


def scan(name, ordner, tint=(1, 1, 1), rauh=(0.0, 1.0), saett=1.0, tiefe=1.0, n=2048):
    """Fertigen CC0-Scan in das Format der Maschine bringen"""
    from PIL import Image

    d = os.path.join(FUND, ordner)
    P = lambda s: os.path.join(X.OUT, name + "_" + s + ".png")
    f = os.listdir(d)
    such = lambda *k: os.path.join(d, next(a for a in f if any(q in a for q in k)))
    lade = lambda p, m: np.asarray(Image.open(p).convert(m).resize((n, n)), F) / 255
    c = lade(such("base", "_Color"), "RGB")
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    l = (c @ np.array([0.25, 0.65, 0.1], F))[..., None]
    c = np.clip((l + (c - l) * saett) * np.array(tint, F), 0, 1)
    N = lade(such("norm.jpg", "NormalDX"), "RGB")
    if any("arm" in a for a in f):
        a = lade(such("arm"), "RGB")
        ao, ro = a[..., 0], a[..., 1]
    else:
        ao, ro = lade(such("AmbientOcc"), "L"), lade(such("Rough"), "L")
    im = Image.open(such("height", "Displace"))
    hh = np.asarray(im.convert("F") if im.mode != "I;16" else im, F)
    hh = np.asarray(Image.fromarray(hh).resize((n, n)), F)
    hh = (hh - np.percentile(hh, 0.5)) / (np.percentile(hh, 99.5) - np.percentile(hh, 0.5))
    s8 = lambda q: (np.clip(q, 0, 1) * 255 + 0.5).astype(np.uint8)
    Image.fromarray(s8(srgb(c))).save(P("base"), compress_level=1)
    Image.fromarray(s8(N)).save(P("norm"), compress_level=1)
    Image.fromarray(s8(np.stack([ao, rauh[0] + (rauh[1] - rauh[0]) * ro, 0 * ro], -1))).save(P("orm"), compress_level=1)
    Image.fromarray(s8(hh)).save(P("height"), compress_level=1)


def o_wurzel():
    scan("o_wurzel", "bark_willow_02", (0.62, 0.56, 0.48), (0.05, 0.95), 0.75)


def o_moos():
    scan("o_moos", "Moss002", (0.62, 0.68, 0.50), (0.1, 1.0), 0.85)


def o_sinter():
    scan("o_sinter", "coral_fort_wall_01", (0.92, 0.90, 0.80), (0.0, 0.85), 0.6, n=1024)


def o_leinen():
    scan("o_leinen", "rough_linen", (0.40, 0.37, 0.30), (0.1, 0.95), 0.7, n=1024)
