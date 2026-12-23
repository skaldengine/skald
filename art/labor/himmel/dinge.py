"""Modelle und Texturen aus dem Lager für das Wetterlabor, mit eigenen Namen für Netz, Material und Textursatz.
-> games/labor/{models,textures}/himmel_*   python art/labor/himmel/dinge.py      vorher: python art/labor/lager.py"""

import os
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, leihen, verknuepfen  # noqa: E402

MODELLE = {
    "kiefer0": "kiefer0",
    "kiefer3": "kiefer1",
    "haus1": "haus",
    "boot": "boot",
    "boulder_01": "findling",
    **{f"rock_moss_set_01_rock0{k + 1}": f"stein{k}" for k in range(6)},
}
SAETZE = {
    "wiese": "forrest_ground_01",
    "weg": "brown_mud_leaves_01",
    "fels": "mossy_rock",
    "kies": "ganges_river_pebbles",
}


def boden(neu, alt):
    for t in ("base", "norm", "orm", "height"):
        a, z = LAGER / f"textures/{alt}_{t}.png", LABOR / f"textures/himmel_{neu}_{t}.png"
        if t != "norm":
            verknuepfen(a, z)
        elif not z.exists():
            # Manche Scans liegen im Mittel schief: Eine Wiese wäre in der Abendsonne dunkel
            b = np.asarray(Image.open(a)).astype(np.float32)
            b[..., :2] -= b[..., :2].mean((0, 1)) - 127.5
            Image.fromarray(b.clip(0, 255).astype(np.uint8)).save(z)


if __name__ == "__main__":
    leihen(MODELLE, "himmel_", ["boulder_01", "rock_moss_set_01"])
    for n, a in SAETZE.items():
        boden(n, a)
