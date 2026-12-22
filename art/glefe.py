"""Orun: Glefe. Schaft aus schwarzem Holz, Bronzebeschläge, Wicklung; die Klinge steckt im Unterkiefer eines Drachen.
Ursprung = Griff der rechten Hand, Waffe längs +x, Schneide +z, y quer zur Klinge. Maße der 1,80-m-Figur.
python art/glefe.py [bild]   → cache/art/models/glefe.skraw"""

import held_form  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys

from glefe import bau

if __name__ == "__main__":
    bau("bild" in sys.argv)
