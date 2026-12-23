"""Ein Dorf aus dem Lager für die Szene `szenen`: gleiche Netze, Stoffe mit eigenem Namen (szenen_…), damit sich die
Themen des Labors nicht in die Quere kommen. Die Stoffe stehen in materials/szenen.toml.
python art/labor/szenen/modelle.py      vorher: python art/labor/lager.py"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import leihen  # noqa: E402

MODELLE = """haus1 laterne zaun0 zaun1 fass kiste karren brunnen campfire woodpile birke0 birke1 birke2 muehle
sitzstamm handlaterne""".split()

if __name__ == "__main__":
    leihen({m: m for m in MODELLE}, "szenen_")
