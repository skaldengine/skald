"""Bewuchs von Weltenflug: Birken, tote Bäume, Beerensträucher, Schilf, Farn, Efeu für Mauern, Wurzeln an Böschungen,
hohes Gras, Stroh. Alles aus Röhren und kleinen Blattflächen, ohne Voxel, deshalb in Sekunden fertig."""

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .netz import F, Netz, V, blatt, kugel, nrm, rohr, weg
from .baeume import birke, totbaum
from .stauden import farn, schilf, strauch
from .halme import gras, nadeln, stroh
from .ranken import efeu, efeublatt, wurzeln
from .oberflaechen import TEX, t_birke, t_blatt
from .liste import J, OUT
