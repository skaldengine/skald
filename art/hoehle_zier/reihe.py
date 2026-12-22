"""Baut alles nacheinander. Die Reihenfolge zählt, der Würfel ist gemeinsam"""

import numpy as np

from .gewachsenes import himmel, kristalle, pilze, wurzeln
from .lichter import ampel_lotos, glocke, lampen
from .stoffbahnen import banner, fahnen


def zier():
    r = np.random.default_rng(3)

    lampen(r, "hoehle_lampen0", 14, 0.60, 0.20, 0.35)
    lampen(r, "hoehle_lampen1", 30, 1.1, 0.34, 0.5)
    lampen(r, "hoehle_lampen2", 7, 0.24, 0.18, 0.7)
    ampel_lotos()
    glocke(r)
    banner()
    fahnen(r)
    kristalle(r)
    wurzeln(r)
    pilze(r)
    himmel()
