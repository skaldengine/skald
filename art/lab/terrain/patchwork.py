import argparse
import math
import random
import shutil
from pathlib import Path

GAME = Path(__file__).resolve().parents[3] / "tests/lab"
COLUMNS, LINES, STEP, FILES = 12, 10, 120, 8
STONES = ("rock0", "rock1", "rock2")


def middle(k):
    return ((k % COLUMNS - (COLUMNS - 1) / 2) * STEP, (k // COLUMNS - (LINES - 1) / 2) * STEP)


def strokes(dice, number):
    rows = []
    while len(rows) < number:
        x, z, way = dice.uniform(-950, 950), dice.uniform(-950, 950), dice.uniform(0, math.tau)
        for _ in range(60):
            rows.append(f"{x:.2f} {z:.2f} {dice.uniform(1.2, 3.5):.2f} {dice.uniform(0.4, 1):.2f}")
            way += dice.gauss(0, 0.12)
            x, z = x + math.cos(way) * 1.4, z + math.sin(way) * 1.4
    return rows[:number]


def patch(dice, k):
    lines = []
    for i in range(6):
        x, z = dice.uniform(-16, 16), dice.uniform(-16, 16)
        name = f'name = "patch_{k + 1:03}"\n' if i == 0 else ""
        lines.append(
            f'[[object]]\n{name}model = "{dice.choice(STONES)}"\npos = [{x:.2f}, 0, {z:.2f}]\n'
            f"rot = [{dice.uniform(0, 360):.0f}, 0, 0]\nground = true\n"
            'collider = { shape = "box", size = [0.5, 0.4, 0.5] }\n'
        )
    return "\n".join(lines)


def folder(name):
    path = GAME / name
    shutil.rmtree(path, ignore_errors=True)
    path.mkdir(parents=True)
    return path


def main():
    ask = argparse.ArgumentParser(description="Makes the many zones and the long landscape of the scene patchwork")
    ask.add_argument("--rows", type=int, default=160_000, help="dabs painted on the ground, 25 bytes each")
    rows = ask.parse_args().rows
    dice, land = random.Random(5), folder("lands/patchwork")
    for f in range(FILES):
        ground = ("earth", "rock")[f % 2]
        text = "\n".join(strokes(dice, rows // FILES))
        layer = f'[[layer]]\nname = "painted {f}"\nkind = "strokes"\nmode = "paint"\nground = "{ground}"\n'
        (land / f"painted_{f}.toml").write_text(f'{layer}rows = """\n{text}\n"""\n', "utf8", newline="\n")
    patches, zones = folder("scenes/patches"), []
    for k in range(COLUMNS * LINES):
        x, z = middle(k)
        (patches / f"p{k + 1:03}.toml").write_text(patch(dice, k), "utf8", newline="\n")
        zones.append(
            f'[[zone]]\nscene = "patches/p{k + 1:03}"\npos = [{x:g}, 0, {z:g}]\nsize = [40, 40]\nnear = 330\n'
        )
    (folder("scenes/patchwork") / "zones.toml").write_text("\n".join(zones), "utf8", newline="\n")
    size = sum(f.stat().st_size for f in land.iterdir()) / 1e6
    print(f"{len(zones)} zones, {size:.1f} MB of strokes")


if __name__ == "__main__":
    main()
