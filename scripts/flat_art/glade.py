"""Leuchtender Wald im gemalten Stil: python scripts/flat_art/glade.py <Spielordner> [Name …]
Schreibt sprites/ und tiles/glade.toml. Mit Namen nur diese Bilder."""

import sys
from pathlib import Path

import numpy as np

import plants
import relics
import spirit
import turf
import woods
from cave import clip_text
from core import save_color, save_glow, save_normal, save_ramp, sheet


def put(folder, name, three, extra=""):
    """Bild, Normalen und Leuchten mit ihrer Beschreibung"""
    color, normal, glow = three
    lines = []
    save_color(folder / f"{name}.png", color)
    if normal is not None:
        save_normal(folder / f"{name}_n.png", normal)
        lines.append(f'normal = "{name}_n"')
    if glow is not None:
        save_glow(folder / f"{name}_g.png", glow)
        lines.append(f'glow = "{name}_g"')
    text(folder / f"{name}.toml", "\n".join([*lines, extra]).strip() + "\n")


def text(path, t):
    path.write_text(t, encoding="utf8", newline="\n")


def row(frames):
    """Bilder einer Bewegung nebeneinander"""
    return tuple(None if frames[0][i] is None else sheet([f[i] for f in frames]) for i in range(3))


def strip(folder, name, picture, texels):
    save_ramp(folder / f"{name}.png", *picture)
    text(folder / f"{name}.toml", f"texels = {texels}\n")


def moon(folder):
    img = woods.moon(384)
    save_color(folder / "moon.png", img)
    text(folder / "moon.toml", "texels = 64\nfoot = [192, 192]\n")


def tiles(game):
    c, n = turf.sheets()
    save_color(game / "tiles/glade.png", c)
    save_normal(game / "tiles/glade_n.png", n)
    text(game / "tiles/glade.toml", turf.TILES)


def parts(game):
    out = game / "sprites"
    hero = "cell = [176, 176]\nfoot = [88, 168]\n" + clip_text(spirit.CLIPS)
    back = {"far": 26, "mid": 34, "near": 44}
    return {
        "tiles": lambda: tiles(game),
        "hero": lambda: put(out, "hero", spirit.sheets(), hero),
        "wisp": lambda: put(
            out, "wisp", row(plants.wisp()), 'cell = [96, 96]\nfoot = [48, 48]\n[clip.idle]\nframes = "0-7"\nspeed = 9'
        ),
        "beetle": lambda: put(
            out,
            "beetle",
            row(plants.beetle()),
            'cell = [128, 88]\nfoot = [62, 86]\n[clip.walk]\nframes = "0-5"\nspeed = 10',
        ),
        "bells": lambda: put(out, "bells", plants.bells()),
        "bells2": lambda: put(out, "bells2", plants.bells(9, 88, 124, 2)),
        "lamps": lambda: put(out, "lamps", plants.bells(7, 96, 150, 2, "ffd9a0 ff8a4a", "a0402a")),
        "caps": lambda: put(out, "caps", plants.caps()),
        "fern": lambda: put(out, "fern", plants.fern()),
        "fern2": lambda: put(out, "fern2", plants.fern(11, 176, 96)),
        "vine": lambda: put(out, "vine", plants.vine(), "foot = [32, 0]"),
        "vine2": lambda: put(out, "vine2", plants.vine(9, 64, 200, 2), "foot = [32, 0]"),
        "thorns": lambda: put(out, "thorns", plants.thorns(), "foot = [96, 74]"),
        "gate": lambda: put(out, "gate", relics.gate(), "foot = [168, 408]"),
        "raft": lambda: put(out, "raft", relics.raft(), "foot = [150, 16]"),
        "pillar": lambda: put(out, "pillar", relics.pillar(), "foot = [56, 292]"),
        "boulder": lambda: put(out, "boulder", relics.boulder(), "foot = [104, 118]"),
        "trunk": lambda: put(out, "trunk", relics.trunk(), "texels = 64\nfoot = [128, 544]"),
        "front": lambda: put(out, "front", relics.front(), "texels = 80\nfoot = [360, 0]"),
        "moon": lambda: moon(out),
        **{n: (lambda n=n, t=t: strip(out, n, woods.main(n), t)) for n, t in back.items()},
    }


def main(game, *names):
    all_ = parts(Path(game))
    (Path(game) / "tiles").mkdir(parents=True, exist_ok=True)
    for n in names or all_:
        all_[n]()
        print(n)


if __name__ == "__main__":
    main(*sys.argv[1:])
