import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, link  # noqa: E402

SENTENCES = {
    "rock_pitted_mossy": "granite",
    "mossy_rock": "rock",
    "monastery_stone_floor": "slabs",
    "ganges_river_pebbles": "gravel",
    "coastal_cliff_02": "cliff",
    "boulder_01": "block",
}
MODELS = {"coastal_cliff_02": "cliff", "boulder_01": "block"}
Image.MAX_IMAGE_PIXELS = None

if __name__ == "__main__":
    (LABOR / "textures").mkdir(parents=True, exist_ok=True)
    for alt, new in SENTENCES.items():
        for part in ("base", "norm", "orm", "height"):
            o = LABOR / f"textures/water_{new}_{part}.png"
            if o.exists():
                continue
            b = Image.open(STORE / f"textures/{alt}_{part}.png")
            if b.mode.startswith("I"):
                b.resize((2048, 2048), Image.BOX).save(o)
            else:
                b.reduce(max(b.width // 2048, 1)).save(o)
            print(o.name, b.mode, b.size)
    for alt, new in MODELS.items():
        link(STORE / f"models/{alt}.skraw", LABOR / f"models/water_{new}.skraw")
