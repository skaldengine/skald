import glob
import os
import shutil
import subprocess
import tomllib

from places import ROOT

COLUMNS = "x y z yaw pitch roll scale variation"
KEY = dict(
    x=("pos", 0), y=("pos", 1), z=("pos", 2), yaw=("rot", 0), pitch=("rot", 1), roll=("rot", 2),
    scale_x=("scale", 0), scale_y=("scale", 1), scale_z=("scale", 2),
)  # fmt: skip


def program():
    built = os.path.join(ROOT, "target", "release", "skald" + (".exe" if os.name == "nt" else ""))
    return os.environ.get("SKALD") or (built if os.path.exists(built) else shutil.which("skald") or "skald")


def files(game, name):
    folder = os.path.join(game, "scenes", name)
    parts = [p.replace("\\", "/") for p in glob.glob(folder + "/**/*.toml", recursive=True)]
    return [os.path.join(game, "scenes", name + ".toml"), *sorted(parts)]


def tables(game, name, art):
    for d in files(game, name):
        with open(d, "rb") as f:
            yield from tomllib.load(f).get(art, [])


def lines(place):
    head = {k: v for k, v in place.items() if k not in ("columns", "rows")}
    columns = place.get("columns", COLUMNS).split()
    for z in place.get("rows", "").splitlines():
        values = z.split("#")[0].split()
        if not values:
            continue
        e = dict(head, pos=[0.0] * 3, rot=list(head.get("rot", [0.0] * 3)))
        if any(s.startswith("scale_") for s in columns):
            e["scale"] = [1.0] * 3
        for s, w in zip(columns, values):
            if s in KEY:
                k, i = KEY[s]
                e[k][i] = float(w)
            else:
                e[s] = w if s == "model" else float(w)
        yield e


def things(game, name):
    yield from tables(game, name, "entity")
    for place in tables(game, name, "place"):
        yield from lines(place)


def models(game, name):
    litter = {m for s in tables(game, name, "scatter") for m in s.get("models", [])}
    return litter | {e["model"] for e in things(game, name) if e.get("model")}


def emit(game, name, text, part=None, other=()):
    folder = os.path.join(game, "scenes", name)
    main = folder + ".toml"
    if part:
        target = os.path.join(folder, part + ".toml")
        way = [target, os.path.join(folder, part)]
    else:
        target = main
        own = lambda p: os.path.splitext(os.path.basename(p))[0] not in other
        way = [p for p in glob.glob(folder + "/*") if own(p)]
    for p in way:
        if os.path.isdir(p):
            shutil.rmtree(p)
        elif os.path.exists(p):
            os.remove(p)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    with open(target, "w", encoding="utf8", newline="\n") as f:
        f.write(text)
    call = [program(), "--game", os.path.abspath(game), "scene", "--scene", name, "split"]
    subprocess.run(call, cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
