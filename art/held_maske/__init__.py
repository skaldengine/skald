"""Gesichter des Helden: die Affenmaske und die Tierköpfe auf Schulter, Knie und Gürtel. Maße in Zentimetern: x
rechts, y oben, f nach vorn."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .masse import M0, c, cs, maehne, werkzeug
from .gesicht import augenhoehlen, falten, grundform, lider, lippen, maul, reisszaehne, stirn_nase
from .maskenrand import brauen, maske, rand_maehne
from .helmglocke import glocke, plakette, ranken, reife, stirnkante
from .helmzier import fluegel, helm, kamm
