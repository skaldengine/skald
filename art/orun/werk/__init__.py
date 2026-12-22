"""Werkbank für Orun: Gewichte, Netz auf Werkstoffe verteilen, Lamellen, Schnüre, Bänder, Stoffnetze, Haare.
Bauweise wie beim Helden (art/held.py), eigenes Skelett."""

from .gewicht import beide, fest, glatt_w, spiegel, starr, teil
from .gussteil import LICHT, SCHMUTZ, gussteil, trennen
from .platten import lamellen, plattenform, plattennetz, reihe, schnurstege, verkanten
from .schnur import band, quaste, schnuere, seil
from .stoffnetz import FEIN, FRANS, aussen, fransen, rand_glatt, stoffnetz
from .haare import haare, zonen
from .flaeche import ring_auf
