"""Der Held: gepanzerter Wächter mit Affenmaske. Aufruf: python art/held.py [Teile neu …]   (alles neu: python
art/held.py alle)
Reihenfolge von null: python art/held_tuch.py, python art/held_tex.py, python art/held.py"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys

from held import bau

if __name__ == "__main__":
    bau(sys.argv[1:])
