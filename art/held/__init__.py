"""Der Held: gepanzerter Wächter mit Affenmaske."""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .knochen import CC, CR, DIR, SC, SR, am, fest, glatt_w, rock_w, schoss, schoss_r, schurz_w, skelett, starr, tuch
from .stueck import beide, gussteil, spiegel, teil, trennen
from .schnur import band, schnuere, seil
from .platten import lamellen, lamellenform, lamellennetz, schnurstege, verkanten
from .verzeichnis import KOPF, TEILE, baue
from .blech import brust_, gesicht, haende, helm_, maske_, schienen, schultern, setze, stiefel_, tiere
from .lamellenrock import bauch_f, lamellen_, reihe, ring_auf
from .guertelzeug import anhang, guertel, quaste
from .gewebe import aussen, fransen, relief, stoffnetz
from .kleidung import aermel, hose, rock, schurz
from .umwurf import gambeson, halstuch, umhang
from .haarteile import haare, kragen, schweif, zonen
from .zusammenbau import HAAR, NADELN, ZIEL, bau, nadeln, verdecken
