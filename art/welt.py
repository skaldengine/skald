"""Stellt die Szene von Weltenflug zusammen -> games/weltenflug/scenes/weltenflug.toml.  python art/welt.py
Lage von Fluss, Wegen und Häusern kommt aus plan.py, der Tempel aus der Arena von Winterwacht."""

from orte import ROOT
from welt import O, szene

if __name__ == "__main__":
    text = szene()
    open(ROOT + "/games/weltenflug/scenes/weltenflug.toml", "w", encoding="utf8", newline="\n").write(text)
    print(len(O), "Blöcke")
