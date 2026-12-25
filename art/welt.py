import szenen
from orte import ROOT
from welt import O, szene

if __name__ == "__main__":
    szenen.schreibe(ROOT + "/games/weltenflug", "weltenflug", szene())
    print(len(O), "Blöcke")
