"""Modelle und Texturen des Lagers für das Labor: Kopien aus Winterwacht und der Klamm unter eigenem Namen.
Jedes Material bekommt den Vorsatz story_, damit sich keine zwei Themen in die Quere kommen.
python art/labor/story/models.py"""
import json
import re
import shutil
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "games/labor"
FROM = [ROOT / "cache/art", ROOT / "games/klamm"]
MODELS = {
    "terrain": "ground", "mountains": "mountains", "campfire": "campfire", "sitzstamm": "bench", "woodpile": "woodpile",
    "buendel": "bundle", "fallen_log": "trunk", "kiefer0": "pine0", "kiefer1": "pine1", "kiefer2": "pine2",
    "kiefer3": "pine3", "rock0": "rock0", "rock1": "rock1", "rock2": "rock2", "grass0": "grass0", "schale": "beacon",
    "mauer1": "wall1", "mauer2": "wall2", "pfeiler1": "pillar", "kiste": "chest", "handlaterne": "lantern",
    "karren": "cart", "wanderer": "hero", "held": "keeper", "schild0": "shield",
}


def find(sub):
    return next((d / sub for d in FROM if (d / sub).exists()), None)


def main():
    names, sets = set(), set()
    (OUT / "models").mkdir(exist_ok=True)
    for old, new in MODELS.items():
        src, to = find(f"models/{old}.skraw"), OUT / f"models/story_{new}.skraw"
        if src is None:
            print(f"{old} fehlt")
            continue
        with open(src, "rb") as f:
            sign, n = f.read(4), struct.unpack("<I", f.read(4))[0]
            head = f.read(n)
            j = json.loads(head)
            names.update(j["materials"])
            if to.exists():
                continue
            j["materials"] = ["story_" + m for m in j["materials"]]
            new_head = json.dumps(j, separators=(",", ":")).encode()
            # Die Daten dahinter beginnen auf einem Vielfachen von acht
            new_head += b" " * (-len(new_head) % 8)
            tmp = to.with_suffix(".tmp")
            with open(tmp, "wb") as o:
                o.write(sign + struct.pack("<I", len(new_head)) + new_head)
                shutil.copyfileobj(f, o, 1 << 24)
            tmp.replace(to)
        print(f"{to.name}: {to.stat().st_size / 1e6:.0f} MB, {j['materials']}")
    toml = OUT / "materials/story.toml"
    if toml.exists():
        sets = set(re.findall(r'set = "story_(\w+)"', toml.read_text(encoding="utf-8")))
    for s in sorted(sets):
        src = next((d for d in FROM if list((d / "textures").glob(f"{s}_*.png"))), None)
        for p in (src / "textures").glob(f"{s}_*.png") if src else []:
            to = OUT / "textures" / f"story_{p.name}"
            if re.fullmatch(rf"{s}_(base|norm|orm|height|mask)\.png", p.name) and not to.exists():
                shutil.copyfile(p, to)
    if (h := find("terrain.hgt")) and not (OUT / "story.hgt").exists():
        shutil.copyfile(h, OUT / "story.hgt")
    print(sorted(names))


main()
