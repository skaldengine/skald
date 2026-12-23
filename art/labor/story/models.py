"""Modelle und Texturen des Lagers für die Geschichte, unter eigenem Namen `story_…`, damit sich keine zwei Themen in
die Quere kommen. Die Stoffe stehen in materials/story.toml.
python art/labor/story/models.py      vorher: python art/labor/lager.py"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, leihen, verknuepfen  # noqa: E402

MODELS = {
    "terrain": "ground", "mountains": "mountains", "campfire": "campfire", "sitzstamm": "bench", "woodpile": "woodpile",
    "buendel": "bundle", "fallen_log": "trunk", "kiefer0": "pine0", "kiefer1": "pine1", "kiefer2": "pine2",
    "kiefer3": "pine3", "rock0": "rock0", "rock1": "rock1", "rock2": "rock2", "grass0": "grass0", "schale": "beacon",
    "mauer1": "wall1", "mauer2": "wall2", "pfeiler1": "pillar", "kiste": "chest", "handlaterne": "lantern",
    "karren": "cart", "wanderer": "hero", "held": "keeper", "schild0": "shield",
}
SETS = "borte brokat bronze eisen haar lamelle leder leinen patina schlamm schnur steppe wolle".split()

if __name__ == "__main__":
    leihen(MODELS, "story_", [f"h_{s}" for s in SETS])
    verknuepfen(LAGER / "terrain.hgt", LABOR / "story.hgt")
