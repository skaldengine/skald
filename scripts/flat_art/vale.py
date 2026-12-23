"""Pixelwelt von schräg oben: python scripts/flat_art/vale.py <Spielordner>. Schreibt sprites/ und tiles/vale.toml"""

import sys
from pathlib import Path

import numpy as np

import grove as g
import keeper
import meadow
from cave import clip_text
from core import grid, image, over, rgb, save_color, save_normal
from glade import put, text

ROYAL = "2a1440 5a2470 9a3f9c dc7fc4 ffe0f4"


def cells(w, h, foot, clips=""):
    return f"cell = [{w}, {h}]\nfoot = [{foot[0]}, {foot[1]}]\n{clips}"


def shade(three, w, h, foot, a, b, dark=0.42):
    """Weicher Fleck am Boden unter jedem Bild des Bogens"""
    color = three[0]
    x, y = grid(color.shape[1], color.shape[0])
    d = ((x % w - foot[0]) / a) ** 2 + ((y % h - foot[1] + 1) / b) ** 2
    low = image(np.zeros(color.shape[:2] + (3,)) + rgb("0a1030"), np.where(d < 1, dark, 0))
    return over(low, color), *three[1:]


def main(game):
    out = Path(game) / "sprites"
    (Path(game) / "tiles").mkdir(parents=True, exist_ok=True)
    c, n = meadow.build()
    save_color(Path(game) / "tiles/vale.png", c)
    save_normal(Path(game) / "tiles/vale_n.png", n)
    text(Path(game) / "tiles/vale.toml", meadow.TOML)
    pic, clips = keeper.build()
    put(
        out,
        "hero",
        shade(pic, keeper.W, keeper.H, keeper.FOOT, 7, 3),
        cells(keeper.W, keeper.H, keeper.FOOT, clip_text(clips)),
    )
    hop = clip_text({"idle": {"frames": "0-3", "speed": 6}, "hop": {"frames": "4-7", "speed": 9, "once": True}})
    put(out, "slime", shade(keeper.slime(), 24, 24, (12, 21), 8, 3), cells(24, 24, (12, 21), hop))
    put(out, "king", shade(keeper.slime(2.5, ROYAL, "f07fe0"), 60, 60, (30, 56), 20, 7), cells(60, 60, (30, 57), hop))
    for name, colors, seed in (("oak", g.GREEN, 1), ("elm", g.GREEN, 4), ("maple", g.AMBER, 2), ("cherry", g.PINK, 3)):
        put(out, name, shade((*g.tree(colors, seed)[:2], None), 64, 80, (34, 76), 23, 8), "foot = [32, 76]")
    for name, a in (("bush", (g.GREEN, 1)), ("berries", (g.GREEN, 2, g.PINK)), ("bush_red", (g.AMBER, 3))):
        put(out, name, shade((*g.bush(*a)[:2], None), 28, 24, (15, 21), 12, 4), "foot = [14, 21]")
    four = "\n".join(f'[clip.{n}]\nframes = "{i}"' for i, n in enumerate("abcd"))
    put(out, "grass", (*g.blades()[:2], None), cells(16, 16, (8, 15), four))
    put(out, "flowers", (*g.flowers()[:2], None), cells(16, 16, (8, 13), four))
    put(out, "pillar", shade((*g.pillar()[:2], None), 24, 48, (13, 44), 11, 4.5), "foot = [12, 45]")
    put(out, "stump", shade((*g.pillar(16, 3, True)[:2], None), 24, 48, (13, 44), 11, 4.5), "foot = [12, 45]")
    put(out, "lantern", shade(g.lantern(), 20, 32, (11, 29), 8.5, 3), "foot = [10, 30]")
    put(
        out,
        "crystal",
        shade(g.crystal(), 16, 24, (8, 22), 4, 1.6),
        cells(16, 24, (8, 22), clip_text({"idle": {"frames": "0-5", "speed": 7}})),
    )
    put(out, "shrine", g.shrine(), "foot = [48, 34]")
    put(out, "pot", shade((*g.pot()[:2], None), 16, 18, (8, 16), 7, 2.4), "foot = [8, 17]")


if __name__ == "__main__":
    main(sys.argv[1])
