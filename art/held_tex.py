"""Oberflächen des Helden: gekachelte Sätze (Eisen, Bronze, Leder, Wolle, Leinen, Borte, Brokat, Schnur, Haar, Schlamm),
der Lamellenatlas und das Backen einmaliger Sätze für Maske, Brust und Tierköpfe. Aufruf: python art/held_tex.py [name
…]"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys

from held_tex import GEKACHELT

if __name__ == "__main__":
    import time

    for f in GEKACHELT:
        if len(sys.argv) < 2 or f.__name__ in sys.argv[1:]:
            t = time.time()
            f()
            print(f.__name__, "%.1f s" % (time.time() - t), flush=True)
