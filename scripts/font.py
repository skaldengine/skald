#!/usr/bin/env python3
"""Schrift eines Spiels aus einer TTF- oder OTF-Datei: python scripts/font.py Schrift.ttf games/meinspiel [--weight 500]
Schreibt font.png (Abstandsfeld) und font.json in den Ordner des Spiels. Braucht numpy, scipy und Pillow."""

import argparse, json, pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt

p = argparse.ArgumentParser()
p.add_argument("font")
p.add_argument("game")
p.add_argument("--weight", type=int, help="weight of a variable font, 400 is regular")
p.add_argument("--size", type=int, default=72, help="pixels per capital letter in the atlas")
a = p.parse_args()
aus = pathlib.Path(a.game)
if not (aus / "game.toml").exists():
    raise SystemExit(f"{aus} is not a game folder, game.toml is missing.")
ZEICHEN = (
    "ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜabcdefghijklmnopqrstuvwxyzäöüß"
    "ÀÁÂÃÅÆÇÈÉÊËÌÍÎÏÑÒÓÔÕØÙÚÛÝàáâãåæçèéêëìíîïñòóôõøùúûýÿŒœ"
    "0123456789.,:;!?-–—…/%+=()[]„“”\"'’‘«»_*#<>|·×•°&@\\¿¡→◆²"
)
F, S, W = 8, a.size, 2048  # erst achtfach größer zeichnen, dann verkleinern
R, X0, Y0, Y1 = 0.16, -0.17, -0.34, 1.44  # Reichweite des Abstands und Rand, in Versalhöhen


def lade(px):
    f = ImageFont.truetype(a.font, px)
    if a.weight:
        try:
            f.set_variation_by_axes([a.weight])
        except OSError:
            raise SystemExit(f"{a.font} is not a variable font, leave out --weight.")
    return f


f = lade(1000)
b = f.getbbox("H", anchor="ls")
f = lade(round(1000 * S * F / -b[1]))  # Versalhöhe = 1
leer = lambda c: f.getmask(c).getbbox() is None
fehlt = bytes(f.getmask("\uffff"))
zellen = []
h = int(np.ceil((Y1 - Y0) * S))
for c in ZEICHEN:
    if leer(c) or bytes(f.getmask(c)) == fehlt:
        continue
    w = f.getlength(c) / (S * F)
    bb = f.getbbox(c, anchor="ls")
    breit = max(w, bb[2] / (S * F)) + 0.34
    n = int(np.ceil(breit * S))
    im = Image.new("L", (n * F, h * F))
    ImageDraw.Draw(im).text((-X0 * S * F, Y1 * S * F), c, 255, font=f, anchor="ls")
    m = np.asarray(im) > 127
    d = (distance_transform_edt(~m) - distance_transform_edt(m)) / (S * F)
    d = d.reshape(h, F, n, F).mean((1, 3))
    zellen.append((c, w, np.clip(0.5 - d / (2 * R), 0, 1), n))
x = y = 0
ort = {}
for c, w, d, n in zellen:
    if x + n > W:
        x = 0
        y += h
    ort[c] = x, y
    x += n
H = int(np.ceil((y + h) / 64) * 64)
bild = np.zeros((H, W))
g = {}
for c, w, d, n in zellen:
    x, y = ort[c]
    bild[y : y + h, x : x + n] = d
    g[c] = dict(uv=[(x + 0.5) / W, (y + 0.5) / H, (x + n - 0.5) / W, (y + h - 0.5) / H], w=(n - 1) / S, adv=w)
Image.fromarray((bild * 255 + 0.5).astype(np.uint8)).save(aus / "font.png")
(aus / "font.json").write_text(
    json.dumps(
        dict(x0=X0 + 0.5 / S, y0=Y1 - 0.5 / S, h=(h - 1) / S, space=f.getlength(" ") / (S * F), glyphs=g),
        ensure_ascii=False,
    ),
    encoding="utf-8",
)
print(f"{len(g)} characters, {W}×{H} pixels, written to {aus}")
