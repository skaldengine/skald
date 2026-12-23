"""Die Klamm: Gelände, Steinpfad, Karstgipfel und die Szene selbst. Felsen und Pflanzen kommen aus
scripts/demos/klamm.py.
-> games/klamm/models/{klamm,pfad,gipfel}.skraw, games/klamm/klamm.hgt, games/klamm/scenes/klamm.toml
python art/klamm.py [hoehen] [terrain] [pfad] [module] [gipfel] [wiese] [klang] [szene]"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import klamm

if __name__ == "__main__":
    A = sys.argv[1:] or ["hoehen", "boden", "pfad", "module", "gipfel", "wiese", "klang", "szene"]
    if "szene" in A:
        A.remove("szene")
        import klamm_szene

        klamm_szene.szene()
    for a in A:
        getattr(klamm, a)()
