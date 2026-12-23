"""Beschriftete Flächen der Strecke als ein Bild von 2048²: Bremstafeln, Banden, Nummern der Boxen. Alle Namen sind
erfunden. `PLACE` nennt für umfeld.py, wo was steht (x, y, breit, hoch in Bildpunkten). Dazu der Beton."""

import os
import numpy as np
from PIL import Image, ImageDraw, ImageFont

from flaechen import TO, noise, save, slope

N = 2048
FONT = os.path.join(TO, "..", "fonts", "fahrzeug_barlow.ttf")
INK, WHITE, RED, BLUE, YELLOW = (18, 20, 24), (236, 236, 232), (188, 26, 22), (22, 54, 128), (242, 184, 24)
BANDS = [
    ("KESTREL", WHITE, BLUE),
    ("HALDEN OIL", INK, YELLOW),
    ("NORDWIND", BLUE, WHITE),
    ("SKALD", WHITE, RED),
    ("BRANT TYRES", YELLOW, INK),
    ("FOOTHILL RING", WHITE, (24, 92, 58)),
]
PLACE = {f"band{i}": (0, i * 170, N, 170) for i in range(len(BANDS))}
PLACE |= {f"brake{n}": (i * 256, 1024, 256, 384) for i, n in enumerate((150, 100, 50))}
PLACE |= {f"box{n}": (768 + n * 128, 1024, 128, 128) for n in range(8)}
PLACE |= {"title": (0, 1408, N, 200), "check": (0, 1608, N, 128), "panes": (768, 1152, 512, 256)}
PLACE |= {"rent": (1280, 1152, 768, 256)}


def fit(d, text, box, ink, share=0.72):
    x, y, w, h = box
    size = int(h * share)
    while True:
        f = ImageFont.truetype(FONT, size)
        a = d.textbbox((0, 0), text, font=f)
        if a[2] - a[0] < w * 0.9 or size < 10:
            break
        size -= 4
    d.text((x + w / 2 - (a[0] + a[2]) / 2, y + h / 2 - (a[1] + a[3]) / 2), text, font=f, fill=ink)


def signs():
    im = Image.new("RGB", (N, N), WHITE)
    d = ImageDraw.Draw(im)
    for i, (text, ink, back) in enumerate(BANDS):
        x, y, w, h = PLACE[f"band{i}"]
        d.rectangle((x, y, x + w, y + h), fill=back)
        # Zweimal nebeneinander, dazwischen ein schräger Balken
        for k in range(2):
            fit(d, text, (x + k * w // 2, y, w // 2, h), ink)
        m = x + w // 2
        d.polygon([(m - 26, y + h), (m - 2, y), (m + 26, y), (m + 2, y + h)], fill=ink)
    for n in (150, 100, 50):
        x, y, w, h = PLACE[f"brake{n}"]
        d.rectangle((x, y, x + w, y + h), fill=WHITE)
        for k in range(n // 50):
            top = y + h - 60 - k * 62
            d.polygon([(x, top + 40), (x + w, top), (x + w, top + 34), (x, top + 74)], fill=RED)
        fit(d, str(n), (x, y + 12, w, 170), INK, 0.95)
    for n in range(8):
        x, y, w, h = PLACE[f"box{n}"]
        d.rectangle((x, y, x + w, y + h), fill=BLUE)
        fit(d, str(n + 1), (x, y, w, h), WHITE, 0.9)
    x, y, w, h = PLACE["title"]
    d.rectangle((x, y, x + w, y + h), fill=INK)
    fit(d, "FOOTHILL RING", (x, y, w, h), WHITE, 0.8)
    x, y, w, h = PLACE["check"]
    for i in range(w // 32):
        for j in range(h // 32):
            d.rectangle((x + i * 32, y + j * 32, x + i * 32 + 31, y + j * 32 + 31), fill=INK if (i + j) % 2 else WHITE)
    # Fenster des Kontrollraums, von innen schwach erhellt
    x, y, w, h = PLACE["panes"]
    d.rectangle((x, y, x + w, y + h), fill=(30, 36, 42))
    # Rolltor
    x, y, w, h = PLACE["rent"]
    for k in range(0, h, 16):
        d.rectangle((x, y + k, x + w, y + k + 12), fill=(196, 198, 198))
        d.rectangle((x, y + k + 12, x + w, y + k + 16), fill=(120, 122, 124))
    a = np.asarray(im).astype(np.float32) / 255
    # Wetter: Schmutz läuft herunter, die Farbe ist nicht überall gleich satt
    dirt = np.repeat(noise(N, 40, 3, 3).mean(0)[None], N, 0) * 0.5 + noise(N, 9, 5, 6) * 0.5
    a = a * (0.80 + 0.26 * dirt)[..., None]
    one = np.ones((N, N))
    rough = 0.42 + 0.35 * noise(N, 12, 7, 5)
    save("schilder", a, (one * 0, one * 0), rough, one * 0)


def concrete(n=2048):
    """Schalungsbeton: feines Korn, wolkige Flecken, Wasserspuren, wenige Poren"""
    r = np.random.default_rng(4)
    big, fine = noise(n, 5, 11, 7), noise(n, 256, 12, 3)
    run = np.repeat(noise(n, 48, 13, 4).mean(0)[None], n, 0)
    run = (run - run.min()) / np.ptp(run)
    pores = np.zeros((n, n))
    y, x = np.mgrid[-6:7, -6:7]
    for px, py, s in zip(r.integers(0, n, 900), r.integers(0, n, 900), r.uniform(0.8, 3.2, 900) ** 1.2):
        at = np.ix_((py + y[:, 0]) % n, (px + x[0]) % n)
        pores[at] = np.maximum(pores[at], np.clip(1.4 - np.hypot(x, y) / s, 0, 1))
    h = 0.6 + 0.10 * (big - 0.5) + 0.10 * (fine - 0.5) - 0.5 * pores
    tone = 0.46 * (0.74 + 0.52 * big) * (0.90 + 0.2 * fine) * (0.86 + 0.24 * run) * (1 - 0.45 * pores)
    base = np.dstack([tone * 1.02, tone, tone * 0.955])
    save("beton", base, slope(h, 3.0), 0.86 + 0.12 * (big - 0.5), one_metal(n), 1 - 0.6 * pores, h)


def one_metal(n):
    return np.zeros((n, n))


def numbers(n=512):
    """Startnummern: runder weißer Grund, die Zahl fast so hoch wie er"""
    one = np.ones((n, n))
    for text in ("7", "22", "31", "46", "58", "93"):
        im = Image.new("RGB", (n, n), WHITE)
        d = ImageDraw.Draw(im)
        fit(d, text, (n * 0.06, 0, n * 0.88, n), INK, 0.86 if len(text) == 1 else 0.74)
        d.ellipse((7, 7, n - 8, n - 8), outline=INK, width=9)
        a = np.asarray(im).astype(np.float32) / 255
        save("zahl" + text, a, (0 * one, 0 * one), 0.45 * one, 0 * one)


if __name__ == "__main__":
    signs()
    numbers()
    concrete()
