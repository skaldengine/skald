"""Stoffe des Helden aus der Stoffsimulation von Blender: Umhang, Ärmel, Hose, Rock, Schurz."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .simulation import BL, DIR, sim
from .koerper import huelle
from .oberteil import aermel, halstuch, umhang
from .unterteil import hose, rock, schurz
