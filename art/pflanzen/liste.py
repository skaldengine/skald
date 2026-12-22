"""Welche Modelle es gibt und der parallele Bau"""

import os

from orte import ROOT
from .baeume import birke, totbaum
from .halme import gras, nadeln, stroh
from .ranken import efeu, wurzeln
from .stauden import farn, schilf, strauch

OUT = os.path.join(ROOT, "cache", "art", "models")

J = dict(
    birke0=lambda: birke(3, 10.5),
    birke1=lambda: birke(8, 8.2, 1.5),
    birke2=lambda: birke(12, 6.0),
    totbaum0=lambda: totbaum(4, 6.8),
    totbaum1=lambda: totbaum(9, 4.6),
    strauch0=lambda: strauch(1, 1.15, True),
    strauch1=lambda: strauch(5, 1.45, False),
    strauch2=lambda: strauch(9, 0.85, True),
    schilf0=lambda: schilf(1),
    schilf1=lambda: schilf(2),
    farn0=lambda: farn(2),
    farn1=lambda: farn(7),
    halme0=lambda: gras(1),
    halme1=lambda: gras(2, 110, 0.34, 0.78),
    stroh0=lambda: stroh(1),
    nadeln0=lambda: nadeln(1),
    nadeln1=lambda: nadeln(4),
    efeu0=lambda: efeu(1),
    efeu1=lambda: efeu(6, 0.9, 4.6, 0.85),
    efeu2=lambda: efeu(11, 1.9, 2.1),
    wurzel0=lambda: wurzeln(1),
    wurzel1=lambda: wurzeln(4, 1.1, 0.9),
)
