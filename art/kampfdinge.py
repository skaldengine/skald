"""Dinge für den Kampf: Glefe (Platzhalter), Arenaboden, Höhlenschale, Risse, Runenkreis.
python art/kampfdinge.py [glefe boden hoehle riss spalt runen]   schreibt nach games/kampf/models"""

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

import sys

import kampfdinge

if __name__ == "__main__":
    for n in sys.argv[1:] or ["glefe", "boden", "hoehle", "riss", "spalt", "runen", "feuerbogen"]:
        getattr(kampfdinge, n)()
