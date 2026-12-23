"""Höhle im Pixelstil: python scripts/flat_art/cave.py <Spielordner>. Schreibt sprites/cave/ und tiles/cave.toml."""

import sys
from pathlib import Path

import numpy as np

import hero
import props
import rock
import ruins
from core import paste, ramp, save

FAR = ramp("0d1026 12183a 1a2550 264070")
MID = ramp("080a1a 0c1130 131b42 1c2c58")


def put(folder, name, three, extra=""):
    """Bild mit seiner Beschreibung schreiben"""
    lines = []
    for img, end in zip(three, ("", "_n", "_g")):
        if img is not None:
            save(folder / f"{name}{end}.png", img)
            if end:
                lines.append(f'{"normal" if end == "_n" else "glow"} = "{name}{end}"')
    (folder / f"{name}.toml").write_text("\n".join(lines + [extra]).strip() + "\n", encoding="utf8", newline="\n")


def clip_text(clips):
    out = []
    for n, c in clips.items():
        out.append(f"[clip.{n}]")
        for k, v in c.items():
            t = "true" if v is True else f'"{v}"' if isinstance(v, str) else v
            if isinstance(v, dict):
                t = "{ " + ", ".join(f'{a} = "{b}"' for a, b in v.items()) + " }"
            out.append(f"{k} = {t}")
    return "\n".join(out)


def tiles(folder):
    """Alle Kacheln in einem Bogen"""
    S, (w, h) = 16, (12, 8)
    color, normal = np.zeros((h * S, w * S, 4)), np.zeros((h * S, w * S, 4)) + [0.5, 0.5, 1, 1]

    def at(x, y, pair):
        for img, part in zip((color, normal), pair):
            if part is not None:
                img[y * S : y * S + part.shape[0], x * S : x * S + part.shape[1]] = part

    at(0, 0, rock.block(rock.ROCK, rock.MOSS, 1))
    at(2, 0, rock.inside(rock.ROCK, 4, 1))
    at(6, 0, rock.wall(rock.WALL, 4, 2))
    at(10, 0, rock.broken(rock.WALL, 2))
    at(0, 3, rock.ramps(rock.ROCK, rock.MOSS, 1))
    at(2, 4, rock.planks(rock.WOOD, 3))
    at(5, 4, (rock.tufts(rock.MOSS, 5, 6), None))
    save(folder / "cave.png", color)
    save(folder / "cave_n.png", normal)
    (folder / "cave.toml").write_text(TILES, encoding="utf8", newline="\n")


TILES = """# Cave with moss. The picture was made with code, see scripts/flat_art in the repository of Skald.
normal = "cave_n"
size = 16

[tile.rock]
key = "#"
at = [0, 0]
auto = "blob" # corners and edges from 2 x 3 tiles
fill = { at = [2, 0], size = [4, 4] }
joins = ["up", "down"]
solid = true
[[tile.rock.deco]]
near = "?.?/###/???"
at = [[5, 4], [6, 4], [7, 4], [8, 4], [9, 4], [10, 4]]
offset = [0, 1]
chance = 0.7
sway = 0.05

[tile.up]
key = "/"
at = [0, 3]
joins = ["rock"]
solid = "/"

[tile.down]
key = "\\\\"
at = [1, 3]
joins = ["rock"]
solid = "\\\\"

[tile.plank]
key = "="
at = [3, 4]
solid = true
one_way = true
[[tile.plank.rule]]
near = "???/.##/???"
at = [[2, 4]]
[[tile.plank.rule]]
near = "???/##./???"
at = [[4, 4]]

[tile.wall]
key = "%"
at = [10, 0]
auto = "blob" # broken stones at its end
fill = { at = [6, 0], size = [4, 4] }
"""


def main(game):
    game = Path(game)
    out = game / "sprites" / "cave"
    (c, n, g), clips = hero.build()
    put(out, "hero", (c, n, g), "cell = [32, 32]\nfoot = [16, 31]\n" + clip_text(clips))
    put(out, "lantern", props.lantern(), "foot = [6, 0]")
    for i in range(3):
        put(out, f"crystal_{i + 1}", props.crystals(i + 3, *((30, 26, 6), (20, 18, 4), (38, 36, 8))[i]))
        put(out, f"vines_{i + 1}", props.vines(i + 1, 24, (48, 34, 64)[i]), "foot = [12, 0]")
    put(out, "mushrooms", props.mushrooms(3))
    put(out, "ember", props.ember(), 'cell = [12, 12]\nfoot = [6, 6]\n[clip.idle]\nframes = "0-7"\nspeed = 10')
    put(out, "crate", props.crate())
    put(out, "link", props.link())
    put(out, "statue", props.statue())
    put(out, "far", props.far(480, 270, FAR, 4, 0.8, 54, 0.45))
    put(out, "mid", props.far(560, 270, MID, 9, 0.9, 90, 0.35))
    put(out, "city", ruins.city(480, 200, FAR, 5, 0.5, 0.55, 0.22))
    put(out, "gate", ruins.gate(rock.ROCK, 3))
    put(out, "pane", ruins.pane())
    put(out, "shaft", props.shaft())
    tiles(game / "tiles")


if __name__ == "__main__":
    main(sys.argv[1])
