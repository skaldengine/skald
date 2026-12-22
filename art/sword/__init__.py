"""Das Schwert von Winterwacht: Form, Gravur und Materialien."""

from .arme import filigran, quillon
from .block import ausduennen, block, stein, zierrand
from .gravur import bild
from .griff import leder_draht, metallteile
from .klinge import klinge
from .stoffe import gem_mat, gold_mat, leather_mat, steel_mat
from .werkstatt import C


def bau():
    """Baut alle Teile in die Sammlung C und gibt sie zurück"""
    gravur = bild()
    gold, stahl, leder, glas = gold_mat(), steel_mat(gravur), leather_mat(), gem_mat()
    klinge(stahl)
    block(gold)
    zierrand(gold)
    stein(glas)
    for seite in (1, -1):
        filigran(seite, gold, *quillon(seite, gold))
    metallteile(gold)
    leder_draht(leder, gold)
    ausduennen()
    return C
