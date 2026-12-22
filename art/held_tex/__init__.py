"""Oberflächen des Helden: gekachelte Sätze (Eisen, Bronze, Leder, Wolle, Leinen, Borte, Brokat, Schnur, Haar,
Schlamm), der Lamellenatlas und das Backen einmaliger Sätze für Maske, Brust und Tierköpfe."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .metall import h_bronze, h_eisen, h_patina
from .leder import h_leder, h_schlamm
from .gewebe import h_haar, h_leinen, h_schnur, h_steppe, h_wolle, stoff
from .saetze import platt
from .borten import h_borte, h_brokat, muster
from .lamelle import h_lamelle
from .liste import GEKACHELT
