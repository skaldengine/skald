"""Bewegungen der Figuren der Szene netz: Stehen, Taumeln und Fallen von den Leuten der Szene ki, Werfen und Jubeln
aus werfen.toml. -> games/labor/anims/netz_spieler.toml"""

import os
import re

HIER = os.path.dirname(os.path.abspath(__file__))
ANIMS = os.path.join(HIER, "../../../games/labor/anims")


def lies(p):
    with open(p, encoding="utf8") as f:
        return "\n".join(z for z in f.read().splitlines() if not z.startswith("#"))


leute = lies(f"{ANIMS}/ki_leute.toml")
clips = {m[1]: m[0].strip() for m in re.finditer(r"^\[(\w+)\]\n(?:(?!^\[\w+\]$).*\n?)*", leute, re.M)}
aus = ["# Erzeugt von art/labor/netz/posen.py. Achsen: x = rechts, y = oben, z = hinten"]
aus += [clips[k] for k in ("stand", "kampf", "treffer", "tod")]
aus.append(lies(f"{HIER}/werfen.toml").strip())
with open(f"{ANIMS}/netz_spieler.toml", "w", encoding="utf8", newline="\n") as f:
    f.write("\n".join(aus) + "\n")
