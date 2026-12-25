import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import leise

import shutil

import drache_schwer
from drache_schwer import ART, ROH

if __name__ == "__main__":
    for n in ("d_schuppe", "d_bauch"):
        for k in ("base", "norm", "orm", "height"):
            z = os.path.join(ROH, f"{n}_{k}.png")
            if not os.path.exists(z):
                shutil.copy2(os.path.join(ART, "textures", f"{n}_{k}.png"), z)
    for a in sys.argv[1:] or ["texturen", "netz"]:
        getattr(drache_schwer, a)()
