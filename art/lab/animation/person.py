import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, sets_inside_labor, renamed, link  # noqa: E402

SENTENCES = "trim brocade bronze iron hair slat leather linen patina mud cord quilt wool".split()

if __name__ == "__main__":
    for target, source in (("hero", "hero"), ("sword", "sword")):
        new = lambda m: "animation_" + m.removeprefix("h_")
        print(*renamed(STORE / f"models/{source}.skraw", LABOR / f"models/animation_{target}.skraw", new))
    for s in (s for s in SENTENCES if "animation_" + s in sets_inside_labor()):
        for p in (STORE / "textures").glob(f"h_{s}_*.png"):
            link(p, LABOR / "textures" / p.name.replace("h_", "animation_", 1))
