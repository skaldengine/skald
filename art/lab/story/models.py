import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, lend, link  # noqa: E402

MODELS = {
    "terrain": "ground", "mountains": "mountains", "campfire": "campfire", "seatlog": "bench", "woodpile": "woodpile",
    "bundle": "bundle", "fallen_log": "trunk", "pine0": "pine0", "pine1": "pine1", "pine2": "pine2",
    "pine3": "pine3", "rock0": "rock0", "rock1": "rock1", "rock2": "rock2", "grass0": "grass0", "bowl": "beacon",
    "rampart1": "wall1", "rampart2": "wall2", "pillar1": "pillar", "crate": "chest", "handlantern": "lantern",
    "cart": "cart", "wanderer": "hero", "hero": "keeper", "shield0": "shield",
}
SETS = "trim brocade bronze iron hair slat leather linen patina mud cord quilt wool".split()

if __name__ == "__main__":
    lend(MODELS, "story_", [f"h_{s}" for s in SETS])
    link(STORE / "terrain.hgt", LABOR / "story.hgt")
