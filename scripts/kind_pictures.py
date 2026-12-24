"""Takes the pictures of the kinds of games for the editor's window "New project":
python scripts/kind_pictures.py [kind ...]

Creates each kind in a temporary folder, takes one picture and stores it, small, as
crates/skald-start/games/<kind>/kind.jpg. Needs a graphics card. SKALD: the program, default target/release/skald"""

import os, subprocess, sys, tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
GAMES = ROOT / "crates/skald-start/games"
SKALD = str(Path(os.environ.get("SKALD", ROOT / "target/release/skald")).resolve())
SIZE = (480, 270)
# Seconds until the title is gone and something happens, and a better view than the first one
AT = {
    "arena": 27.9,
    "football": 9,
    "factory": 14,
    "racing": 4,
    "rhythm": 4.5,
    "platformer2d": 6,
    "topdown2d": 6,
    "metroidvania": 9,
    "rpg2d": 5,
}
VIEW = {
    "topdown": ["--cam", "3.4,2.4,6.4", "--target=-0.6,1.0,1.4", "--fov", "46"],
}
# Somebody has to choose Play and to take part: a bot does
BOT = {"arena": "play", "football": "play", "metroidvania": "play", "rpg2d": "play"}


def take(kind, folder):
    subprocess.run([SKALD, "new", kind, "--kind", kind], cwd=folder, check=True, stdout=subprocess.DEVNULL)
    out = folder / f"{kind}.png"
    call = [SKALD, "shot", "--at", str(AT.get(kind, 5)), "--size", "1920x1080", "-o", str(out), *VIEW.get(kind, [])]
    if kind in BOT:
        at, film = AT[kind], folder / f"{kind}_film"
        call = [SKALD, "film", "--bot", BOT[kind], "--from", str(at), "--to", str(at + 0.1), "-o", str(film)]
    subprocess.run(call, cwd=folder / kind, check=True, stdout=subprocess.DEVNULL)
    if kind in BOT:
        out = sorted(film.glob("*.png"))[-1]
    to = GAMES / kind / "kind.jpg"
    Image.open(out).convert("RGB").resize(SIZE, Image.LANCZOS).save(to, quality=86, optimize=True)
    print(f"{to.relative_to(ROOT)}: {to.stat().st_size / 1000:.0f} KB")


def main():
    kinds = sys.argv[1:] or sorted(p.parent.name for p in GAMES.glob("*/kind.toml"))
    with tempfile.TemporaryDirectory(prefix="skald-kinds-") as d:
        for k in kinds:
            take(k, Path(d))


main()
