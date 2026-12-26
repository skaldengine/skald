from .arms import filigree, quillon
from .block import thinout, block, stone, ornamentrim
from .engraving import picture
from .grip import leather_wire, metalparts
from .blade import blade
from .cloths import gem_mat, gold_mat, leather_mat, steel_mat
from .workshop import C


def build():
    engraving = picture()
    gold, steel, leather, glass = gold_mat(), steel_mat(engraving), leather_mat(), gem_mat()
    blade(steel)
    block(gold)
    ornamentrim(gold)
    stone(glass)
    for side in (1, -1):
        filigree(side, gold, *quillon(side, gold))
    metalparts(gold)
    leather_wire(leather, gold)
    thinout()
    return C
