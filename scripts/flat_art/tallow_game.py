"""Bilder von Dorf und Keller: python scripts/flat_art/tallow_game.py <Spielordner>"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

import folk
import grove as g
import hamlet as h
import loot
import tallow
import vermin
from cave import clip_text
from core import rgb, save_color
from glade import put, text
from vale import cells, shade


def save_shine(path, img):
    """Normalen mit Deckkraft: sie sagt, wie sehr der Boden glänzt"""
    data = np.rint(np.clip(img, 0, 1) * 63) * 255 / 63
    Image.fromarray(np.rint(data).astype(np.uint8), "RGBA").save(path, optimize=True)


def card(color, w, top, name, out):
    """Porträt aus dem Bild eines Wesens: Ausschnitt auf dunklem Grund, viermal so groß"""
    cut = color[top[1] : top[1] + w, top[0] : top[0] + w]
    y = np.linspace(0, 1, w)[:, None, None]
    back = rgb("26304e") * (1 - y) + rgb("121427") * y
    a = cut[..., 3:]
    k = 240 // w
    img = np.dstack([back * (1 - a) + cut[..., :3] * a, np.ones((w, w))])
    save_color(out / f"{name}.png", np.repeat(np.repeat(img, k, 0), k, 1))


def icon(color, wide, name, ui):
    """Bild für die Tasche: das Ding in der Mitte eines Quadrats, sechsmal so groß"""
    cut = color[:, :wide]
    ys, xs = np.nonzero(cut[..., 3] > 0.05)
    cut = cut[ys.min() : ys.max() + 1, xs.min() : xs.max() + 1]
    n = max(cut.shape[:2]) + 2
    img = np.zeros((n, n, 4))
    y, x = (n - cut.shape[0]) // 2, (n - cut.shape[1]) // 2
    img[y : y + cut.shape[0], x : x + cut.shape[1]] = cut
    save_color(ui / f"{name}.png", np.repeat(np.repeat(img, 6, 0), 6, 1))


def tiles(game):
    (game / "tiles").mkdir(parents=True, exist_ok=True)
    c, n = tallow.village()
    save_color(game / "tiles/tallow.png", c)
    save_shine(game / "tiles/tallow_n.png", n)
    text(game / "tiles/tallow.toml", tallow.VILLAGE)
    c, n = tallow.cellar()
    save_color(game / "tiles/vault.png", c)
    save_shine(game / "tiles/vault_n.png", n)
    text(game / "tiles/vault.toml", tallow.CELLAR)


def people(out, ui):
    pic, clips = folk.hero()
    put(out, "hero", shade(pic, 40, 40, (20, 31), 7, 2.6), cells(40, 40, (20, 31), clip_text(clips)))
    save_color(ui / "hero.png", folk.face("hero"))
    for name in ("marrit", "odo", "pim", "bram"):
        pic, clips = folk.folk(name)
        size = folk.PEOPLE[name].get("wide", folk.PEOPLE[name].get("size", 1))
        put(out, name, shade(pic, 40, 40, (20, 31), 7 * size, 2.6 * size), cells(40, 40, (20, 31), clip_text(clips)))
        save_color(ui / f"{name}.png", folk.face(name))
    for name, make, w, hi, foot, wide in (
        ("clerk", vermin.clerks, 32, 40, (16, 36), 6.5),
        ("coffer", vermin.coffers, 28, 32, (14, 29), 10),
        ("goose", vermin.geese, 28, 28, (13, 25), 5.5),
        ("collector", vermin.collectors, 64, 72, (32, 67), 17),
    ):
        pic, clips = make()
        put(out, name, shade(pic, w, hi, foot, wide, wide * 0.36), cells(w, hi, foot, clip_text(clips)))
        if name == "collector":
            card(pic[0], 40, (12, 0), name, ui)
        if name == "goose":
            card(pic[0], 20, (3, 1), name, ui)


def two(names):
    return "\n".join(f'[clip.{n}]\nframes = "{i}"' for i, n in enumerate(names))


def outside(out):
    for i, roof in enumerate(("red", "blue", "straw")):
        pic = h.pair(lambda lit, r=roof, s=i: h.house(r, lit, seed=s * 3 + 1, shop=r == "straw"))
        put(
            out,
            f"house_{roof}",
            shade(pic, 112, 112, (58, 107), 44, 6),
            cells(112, 112, (56, 108), two(("dark", "lit"))),
        )
    put(out, "beacon", shade(h.pair(h.beacon), 48, 88, (26, 82), 18, 6), cells(48, 88, (24, 83), two(("dark", "lit"))))
    put(out, "lamp", shade(h.pair(h.lamp), 20, 44, (11, 41), 6, 2), cells(20, 44, (10, 42), two(("dark", "lit"))))
    for name, pic, w, hi, foot, wide in (
        ("well", h.well(), 40, 48, (21, 41), 18),
        ("anvil", h.anvil(), 28, 28, (15, 23), 10),
        ("crate", h.crate(), 20, 24, (11, 21), 10),
        ("barrel", h.barrel(), 18, 26, (10, 23), 8),
        ("sign", h.sign(), 24, 28, (13, 25), 6),
    ):
        put(out, name, shade((*pic[:2], None), w, hi, foot, wide, wide * 0.36), f"foot = [{w // 2}, {foot[1]}]")
    put(out, "fence", (*h.fence()[:2], None), "foot = [8, 21]")
    put(out, "reeds", (*h.reeds()[:2], None), "foot = [12, 31]")
    put(out, "gate", (*h.gate()[:2], None), "foot = [36, 69]")
    for name, colors, seed in (("oak", g.GREEN, 1), ("elm", g.GREEN, 4), ("maple", g.AMBER, 2)):
        put(out, name, shade((*g.tree(colors, seed)[:2], None), 64, 80, (34, 76), 23, 8), "foot = [32, 76]")
    for name, a in (("bush", (g.GREEN, 1)), ("berries", (g.GREEN, 2, g.PINK))):
        put(out, name, shade((*g.bush(*a)[:2], None), 28, 24, (15, 21), 12, 4), "foot = [14, 21]")
    four = two("abcd")
    put(out, "grass", (*g.blades()[:2], None), cells(16, 16, (8, 15), four))
    put(out, "flowers", (*g.flowers()[:2], None), cells(16, 16, (8, 13), four))


def inside(out, ui):
    idle = {"idle": {"frames": "0-3", "speed": 8}}
    put(out, "candles", shade(loot.candles(), 24, 40, (13, 36), 8, 2.6), cells(24, 40, (12, 37), clip_text(idle)))
    desk = g.merge([loot.desk(k) for k in range(4)])
    put(out, "desk", shade(desk, 40, 36, (21, 32), 19, 4), cells(40, 36, (20, 33), clip_text(idle)))
    put(out, "shelf", (*g.merge([loot.shelf(s) for s in range(3)])[:2], None), cells(40, 48, (20, 45), two("abc")))
    put(out, "banner", (*loot.banner()[:2], None), "foot = [12, 38]")
    door = (*g.merge([loot.vault_door(), loot.vault_door(True)])[:2], None)
    put(out, "door", door, cells(56, 56, (28, 53), two(("shut", "open"))))
    put(out, "stairs", loot.stairs(), "foot = [24, 53]")
    chest = (*g.merge([loot.chest(), loot.chest(True)])[:2], None)
    put(out, "chest", shade(chest, 28, 28, (15, 24), 11, 3.4), cells(28, 28, (14, 25), two(("shut", "open"))))
    put(out, "heap", (*loot.heap()[:2], None), "foot = [16, 21]")
    put(out, "pillar", shade((*g.pillar(34, 2)[:2], None), 24, 48, (13, 44), 11, 4.5), "foot = [12, 45]")
    put(out, "coin", loot.coin(), cells(12, 12, (6, 9), clip_text({"idle": {"frames": "0-5", "speed": 10}})))
    for name, pic, foot in (
        ("spoon", loot.spoon(), (8, 13)),
        ("potion", loot.potion(), (8, 16)),
        ("key", loot.key(), (8, 16)),
    ):
        put(out, name, pic, f"foot = [{foot[0]}, {foot[1]}]")
        icon(pic[0], pic[0].shape[1], name, ui)
    light = loot.light()
    icon(light[0], 20, "light", ui)
    put(out, "light", light, cells(20, 24, (10, 20), clip_text({"idle": {"frames": "0-5", "speed": 8}})))
    put(out, "blot", loot.blot(), cells(16, 16, (8, 8), clip_text({"idle": {"frames": "0-3", "speed": 12}})))


def main(game):
    game = Path(game)
    for d in ("sprites", "ui"):
        (game / d).mkdir(parents=True, exist_ok=True)
    tiles(game)
    people(game / "sprites", game / "ui")
    outside(game / "sprites")
    inside(game / "sprites", game / "ui")


if __name__ == "__main__":
    main(sys.argv[1])
