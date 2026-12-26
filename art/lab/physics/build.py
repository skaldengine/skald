import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from device import *
from house import house, jetty
from stuff import *
from walls import *
from cloths import *
from skraw import write
from soft import *

TARGET = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tests", "lab", "models")


EVERY = {
    "wall": wall,
    "tower": tower,
    "ground": ground,
    "scaffold": scaffold,
    "barrel": barrel,
    "crate": crate,
    "jug0": lambda: jug(0, 1),
    "jug1": lambda: jug(1, 2),
    "jug2": lambda: jug(2, 3),
    "joint": joint,
    "plank0": lambda: plank(0),
    "plank1": lambda: plank(1),
    "tau": tau,
    "catapult": catapult,
    "arm": arm,
    "ball": ball,
    "bell": bell,
    "gallows": gallows,
    "table": table,
    "cart": cart,
    "wheel": lambda: wheel(0, 0, 0),
    "lamp": lamp,
    "mast": lambda: mast(4.6),
    "bannermast": bannermast,
    "pole": lambda: [stab((0, -0.25, 0), (0, 1.1, 0), 0.034, 41)],
    "pole_high": lambda: [stab((0, -0.25, 0), (0, 2.3, 0), 0.04, 42)],
    "pillar": pillar,
    "mast_short": lambda: mast(2.3, False),
    "banner": banner,
    "flag": flag,
    "tablecloth": tablecloth,
    "tent": tent,
    "paving": paving,
    "shield": shield,
    "sack": strawsack,
    "leather": leatherball,
    "house": house,
    "jetty": jetty,
}

if __name__ == "__main__":
    names = sys.argv[1:] or list(EVERY)
    if names[0].startswith("down="):
        names = list(EVERY)[list(EVERY).index(names[0][3:]) :]
    for name in names:
        write(os.path.join(TARGET, f"physics_{name}.skraw"), EVERY[name]())
