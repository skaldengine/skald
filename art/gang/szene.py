"""Schreibt den Gang in beide Szenen. Was im gemeinsamen Stück steht, steht in beiden an derselben Stelle.
Ersetzt alles hinter der Trennzeile, was davor steht, gehört art/klamm.py und art/hoehle.py."""

import glob
import os

import numpy as np

from hoehle.ausgabe import M, SPIEL
from hoehle_szene.buch import wert
from .ausstattung import alles
from .linie import GETEILT, VERSATZ

ZEILE = "# ---- Gang zwischen Schlucht und Tempel, von art/gang.py erzeugt: python art/gang.py szene\n"
RAND = 9.0  # Lichter und Dunst wirken über das Ende hinaus


def szene():
    L = alles()
    for name, teile, ab, bis, weg in (
        ("klamm", ("vorn", "naht"), -9e9, GETEILT[1], VERSATZ),
        ("hoehle", ("naht", "innen"), GETEILT[0], 9e9, 0 * VERSATZ),
    ):
        T = []

        def tab(kopf, k):
            k = {a: (b - weg).round(3) if a == "pos" else b for a, b in k.items()}
            T.append(f"[[{kopf}]]\n" + "".join(f"{a} = {wert(b)}\n" for a, b in k.items()))

        for t in teile:
            for f in sorted(glob.glob(M + f"gang_{t}_*.skraw") + glob.glob(M + f"gang_zeichen_{t}.skraw")):
                tag = "gangwasser" if "wasser" in f else "gang"
                k = dict(model=os.path.basename(f)[:-6], pos=np.zeros(3), tags=[tag])
                tab("entity", k | ({"rt": False} if "zeichen" in f else {}))
            tab(
                "entity",
                dict(
                    model=f"gang_huelle_{t}",
                    pos=np.zeros(3),
                    visible=False,
                    collider=dict(shape="mesh"),
                    tags=["huelle"],
                ),
            )
        n = 0
        for s, kopf, k in L:
            r = RAND if kopf in ("light", "mist") or "model" not in k else 0
            if ab - r <= s < bis + r:
                tab(kopf, k)
                n += "light" in k or kopf == "light"
        datei = SPIEL + f"scenes/{name}.toml"
        alt = open(datei, encoding="utf8").read().split(ZEILE)[0].rstrip()
        open(datei, "w", encoding="utf8", newline="\n").write(alt + "\n\n" + ZEILE + "\n" + "\n".join(T))
        print("Szene", name, len(T), "Einträge im Gang,", n, "Lichter", flush=True)
