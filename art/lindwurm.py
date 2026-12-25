import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import leise

from lindwurm import ART, BON, auge, hoerner, huelle, kopf, krallen, leib, zaehne
from skraw import write

if __name__ == "__main__":
    teile = []
    for f in (leib, kopf, auge, zaehne, hoerner, krallen, huelle):
        f(teile)
    write(
        os.path.join(ART, "models", "lindwurm.skraw"),
        teile,
        [
            dict(name=a, parent=b, pos=[float(v) for v in c - (BON[b][2] if b >= 0 else 0)], rot=[0, 0, 0, 1])
            for a, b, c in BON
        ],
    )
