"""Alle Oberflächen des Helden"""

from .borten import h_borte, h_brokat
from .gewebe import h_haar, h_leinen, h_schnur, h_steppe, h_wolle
from .lamelle import h_lamelle
from .leder import h_leder, h_schlamm
from .metall import h_bronze, h_eisen, h_patina

GEKACHELT = [
    h_eisen,
    h_bronze,
    h_patina,
    h_leder,
    h_wolle,
    h_leinen,
    h_steppe,
    h_borte,
    h_brokat,
    h_schnur,
    h_haar,
    h_schlamm,
    h_lamelle,
]
