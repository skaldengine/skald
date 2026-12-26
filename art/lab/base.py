import os
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import quiet  # noqa: E402, F401
from store import sets_inside_labor  # noqa: E402
from places import ROOT  # noqa: E402

LABOR, FINISHED = Path(ROOT, "tests", "lab"), Path(ROOT, "cache", "art")
SOUND = ["dodge", "boss_loud", "fire", "heal", "hero_loud", "swing", "clatter", "quest", "stomper"]
SOUND += ["hits_hero", "wind"]


def sets():
    return sorted(n for n in sets_inside_labor() if not (LABOR / "textures" / f"{n}_base.png").exists())


def sounds():
    found = lambda n: (LABOR / "sounds" / f"{n}.wav").exists() or (LABOR / "sounds" / f"{n}_1.wav").exists()
    return [n for n in SOUND if not found(n)]


def motions():
    texts = "\n".join(p.read_text(encoding="utf8") for o in ("anims", "moves") for p in (LABOR / o).glob("*.toml"))
    listen = re.findall(r'\bmotions? = (\[[^\]]*\]|"[^"]*")', texts)
    names = {n for listing in listen for n in re.findall(r'"(\w+)/', listing)}
    return sorted(n for n in names if not (LABOR / "motions" / f"{n}.skmo").exists())


def fetch(kind, name):
    form = {
        "textures": rf"{name}_(base|norm|orm|height|mask|alpha)\.png",
        "sounds": rf"{name}(_\d+)?\.wav",
        "motions": rf"{name}\.skmo",
    }[kind]
    folder = FINISHED / kind
    gives = [p for p in folder.iterdir() if re.fullmatch(form, p.name)] if folder.is_dir() else []
    for p in gives:
        target = LABOR / kind / p.name
        try:
            os.link(p, target)
        except OSError:
            shutil.copy2(p, target)
    return len(gives)


def compute_batch(name):
    from plants import TEX
    from textures import ALL, keep

    keep.OUT = str(LABOR / "textures")
    f = {**{f.__name__: f for f in ALL}, **TEX}.get(name)
    if f:
        f()
    return bool(f)


def compute_sound(name):
    import synth
    from sound import JOBS, job

    synth.OUT = LABOR / "sounds"
    return [job(k) for k in JOBS if re.fullmatch(rf"{name}(_\d+)?", k)]


if __name__ == "__main__":
    missing = [("textures", n, compute_batch) for n in sets()] + [("sounds", n, compute_sound) for n in sounds()]
    missing += [("motions", n, lambda _: False) for n in motions()]
    for kind in ("textures", "sounds", "motions"):
        (LABOR / kind).mkdir(exist_ok=True)
    opened = []
    for kind, name, compute in missing:
        if "--list" in sys.argv:
            print(kind, name)
        elif "--new" not in sys.argv and fetch(kind, name):
            print("linked", kind, name, flush=True)
        elif compute(name):
            print("computed", kind, name, flush=True)
        else:
            recipe = f"art/lab/animation/{name}.toml"
            found = kind == "motions" and Path(ROOT, recipe).exists()
            opened.append(f"skald --game lab import {recipe}" if found else f"no program for {name}")
    if opened:
        sys.exit("Still missing: " + "; ".join(opened))
