"""Dinge für den Kampf: Glefe (Platzhalter), Arenaboden, Höhlenschale, Risse, Runenkreis."""

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .werkzeug import OUT, R, farbe, flach, teil
from .waffe import glefe
from .boden import boden, hoehle
from .risse import band, riss, spalt, strahl
from .zeichen import feuerbogen, runen
