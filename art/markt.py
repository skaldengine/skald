"""Marktstände und was in einem Dorf herumsteht, mit allem Krummen und Abgenutzten: verzogene Pfosten, Stricke,
geflickte Plane, Körbe, Brot, Krüge.
python art/markt.py [Name …]"""

import figure  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from dorf import lauf
from markt import J, job

if __name__ == "__main__":
    lauf(J, job)
