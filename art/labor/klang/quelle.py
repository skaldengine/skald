"""Texturen und Pflanzen der Klangszene: CC0-Scans aus dem Lager (Poly Haven), verkleinert und umbenannt.
python art/labor/klang/quelle.py      vorher: python art/labor/lager.py      Quellen in LICENCES.md"""

import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, umbenannt  # noqa: E402

BILDER = dict(
    hoehle_rock_2=("rock", 2048),
    hoehle_rock_boulder_dry=("cave", 2048),
    forrest_ground_01=("meadow", 2048),
    brown_mud_leaves_01=("path", 2048),
    rock_pitted_mossy=("pits", 1024),
    grass_medium_01=("grass", 1024),
)
MODELLE = {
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


def bilder():
    (LABOR / "textures").mkdir(parents=True, exist_ok=True)
    for alt, (neu, n) in BILDER.items():
        for k in ("base", "height", "norm", "orm", "alpha"):
            p, z = LAGER / f"textures/{alt}_{k}.png", LABOR / f"textures/klang_{neu}_{k}.png"
            if p.exists() and not z.exists():
                b = Image.open(p)
                b = b.resize((n, n), Image.LANCZOS) if b.size[0] > n else b
                b.save(z, compress_level=5)


def modelle():
    for alt, neu in MODELLE.items():
        stoff = lambda m: m.replace("grass_medium_01", "klang_grass")
        umbenannt(LAGER / f"models/{alt}.skraw", LABOR / f"models/klang_{neu}.skraw", stoff)


if __name__ == "__main__":
    bilder()
    modelle()
