"""Der Lindwurm: geflügelter Drache, 26 m Spannweite, rund 17 m lang. Leib, Kopf und Glieder aus Abstandsfunktionen,
Schuppen als Verschiebung, Flughaut als Tuch zwischen den Fingern. Texturen: art/lindwurm_haut.py
LAUT=1 python art/lindwurm.py      schreibt cache/art/models/lindwurm.skraw. FEIN=2 rechnet grob zum Ausprobieren."""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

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
