import os

from places import ROOT
from .trees import birch, deadtree
from .blades import grass, needles, straw
from .tendrils import ivy, roots
from .perennials import fern, reed, bush

OUT = os.path.join(ROOT, "cache", "art", "models")

J = dict(
    birch0=lambda: birch(3, 10.5),
    birch1=lambda: birch(8, 8.2, 1.5),
    birch2=lambda: birch(12, 6.0),
    deadtree0=lambda: deadtree(4, 6.8),
    deadtree1=lambda: deadtree(9, 4.6),
    bush0=lambda: bush(1, 1.15, True),
    bush1=lambda: bush(5, 1.45, False),
    bush2=lambda: bush(9, 0.85, True),
    reed0=lambda: reed(1),
    reed1=lambda: reed(2),
    fern0=lambda: fern(2),
    fern1=lambda: fern(7),
    blades0=lambda: grass(1),
    blades1=lambda: grass(2, 110, 0.34, 0.78),
    straw0=lambda: straw(1),
    needles0=lambda: needles(1),
    needles1=lambda: needles(4),
    ivy0=lambda: ivy(1),
    ivy1=lambda: ivy(6, 0.9, 4.6, 0.85),
    ivy2=lambda: ivy(11, 1.9, 2.1),
    root0=lambda: roots(1),
    root1=lambda: roots(4, 1.1, 0.9),
)
