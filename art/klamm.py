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
