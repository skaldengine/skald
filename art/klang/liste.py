"""Welche Klänge es gibt; jeder bekommt seinen eigenen Würfel"""

import zlib

import numpy as np

from .anzeige import boss_name, heilen, herz, quest, ui_auswahl
from .schlacht import musik_kampf1, musik_kampf2
from .schritte import boss_schritt, eis_bricht, eis_knirscht, schritt, stampfer
from .stimmen import boss_atem, boss_laut, boss_schmerz, bruellen, held_laut, held_schmerz
from .stuecke import musik_ende, musik_erwachen, musik_ruhe
from .umwelt import eiswelle, feuer, wind, zerfall
from .waffen import ausweichen, boss_hieb, hieb, hieb_schwer, klirren, perfekt, treffer_eis, treffer_held, ziehen
from .werkzeug import R

JOBS = {
    **{
        f"{f.__name__}_{i}": (f, i)
        for f, c in (
            (hieb, 3),
            (hieb_schwer, 2),
            (boss_hieb, 2),
            (treffer_eis, 4),
            (treffer_held, 3),
            (klirren, 2),
            (ausweichen, 2),
            (schritt, 6),
            (boss_schritt, 4),
            (eis_knirscht, 3),
            (boss_laut, 3),
            (boss_schmerz, 2),
            (boss_atem, 2),
            (held_laut, 3),
            (held_schmerz, 2),
        )
        for i in range(1, c + 1)
    },
    **{
        f.__name__: (f, None)
        for f in (
            perfekt,
            ziehen,
            stampfer,
            eis_bricht,
            bruellen,
            zerfall,
            eiswelle,
            feuer,
            ui_auswahl,
            heilen,
            quest,
            herz,
            boss_name,
            musik_ruhe,
            musik_kampf1,
            musik_kampf2,
            musik_ende,
            musik_erwachen,
        )
    },
    "wind": (lambda: wind("wind", 24, 1.0, 0.16), None),
    "sturm": (lambda: wind("sturm", 20, 1.5, 0.34), None),
}


def job(k):
    # Alle Module teilen sich den Würfel R, deshalb bekommt er hier nur einen neuen Stand
    R.bit_generator.state = np.random.default_rng(zlib.crc32(k.encode())).bit_generator.state
    f, i = JOBS[k]
    f(i) if i else f()
    return k
