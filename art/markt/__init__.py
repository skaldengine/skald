"""Marktstände und was in einem Dorf herumsteht, mit allem Krummen und Abgenutzten: verzogene Pfosten, Stricke,
geflickte Plane, Körbe, Brot, Krüge."""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .werkzeug import bretter, stange, stange_, strick, viele
from .aufbau import BREIT, gestell, holzwerk, naegel, plane, seile, tuchbahn
from .waren import TISCH, apfel, ballen, brot, eisen, kaese, kohl, korb, krug, wurst
from .auslage import WAREN, esswaren, fuelle, hausrat, stand
from .hauswand import besen, zapfenreihe, zeug
from .liste import J, job
