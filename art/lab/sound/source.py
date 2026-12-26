import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, renamed  # noqa: E402

PICTURES = dict(
    cave_rock_2=("rock", 2048),
    cave_rock_boulder_dry=("cave", 2048),
    forrest_ground_01=("meadow", 2048),
    brown_mud_leaves_01=("path", 2048),
    rock_pitted_mossy=("pits", 1024),
    grass_medium_01=("grass", 1024),
)
MODELS = {
    "grass_medium_01_" + a: "grass_" + b
    for a, b in (
        ("mid_b", "mid0"),
        ("mid_c", "mid1"),
        ("small_a", "small0"),
        ("small_b", "small1"),
        ("tall_a", "tall0"),
        ("tall_c", "tall1"),
    )
}


def pictures():
    (LABOR / "textures").mkdir(parents=True, exist_ok=True)
    for alt, (new, n) in PICTURES.items():
        for k in ("base", "height", "norm", "orm", "alpha"):
            p, z = STORE / f"textures/{alt}_{k}.png", LABOR / f"textures/sound_{new}_{k}.png"
            if p.exists() and not z.exists():
                b = Image.open(p)
                b = b.resize((n, n), Image.LANCZOS) if b.size[0] > n else b
                b.save(z, compress_level=5)


def models():
    for alt, new in MODELS.items():
        textile = lambda m: m.replace("grass_medium_01", "sound_grass")
        renamed(STORE / f"models/{alt}.skraw", LABOR / f"models/sound_{new}.skraw", textile)


if __name__ == "__main__":
    pictures()
    models()
