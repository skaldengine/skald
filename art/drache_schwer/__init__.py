"""Macht aus dem schlanken weißen Drachen ein schweres, altes Tier: neuer Leib mit Schultern, Rippen, Bauch und
Keulen, eigene Schuppenreihen, Lücken mit Narben, größerer Kopf und größere Beine, dunkler Rücken, Schmutz.
Arbeitet auf dem geholten Rohnetz (art/drache.py legt es ab)."""

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .masse import ANGEL, ART, BEIN, F, FAHNE, GLIED, KOPF, PI, ROH, gl, rau, ss, wink
from .gestalt import BR, NARBEN, OB, UN, ZS, leib, narbe, narben, ort, spine
from .umbau import alte_ellipsen, bauch_kamm, behalten, beine, kopf_fahne
from .schuppenkleid import a_, haut, schuppen, vorbild
from .modell import netz
from .farben import texturen
