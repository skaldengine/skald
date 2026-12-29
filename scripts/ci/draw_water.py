import re
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

GROUND = '[[object]]\nname = "ground"\nmodel = "plain"\npos = [0, -1, 0]\n'
POND = "pos = [0, 0, 0]\nsize = [20, 20]\nwaves = 0.3\n"
RIVER = [[0, 1.6, -40, 7], [1, 1.5, -9, 7], [1, -0.4, -8, 7], [0, -0.5, 12, 9]]
SCENES = {
    "dry": GROUND,
    "still": GROUND + "[[water]]\n" + POND,
    "under": GROUND + "[[water]]\npos = [0, 1, -11]\nsize = [27, 25]\nwaves = 0.4\nclear = 3\n",
    "runs": GROUND + "[[water]]\n" + POND.replace("[0, 0, 0]", "[0, 0.4, 0]") + "sim = { cell = 0.5 }\n",
    "swell": GROUND + "[[water]]\npos = [0, 0, 0]\nsize = [400, 400]\nswell = { height = 1, length = 30 }\n",
    "sea": "[[water]]\nwaves = 1\nsea = { wind = 9 }\n",
    "river": GROUND + f"[[water]]\nflow = 1.5\npath = {RIVER}\n",
}
VIEWS = {"under": ["--cam=0,0.6,-8", "--target=6,1.2,-14"]}


def write(game):
    start = (game / "scenes/start.toml").read_text("utf8")
    head = start[: re.search(r"^\[\[object\]\]", start, re.M).start()]
    for name, text in SCENES.items():
        height = 'height = "none"\n' if name == "sea" else ""
        (game / f"scenes/{name}.toml").write_text(f"{height}{head}{text}", "utf8")
        (game / f"scripts/{name}.luau").write_text("function tick() end\n", "utf8")


def draw(skald, game, name, out):
    picture, begin = out / f"{name}.png", time.monotonic()
    command = [skald, "shot", "--scene", name, *VIEWS.get(name, []), "--size", "320x180", "--quality", "low"]
    r = subprocess.run([*command, "--frames", "6", "-o", picture], cwd=game, capture_output=True, text=True)
    said = (r.stdout + r.stderr).strip()
    (out / f"{name}.log").write_text(said, "utf8")
    print(f"{name}: exit code {r.returncode}, {time.monotonic() - begin:.0f} s", flush=True)
    if r.returncode != 0:
        print("\n".join(said.splitlines()[-5:]))
        return None
    return np.asarray(Image.open(picture).convert("RGB"), dtype=float)


def main():
    skald, out = str(Path(sys.argv[1]).resolve()), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    subprocess.run([skald, "new", "pond", "--kind", "empty"], cwd=out, check=True, capture_output=True)
    game = next(p.parent for p in out.glob("**/pond/game.toml"))
    write(game)
    pictures = {name: draw(skald, game, name, out) for name in SCENES}
    wrong = [f"{name} was not drawn" for name, p in pictures.items() if p is None]
    dry = pictures["dry"]
    for name, p in pictures.items():
        if p is None or name == "dry":
            continue
        if p.std() < 3:
            wrong.append(f"{name} shows one colour only")
        if name != "under" and dry is not None and np.abs(p - dry).mean() < 1:
            wrong.append(f"{name} looks as if there was no water")
    print("\n".join(wrong) or "Every kind of water is drawn")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
