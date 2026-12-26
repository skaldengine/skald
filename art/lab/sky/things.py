import os
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, lend, link  # noqa: E402

MODELS = {
    "pine0": "pine0",
    "pine3": "pine1",
    "boat": "boat",
    "house1": "house",
    "boulder_01": "erratic",
    **{f"rock_moss_set_01_rock0{k + 1}": f"stone{k}" for k in range(6)},
}
SENTENCES = {
    "meadow": "forrest_ground_01",
    "way": "brown_mud_leaves_01",
    "rock": "mossy_rock",
    "gravel": "ganges_river_pebbles",
}


def ground(new, alt):
    for t in ("base", "norm", "orm", "height"):
        a, z = STORE / f"textures/{alt}_{t}.png", LABOR / f"textures/sky_{new}_{t}.png"
        if t != "norm":
            link(a, z)
        elif not z.exists():
            b = np.asarray(Image.open(a)).astype(np.float32)
            b[..., :2] -= b[..., :2].mean((0, 1)) - 127.5
            Image.fromarray(b.clip(0, 255).astype(np.uint8)).save(z)


if __name__ == "__main__":
    lend(MODELS, "sky_", ["boulder_01", "rock_moss_set_01"])
    for n, a in SENTENCES.items():
        ground(n, a)
