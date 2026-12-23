"""Bewegungen der Figuren der Szene ki. Hiebe stammen aus Winterwacht (Held) und Klamm (Wachen), der Rest
steht in posen/*.toml.
-> games/labor/anims/ki_held.toml, ki_wache.toml, ki_leute.toml"""

import os
import re

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))

QUELLEN = {
    "held": [("winterwacht", "wanderer", "stand kampf hieb1 hieb2 hieb3 schwer ausweichen treffer tod")],
    "wache": [
        ("winterwacht", "wanderer", "stand kampf hieb1 hieb2 schwer treffer tod sitzen"),
        ("klamm", "leute", "waermen reden"),
    ],
    "leute": [
        ("klamm", "leute", "stand frieren sitzen winken reden waermen"),
        ("winterwacht", "wanderer", "kampf treffer tod"),
    ],
}


def clips(spiel, datei):
    """Name → Text eines Clips"""
    t = open(f"{ROOT}/games/{spiel}/anims/{datei}.toml", encoding="utf8").read()
    t = "\n".join(z for z in t.splitlines() if not z.startswith("#"))
    return {m[1]: m[0].strip() for m in re.finditer(r"^\[(\w+)\]\n(?:(?!^\[\w+\]$).*\n?)*", t, re.M)}


for n, q in QUELLEN.items():
    aus = ["# Erzeugt von art/labor/ki/posen.py. Achsen: x = rechts, y = oben, z = hinten"]
    for spiel, datei, namen in q:
        c = clips(spiel, datei)
        aus += [c[k] for k in namen.split()]
    with open(f"{HIER}/posen/{n}.toml", encoding="utf8") as f:
        aus.append(f.read().strip())
    with open(f"{ROOT}/games/labor/anims/ki_{n}.toml", "w", encoding="utf8", newline="\n") as f:
        f.write("\n".join(aus) + "\n")
