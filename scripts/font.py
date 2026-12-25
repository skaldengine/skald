#!/usr/bin/env python3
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
folder = pathlib.Path(a.game)
if not (folder / "game.toml").exists():
    raise SystemExit(f"{folder} is not a game folder, game.toml is missing.")
SIGNS = (
    "ABCDEFGHIJKLMNOPQRSTUVWXYZÄÖÜabcdefghijklmnopqrstuvwxyzäöüß"
    "ÀÁÂÃÅÆÇÈÉÊËÌÍÎÏÑÒÓÔÕØÙÚÛÝàáâãåæçèéêëìíîïñòóôõøùúûýÿŒœ"
    "0123456789.,:;!?-–—…/%+=()[]„“”\"'’‘«»_*#<>|·×•°&@\\¿¡→◆²"
)
F, S, W = 8, a.size, 2048
R, X0, Y0, Y1 = 0.16, -0.17, -0.34, 1.44


def load(px):
    f = ImageFont.truetype(a.font, px)
    if a.weight:
        try:
            f.set_variation_by_axes([a.weight])
        except OSError:
            raise SystemExit(f"{a.font} is not a variable font, leave out --weight.")
    return f


f = load(1000)
b = f.getbbox("H", anchor="ls")
f = load(round(1000 * S * F / -b[1]))
blank = lambda c: f.getmask(c).getbbox() is None
missing = bytes(f.getmask("\uffff"))
cells = []
h = int(np.ceil((Y1 - Y0) * S))
for c in SIGNS:
    if blank(c) or bytes(f.getmask(c)) == missing:
        continue
    w = f.getlength(c) / (S * F)
    bb = f.getbbox(c, anchor="ls")
    wide = max(w, bb[2] / (S * F)) + 0.34
    n = int(np.ceil(wide * S))
    im = Image.new("L", (n * F, h * F))
    ImageDraw.Draw(im).text((-X0 * S * F, Y1 * S * F), c, 255, font=f, anchor="ls")
    m = np.asarray(im) > 127
    d = (distance_transform_edt(~m) - distance_transform_edt(m)) / (S * F)
    d = d.reshape(h, F, n, F).mean((1, 3))
    cells.append((c, w, np.clip(0.5 - d / (2 * R), 0, 1), n))
x = y = 0
place = {}
for c, w, d, n in cells:
    if x + n > W:
        x = 0
        y += h
    place[c] = x, y
    x += n
H = int(np.ceil((y + h) / 64) * 64)
sheet = np.zeros((H, W))
g = {}
for c, w, d, n in cells:
    x, y = place[c]
    sheet[y : y + h, x : x + n] = d
    g[c] = dict(uv=[(x + 0.5) / W, (y + 0.5) / H, (x + n - 0.5) / W, (y + h - 0.5) / H], w=(n - 1) / S, adv=w)
Image.fromarray((sheet * 255 + 0.5).astype(np.uint8)).save(folder / "font.png")
(folder / "font.json").write_text(
    json.dumps(
        dict(x0=X0 + 0.5 / S, y0=Y1 - 0.5 / S, h=(h - 1) / S, space=f.getlength(" ") / (S * F), glyphs=g),
        ensure_ascii=False,
    ),
    encoding="utf-8",
)
print(f"{len(g)} characters, {W}×{H} pixels, written to {folder}")
