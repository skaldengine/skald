"""Alle Häuser der Stadt.  python art/labor/simulation/haeuser.py [name …]"""

import sys
import numpy as np
from bauteile import holzstapel
from fachwerk import haus
from form import Form
from haeuser_land import fluegel, hof, holzfaeller, muehle, schaefer
from haeuser_stadt import baecker, brauer, brunnen, heiler, kirche, markt, schule, wache, weber, wirtshaus
from mauerwerk import bruecke, pfeiler, stadtmauer, stadtturm, tor

# b entlang der Straße, t tief: muss zu `size` in sims/simulation.toml passen
WOHNEN = [
    # b, t, Stock, Giebel, Putz, Dach, Läden, steil, unten, Gauben, Walm
    (8, 9, 2, False, "a", "ziegel", "a", 50, "putz", 1, 0),
    (8, 9, 2, True, "b", "ziegel", "b", 54, "putz", 0, 0),
    (8, 9, 2, True, "c", "ziegel", "c", 52, "mauer", 0, 0.35),
    (8, 9, 2, False, "d", "ziegel", "b", 48, "mauer", 2, 0),
    (8, 9, 2, True, "e", "ziegel", "a", 56, "putz", 0, 0),
    (8, 9, 2, False, "b", "ziegel", "c", 52, "putz", 0, 0.45),
    (8, 9, 2, False, "f", "ziegel", "a", 50, "putz", 2, 0),
    (8, 9, 2, True, "a", "ziegel", "c", 55, "mauer", 0, 0),
]
GROSS = [
    (10, 11, 3, True, "a", "ziegel", "b", 54, "mauer", 0, 0),
    (10, 11, 3, False, "c", "ziegel", "a", 50, "mauer", 3, 0),
    (10, 11, 3, True, "d", "ziegel", "c", 52, "putz", 0, 0.3),
    (10, 11, 3, False, "e", "ziegel", "b", 52, "putz", 2, 0.4),
]


def wohnen(z, seed):
    f = Form(seed)
    b, t, stock, giebel, putz, ziegel, laden, steil, unten, gauben, walm = z
    haus(
        f,
        b - 0.7,
        t - 1.0,
        stock,
        giebel,
        "putz_" + putz,
        ziegel,
        "laden_" + laden,
        steil,
        0.3,
        unten,
        seed,
        gauben,
        walm,
    )
    # Bank, Holzstapel oder Fass vor oder neben dem Haus
    r = np.random.default_rng(seed)
    if r.random() < 0.6:
        x = r.uniform(-0.25, 0.25) * b
        f.kasten("bretter", (x, 0.45, -t / 2 + 0.25), (0.7, 0.04, 0.17))
        for s in (-1, 1):
            f.kasten("bretter", (x + s * 0.55, 0.2, -t / 2 + 0.25), (0.05, 0.22, 0.15))
    if r.random() < 0.7:
        holzstapel(f, r.uniform(-0.2, 0.2) * b, t / 2 - 0.05, 1.8, 4)
    return f


ALLES = {f"haus_{i}": (lambda i=i: wohnen(WOHNEN[i], 11 + i)) for i in range(len(WOHNEN))}
ALLES |= {f"gross_{i}": (lambda i=i: wohnen(GROSS[i], 31 + i)) for i in range(len(GROSS))}
ALLES |= {f"hof_{i}": (lambda i=i: hof(i + 1)) for i in range(4)}
ALLES |= {f"schaefer_{i}": (lambda i=i: schaefer(i + 3)) for i in range(2)}
ALLES |= {f"baecker_{i}": (lambda i=i: baecker(i + 4)) for i in range(2)}
ALLES |= {f"weber_{i}": (lambda i=i: weber(i + 6)) for i in range(2)}
ALLES |= {f"holz_{i}": (lambda i=i: holzfaeller(i + 2)) for i in range(2)}
ALLES |= {f"wirt_{i}": (lambda i=i: wirtshaus(i + 8)) for i in range(2)}
ALLES |= dict(muehle=lambda: muehle(3), fluegel=fluegel, brauer=lambda: brauer(9), markt=lambda: markt(2),
              brunnen=lambda: brunnen(4), schule=lambda: schule(12), heiler=lambda: heiler(13), wache=lambda: wache(14),
              tor=lambda: tor(15), kirche=lambda: kirche(16), bruecke=bruecke, pfeiler=pfeiler,
              stadtmauer=stadtmauer, stadtturm=stadtturm)

if __name__ == "__main__":
    for n, g in ALLES.items():
        if len(sys.argv) < 2 or n in sys.argv[1:]:
            g().schreibe(n)
