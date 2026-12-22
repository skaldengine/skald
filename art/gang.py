"""Der Gang vom Wasserfall in den Tempel, gemeinsames Stück beider Szenen inbegriffen. Teile in gang/.
python art/gang.py [sicht] [fels] [grund] [hoehen] [ding] [zeichen] [szene] [strecke]      ohne Namen: alles"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

SCHRITTE = {
    "sicht": "sicht",
    "fels": "netze",
    "grund": "netze",
    "hoehen": "netze",
    "ding": "dinge",
    "zeichen": "zeichen",
    "szene": "szene",
    "strecke": "strecke",
}

if __name__ == "__main__":
    from importlib import import_module

    for a in sys.argv[1:] or SCHRITTE:
        getattr(import_module("gang." + SCHRITTE[a]), a)()
