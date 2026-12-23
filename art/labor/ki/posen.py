"""Bewegungen der Figuren der Szene ki. Hiebe stammen aus Winterwacht (Held) und Klamm (Wachen), der Rest steht hier.
-> games/labor/anims/ki_held.toml, ki_wache.toml, ki_leute.toml"""

import os
import re

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))

BEINE = "foot_l = [-0.13, 0, -0.06, 14], foot_r = [0.13, 0, 0.07, -18], knees = [6, 8]"
EIGEN = {
    "held": """# Geduckt: tief in den Knien, die Klinge nach hinten
[schleichen]
base = "stand"
key = [{ t = 0, hips = [0, -0.27, 0.04], hips_rot = [-14, -20, 0], spine = [4, -18, 0], chest = [4, -14, 0], head = [4, 34, 0], hand_l = [-0.24, -0.34, -0.26], hand_r = [0.30, -0.44, 0.02], blade = [0.10, -0.10, 0.99], elbow_l = 20, elbow_r = 26, foot_l = [-0.16, 0, -0.22, 10], foot_r = [0.17, 0, 0.18, -26], knees = [12, 14] }]
[nehmen]
base = "stand"
upper = true
key = [
  { t = 0.0 },
  { t = 0.45, ease = "raus", hand_l = [-0.02, -0.18, -0.52], chest = [-6, -12, 0], head = [0, -6, 0], elbow_l = 14, grip = [0.0, 1.0] },
  { t = 0.75, hand_l = [-0.02, -0.18, -0.52], grip = [1.0, 1.0] },
  { t = 1.3, hand_l = [-0.12, -0.38, -0.18], chest = [3, -1, 0] },
  { t = 1.7 },
]
event = [{ t = 0.7, name = "greifen" }, { t = 1.2, name = "frei" }]
""",
    "wache": """# Speer senkrecht neben dem Fuß
[wache]
key = [{ t = 0, hips = [0, -0.018, 0], hips_rot = [-8, 0, 0], spine = [4, 0, 0], chest = [4, 1, 0], hand_l = [-0.27, -0.50, -0.06], hand_r = [0.33, -0.27, -0.24], blade = [0.03, 1, -0.05], elbow_l = 14, elbow_r = 24, foot_l = [-0.14, 0, -0.04, 14], foot_r = [0.14, 0, 0.05, -18], knees = [4, 5], grip = [0.35, 1.0] }]
# Beidhändig vor dem Leib, die Spitze zum Gegner
[speer]
key = [{ t = 0, hips = [0, -0.12, 0.03], hips_rot = [-38, -5, 0], spine = [6, -5, 0], chest = [8, -3, 0], head = [24, 6, 0], hand_l = [-0.12, -0.26, -0.44], hand_r = [0.20, -0.38, -0.06], blade = [-0.30, 0.12, -0.94], two = 0.0, elbow_l = 20, elbow_r = 40, foot_l = [-0.15, 0, -0.30, 6], foot_r = [0.18, 0, 0.26, -52], knees = [8, 12], grip = [1.0, 1.0] }]
[stoss1]
base = "speer"
key = [
  { t = 0.0 },
  { t = 0.34, ease = "raus", hips = [0.02, -0.14, 0.13], hips_rot = [-56, -4, 0], spine = [-4, -2, 0], chest = [-10, 0, 0], head = [58, 4, 0], hand_r = [0.26, -0.30, 0.16], hand_l = [-0.10, -0.24, -0.34], blade = [-0.24, 0.08, -0.97], elbow_r = 54 },
  { t = 0.44, ease = "halt" },
  { t = 0.56, ease = "rein", hips = [0, -0.21, -0.16], hips_rot = [-12, -10, 0], spine = [10, -10, 0], chest = [16, -6, 0], head = [-6, 14, 0], hand_r = [0.06, -0.22, -0.50], hand_l = [-0.10, -0.24, -0.50], blade = [-0.05, 0.02, -1.0], elbow_r = 18, foot_l = [-0.15, 0, -0.62, 4], move = [0, 0.75] },
  { t = 0.68, ease = "linear", hand_r = [0.05, -0.22, -0.53], move = [0, 0.86] },
  { t = 0.92, ease = "raus", hips = [0, -0.17, -0.02], hand_r = [0.16, -0.32, -0.16], move = [0, 0.86] },
  { t = 1.25, hips = [0, -0.12, 0.03], hips_rot = [-38, -5, 0], spine = [6, -5, 0], chest = [8, -3, 0], head = [24, 6, 0], hand_r = [0.20, -0.38, -0.06], hand_l = [-0.12, -0.26, -0.44], blade = [-0.30, 0.12, -0.94], elbow_r = 40, foot_l = [-0.15, 0, -0.30, 6] },
]
event = [{ t = 0.40, name = "drehen_aus" }, { t = 0.47, name = "an" }, { t = 0.70, name = "aus" }, { t = 0.98, name = "frei" }]
[stoss2]
base = "speer"
key = [
  { t = 0.0 },
  { t = 0.46, ease = "raus", hips = [0.03, -0.10, 0.10], hips_rot = [-66, 2, 0], spine = [-16, 2, 0], chest = [-20, 4, 0], head = [70, 0, 0], hand_r = [0.36, 0.04, 0.10], hand_l = [0.02, 0.02, -0.26], blade = [0.62, 0.62, 0.42], elbow_r = 60, elbow_l = 40 },
  { t = 0.56, ease = "halt" },
  { t = 0.72, ease = "rein", hips = [0, -0.18, -0.10], hips_rot = [0, -8, 0], spine = [10, -8, 0], chest = [14, -6, 0], head = [-10, 10, 0], hand_r = [0.10, -0.22, -0.46], hand_l = [-0.14, -0.30, -0.40], blade = [0.05, -0.02, -1.0], foot_r = [0.18, 0, -0.10, -24], move = [0, 0.65] },
  { t = 0.84, ease = "linear", hips_rot = [34, -8, 0], spine = [20, -8, 0], chest = [24, -4, 0], head = [-46, 10, 0], hand_r = [-0.14, -0.34, -0.36], hand_l = [-0.32, -0.36, -0.22], blade = [-0.92, -0.18, -0.30], move = [0, 0.82] },
  { t = 1.10, ease = "raus", hand_r = [-0.16, -0.36, -0.30], blade = [-0.96, -0.14, 0.02], move = [0, 0.86] },
  { t = 1.55, hips = [0, -0.12, 0.03], hips_rot = [-38, -5, 0], spine = [6, -5, 0], chest = [8, -3, 0], head = [24, 6, 0], hand_r = [0.20, -0.38, -0.06], hand_l = [-0.12, -0.26, -0.44], blade = [-0.30, 0.12, -0.94], elbow_r = 40, elbow_l = 20, foot_r = [0.18, 0, 0.26, -52] },
]
event = [{ t = 0.52, name = "drehen_aus" }, { t = 0.62, name = "an" }, { t = 0.90, name = "aus" }, { t = 1.20, name = "frei" }]
# Bogen: tragen, spannen, lösen. Die Waffe hängt in der linken Hand
[bogen]
key = [{ t = 0, hips = [0, -0.025, 0], hips_rot = [-10, -1, 0], spine = [4, -2, 0], chest = [4, -2, 0], hand_l = [-0.27, -0.42, -0.16], hand_r = [0.26, -0.50, -0.06], blade = [0.1, -0.5, -0.8], blade_l = [0.35, 0.30, -0.88], elbow_l = 16, elbow_r = 12, """ + BEINE + """, grip = [1.0, 0.35] }]
[schuss]
base = "bogen"
key = [
  { t = 0.0 },
  { t = 0.35, ease = "raus", hips = [0, -0.05, 0.02], hips_rot = [-50, 0, 0], chest = [-10, 0, 0], head = [56, 2, 0], hand_l = [-0.10, -0.10, -0.46], hand_r = [0.10, -0.14, -0.40], blade = [-0.9, 0.1, -0.3], blade_l = [0.0, 0.03, -1.0], elbow_l = 6, elbow_r = 60, foot_l = [-0.15, 0, -0.20, 10], foot_r = [0.17, 0, 0.18, -58], grip = [1.0, 0.8] },
  { t = 0.95, ease = "raus", hips_rot = [-66, 2, 0], chest = [-14, 2, 0], head = [76, 0, 0], hand_l = [-0.12, 0.0, -0.58], hand_r = [0.13, 0.02, 0.0], elbow_r = 84 },
  { t = 1.35, ease = "halt" },
  { t = 1.42, ease = "rein", hand_r = [0.22, 0.02, 0.10], grip = [1.0, 0.0] },
  { t = 1.75, hand_l = [-0.12, -0.02, -0.57], hand_r = [0.26, -0.06, 0.10] },
  { t = 2.25, hips = [0, -0.025, 0], hips_rot = [-10, -1, 0], chest = [4, -2, 0], head = [0, 0, 0], hand_l = [-0.27, -0.42, -0.16], hand_r = [0.26, -0.50, -0.06], blade = [0.1, -0.5, -0.8], blade_l = [0.35, 0.30, -0.88], elbow_l = 16, elbow_r = 12, """ + BEINE + """, grip = [1.0, 0.35] },
]
event = [{ t = 1.36, name = "loesen" }, { t = 2.0, name = "frei" }]
""",
    "leute": """# Hämmern an der Werkbank
[arbeiten]
base = "stand"
loop = true
key = [
  { t = 0.0, hips = [0, -0.05, 0], spine = [0, -14, 0], chest = [0, -8, 0], head = [0, -14, 0], hand_l = [-0.12, -0.34, -0.42], hand_r = [0.22, -0.26, -0.40], blade = [0, 0.5, -0.9], elbow_r = 20, grip = [1, 1] },
  { t = 0.45, ease = "raus", chest = [-8, -4, 0], hand_r = [0.28, 0.06, -0.22], blade = [0.1, 0.95, 0.2], elbow_r = 40 },
  { t = 0.62, ease = "rein", chest = [6, -14, 0], hand_r = [0.12, -0.36, -0.44], blade = [0, -0.1, -1.0], elbow_r = 16 },
  { t = 1.05, chest = [0, -8, 0], hand_r = [0.22, -0.26, -0.40], blade = [0, 0.5, -0.9], elbow_r = 20 },
]
event = [{ t = 0.62, name = "schlag" }]
[panik]
key = [{ t = 0, hips = [0, -0.05, 0], hips_rot = [0, -10, 0], spine = [0, -6, 0], chest = [0, -4, 0], head = [0, 12, 0], hand_l = [-0.24, -0.06, -0.30], hand_r = [0.24, -0.06, -0.30], blade = [0, 0.9, -0.3], blade_l = [0, 0.9, -0.3], elbow_l = 30, elbow_r = 30, """ + BEINE + """, grip = [0.1, 0.1] }]
""",
}
QUELLEN = {
    "held": [("winterwacht", "wanderer", "stand kampf hieb1 hieb2 hieb3 schwer ausweichen treffer tod")],
    "wache": [("winterwacht", "wanderer", "stand kampf hieb1 hieb2 schwer treffer tod sitzen"), ("klamm", "leute", "waermen reden")],
    "leute": [("klamm", "leute", "stand frieren sitzen winken reden waermen"), ("winterwacht", "wanderer", "kampf treffer tod")],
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
    aus.append(EIGEN[n].strip())
    with open(f"{ROOT}/games/labor/anims/ki_{n}.toml", "w", encoding="utf8", newline="\n") as f:
        f.write("\n".join(aus) + "\n")
