"""Der Frostwächter: Plattenrüstung, Kettenhemd, Hörnerhelm mit Eiskrone, Fellmantel, zerrissener Umhang, Eis im Stahl.
Maße wie eine 1,80-m-Figur, im Spiel 1,8-fach vergrößert. Aufruf: python art/waechter.py [Teile, die neu gebaut werden
sollen]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys
import time

from figure import build
from waechter import R

if __name__ == "__main__":
    t = time.time()
    build("f", "waechter", R, sys.argv[1:])
    print("%.0f s" % (time.time() - t))
