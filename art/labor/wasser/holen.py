"""Texturen und Scans der Wasserszenen: Poly Haven (CC0) aus dem Lager, auf 2048 Punkte verkleinert.
python art/labor/wasser/holen.py      vorher: python art/labor/lager.py"""

import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, verknuepfen  # noqa: E402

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

if __name__ == "__main__":
    (LABOR / "textures").mkdir(parents=True, exist_ok=True)
    for alt, neu in SAETZE.items():
        for teil in ("base", "norm", "orm", "height"):
            o = LABOR / f"textures/wasser_{neu}_{teil}.png"
            if o.exists():
                continue
            b = Image.open(LAGER / f"textures/{alt}_{teil}.png")
            if b.mode.startswith("I"):
                b.resize((2048, 2048), Image.BOX).save(o)
            else:
                b.reduce(max(b.width // 2048, 1)).save(o)
            print(o.name, b.mode, b.size)
    for alt, neu in MODELLE.items():
        verknuepfen(LAGER / f"models/{alt}.skraw", LABOR / f"models/wasser_{neu}.skraw")
