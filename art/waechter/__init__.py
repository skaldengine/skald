"""Der Frostwächter: Plattenrüstung, Kettenhemd, Hörnerhelm mit Eiskrone, Fellmantel, zerrissener Umhang, Eis im
Stahl. Maße wie eine 1,80-m-Figur, im Spiel 1,8-fach vergrößert."""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .gestalt import CC, CR, R, SC, SR, TOP, TR, W_, arm, cape_pos, dents, frost, ring, sheet_uv, tab_pos, wear
from .ruestung import harnisch, kern, kette, schurz
from .armzeug import arme, faeuste, schultern
from .beinzeug import beine
from .haupt import HC, augen, eis, gesicht, helm, hoerner, krone
from .behang import mantel, tuch, umhang
