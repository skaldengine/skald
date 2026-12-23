"""Stellt die Szene von Weltenflug zusammen -> games/weltenflug/scenes/weltenflug.toml
und der Ordner daneben.  python art/welt.py
Lage von Fluss, Wegen und Häusern kommt aus plan.py, der Tempel aus der Arena von Winterwacht."""

import szenen
from orte import ROOT
from welt import O, szene

if __name__ == "__main__":
    szenen.schreibe(ROOT + "/games/weltenflug", "weltenflug", szene())
    print(len(O), "Blöcke")
