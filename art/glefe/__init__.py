"""Orun: Glefe. Schaft aus schwarzem Holz, Bronzebeschläge, Wicklung; die Klinge steckt im Unterkiefer eines Drachen.
Ursprung = Griff der rechten Hand, Waffe längs +x, Schneide +z, y quer zur Klinge. Maße der 1,80-m-Figur."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .klinge import BACK, EDGE, HINTEN, KRAGEN, Klinge, RUECKEN, SPITZE, UMRISS
from .kiefer import kiefer
from .schaft import beschlag, kragen, schaft
from .wicklung import schweif, wicklung
from .zusammenbau import STARR, bau
from .vorschau import FARBEN, vorschau
