"""Was die Welt von Weltenflug füllt: Klippen, Eisfall, Windmühle, Dorftor, Drachenmasten, Lichterketten, Boot,
Schlitten, Fischgestell, Tiere."""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .fels import eisfall, klippe
from .windmuehle import fluegel, muehle
from .drachen import drachenkopf, mast, tor
from .ufer import boot, fischgestell, schlitten
from .hof import lichter, schaf, stumpf
from .liste import J, job
