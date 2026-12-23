"""Waffenstahl und Nussholz, gerechnet und kachelbar: brüniert mit Griffspuren und Kratzern, blank, geöltes Holz.
python art/labor/pvp/stahl.py"""

import os

import numpy as np
from PIL import Image

import mensch  # noqa: F401
from orte import ROOT

N = 1024
ZIEL = os.path.join(ROOT, "games", "labor", "textures")


def feld(r, lang, quer=None, potenz=1.0):
    """Kachelbares Rauschen um null mit der Wellenlänge `lang` (Bildpunkte), quer gestreckt wenn gegeben"""
    f = np.fft.fft2(r.standard_normal((N, N)))
    y, x = np.meshgrid(np.fft.fftfreq(N), np.fft.fftfreq(N), indexing="ij")
    q = np.sqrt((x * lang) ** 2 + (y * (quer or lang)) ** 2)
    a = np.real(np.fft.ifft2(f * np.exp(-((q * 1.6) ** (2 * potenz)))))
    return a / a.std()


def stufe(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def kratzer(r, zahl, lang, breit, winkel=None, streu=0.25):
    """Feine Striche mit offenem Anfang und Ende"""
    b = np.zeros((N, N))
    for _ in range(zahl):
        w = r.uniform(0, np.pi) if winkel is None else winkel + r.normal(0, streu)
        l = r.exponential(lang) + 12
        t = np.linspace(0, 1, int(l * 1.6))
        bug = r.normal(0, 0.08)
        x = r.uniform(0, N) + np.cos(w + bug * t) * l * t
        y = r.uniform(0, N) + np.sin(w + bug * t) * l * t
        s = r.uniform(0.25, 1) * np.sin(np.pi * t) ** 0.4
        for d in range(int(breit)):
            np.maximum.at(b, ((y + d).astype(int) % N, x.astype(int) % N), s)
    return b


def normale(h, stark):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * stark
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * stark
    n = np.stack([-dx, dy, np.ones_like(h)], -1)
    return n / np.linalg.norm(n, axis=-1, keepdims=True)


def schreibe(name, farbe, rauh, metall, h, stark, ao=None):
    s = lambda a: Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8))
    p = lambda k: os.path.join(ZIEL, "%s_%s.png" % (name, k))
    s(farbe).save(p("base"))
    s(normale(h, stark) * 0.5 + 0.5).save(p("norm"))
    ao = np.ones((N, N)) if ao is None else ao
    s(np.stack([ao, rauh, np.broadcast_to(metall, (N, N))], -1)).save(p("orm"))
    g = (h - h.min()) / (h.max() - h.min())
    s(g).save(p("height"))


def brueniert(r):
    gross, mittel, fein = feld(r, 260), feld(r, 60), feld(r, 7)
    ab = stufe(gross * 0.7 + mittel * 0.45 + fein * 0.12, 0.9, 1.9)
    k = kratzer(r, 520, 90, 1) * 0.8 + kratzer(r, 60, 260, 2) * 0.9
    k = np.clip(k, 0, 1)
    rost = stufe(feld(r, 90) * 0.6 + feld(r, 16) * 0.6, 1.7, 2.5)
    c = np.array([0.215, 0.225, 0.245]) * (1 + 0.10 * mittel[..., None] * 0.5 + 0.05 * fein[..., None])
    c = c + (np.array([0.50, 0.50, 0.49]) - c) * np.clip(ab * 0.55 + k * 0.75, 0, 1)[..., None]
    c = c + (np.array([0.30, 0.17, 0.09]) - c) * (rost * 0.75)[..., None]
    rauh = 0.36 + 0.05 * mittel + 0.03 * gross + 0.02 * fein - ab * 0.06 + k * 0.10 + rost * 0.4
    fett = stufe(feld(r, 130), 0.5, 1.6)
    h = -k * 0.8 + fein * 0.10 + rost * 0.5 * fein
    schreibe("pvp_brueniert", c, np.clip(rauh + fett * 0.12, 0.16, 0.95), 1 - rost * 0.8, h, 0.55)


def blank(r):
    gross, fein = feld(r, 220), feld(r, 6)
    zug = feld(r, 160, 2.2)
    k = np.clip(kratzer(r, 700, 120, 1, 0.0, 0.5) + kratzer(r, 40, 200, 2), 0, 1)
    fleck = stufe(feld(r, 70) * 0.7 + fein * 0.25, 1.2, 2.2)
    c = np.array([0.66, 0.65, 0.63]) * (1 + 0.05 * gross[..., None] + 0.035 * zug[..., None])
    c = c * (1 - 0.45 * fleck[..., None] * np.array([0.8, 0.95, 1.1])) * (1 - 0.18 * k[..., None])
    rauh = 0.30 + 0.05 * zug + 0.04 * gross + 0.25 * fleck + 0.10 * k
    schreibe("pvp_blank", c, np.clip(rauh, 0.14, 0.9), 1 - fleck * 0.35, zug * 0.12 - k * 0.5 + fein * 0.05, 0.6)


def nuss(r):
    """Geöltes Nussholz, die Maserung läuft in x"""
    y, x = np.meshgrid(np.arange(N) / N, np.arange(N) / N, indexing="ij")
    bug = feld(r, 420, 150) * 0.030 + feld(r, 200, 60) * 0.008
    ringe = np.sin((y + bug) * 2 * np.pi * 11) * 0.5 + 0.5
    ringe = ringe**1.8
    poren = stufe(feld(r, 34, 1.6), 1.25, 2.2) * (0.4 + 0.6 * ringe)
    faser = feld(r, 120, 2.6)
    fleck = feld(r, 200)
    hell, dunkel = np.array([0.42, 0.235, 0.125]), np.array([0.155, 0.075, 0.040])
    m = np.clip(0.62 - 0.42 * ringe + 0.09 * faser + 0.12 * fleck, 0, 1)[..., None]
    c = dunkel + (hell - dunkel) * m
    k = np.clip(kratzer(r, 130, 80, 1) + kratzer(r, 25, 160, 2), 0, 1)
    dell = stufe(feld(r, 40) + feld(r, 12) * 0.4, 2.3, 3.0)
    c = c * (1 - 0.6 * poren[..., None]) * (1 - 0.45 * dell[..., None])
    c = c + (np.array([0.46, 0.30, 0.19]) - c) * (k * 0.45)[..., None]
    griff = stufe(feld(r, 240), 0.2, 1.4)
    rauh = 0.46 + 0.25 * poren - 0.13 * griff + 0.03 * faser + 0.15 * k + 0.1 * dell
    schreibe("pvp_nuss", c, rauh, 0, -poren * 0.7 - k * 0.5 - dell * 1.2 + faser * 0.06, 0.8, 1 - 0.4 * poren)


if __name__ == "__main__":
    for i, f in enumerate((brueniert, blank, nuss)):
        f(np.random.RandomState(70 + i))
    b = [
        Image.open(os.path.join(ZIEL, "%s_base.png" % n)).resize((600, 600))
        for n in ("pvp_brueniert", "pvp_blank", "pvp_nuss")
    ]
    W = Image.new("RGB", (1800, 600))
    for i, x in enumerate(b):
        W.paste(x, (i * 600, 0))
    W.save(os.path.join(ROOT, "cache", "pvp_t.png"))
