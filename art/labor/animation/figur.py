"""Die Hauptfigur und ihr Schwert als eigene Kopie für die Laborszene, mit eigenen Stoffnamen.
python art/labor/animation/figur.py      vorher: python art/labor/lager.py
-> games/labor/models/animation_{held,schwert}.skraw. Die Stoffe stehen in materials/animation_held.toml"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, saetze_im_labor, umbenannt, verknuepfen  # noqa: E402

SAETZE = "borte brokat bronze eisen haar lamelle leder leinen patina schlamm schnur steppe wolle".split()

if __name__ == "__main__":
    for ziel, quelle in (("held", "held"), ("schwert", "sword")):
        neu = lambda m: "animation_" + m.removeprefix("h_")
        print(*umbenannt(LAGER / f"models/{quelle}.skraw", LABOR / f"models/animation_{ziel}.skraw", neu))
    for s in (s for s in SAETZE if "animation_" + s in saetze_im_labor()):
        for p in (LAGER / "textures").glob(f"h_{s}_*.png"):
            verknuepfen(p, LABOR / "textures" / p.name.replace("h_", "animation_", 1))
