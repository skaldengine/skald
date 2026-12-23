"""Texturen und Scans der Wasserszenen: Poly Haven (CC0), wie sie Klamm schon benutzt, auf 2048 Punkte verkleinert.
Braucht games/klamm/{textures,models} (siehe docs/en/getting-started.md).  python art/labor/wasser/holen.py"""

import glob, os, shutil
from PIL import Image

HIER = os.path.dirname(os.path.abspath(__file__))
SPIELE = os.path.normpath(os.path.join(HIER, "..", "..", "..", "games"))
SAETZE = {
    "rock_pitted_mossy": "granit",
    "mossy_rock": "fels",
    "monastery_stone_floor": "platten",
    "ganges_river_pebbles": "kies",
    "coastal_cliff_02": "klippe",
    "boulder_01": "block",
}
MODELLE = {"coastal_cliff_02": "klippe", "boulder_01": "block"}
Image.MAX_IMAGE_PIXELS = None
ziel = os.path.join(SPIELE, "labor", "textures")
os.makedirs(ziel, exist_ok=True)
for alt, neu in SAETZE.items():
    for f in glob.glob(os.path.join(SPIELE, "klamm", "textures", alt + "_*.png")):
        art = os.path.basename(f)[len(alt) + 1 :]
        if art not in ("base.png", "norm.png", "orm.png", "height.png", "mask.png"):
            continue
        o = os.path.join(ziel, f"wasser_{neu}_{art}")
        if os.path.exists(o):
            continue
        b = Image.open(f)
        if b.mode.startswith("I"):
            b.resize((2048, 2048), Image.BOX).save(o)
        else:
            b.reduce(max(b.width // 2048, 1)).save(o)
        print(os.path.basename(o), b.mode, b.size)
for alt, neu in MODELLE.items():
    o = os.path.join(SPIELE, "labor", "models", f"wasser_{neu}.skraw")
    if not os.path.exists(o):
        shutil.copy(os.path.join(SPIELE, "klamm", "models", alt + ".skraw"), o)
        print(os.path.basename(o))
