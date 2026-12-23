"""Bremstafeln, Banden, Streckenposten und Pylone entlang der Strecke -> games/labor/scenes/fahrzeug/tafeln.toml.
Die Plätze rechnet `skald track beside`; Meter zählen wie bei [[wall]] in tracks/fahrzeug_ring.toml."""

import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
TO = os.path.join(ROOT, "games", "labor", "scenes", "fahrzeug", "tafeln.toml")
SKALD = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target", "release", "skald")

# (Beginn der Kurve, äußere Seite, Tafeln)
CORNERS = [
    (656, "left", (150, 100, 50)),
    (952, "right", (100, 50)),
    (1318, "left", (150, 100, 50)),
    (1784, "right", (150, 100, 50)),
    (1942, "left", (100, 50)),
    (2358, "right", (150, 100, 50)),
    (2674, "left", (100, 50)),
]
# (von, bis, Seite, Abstand, Höhe): Banden stehen hinter der Planke und sehen darüber hinweg
BANNERS = [
    (60, 116, "right", 9.7, 0.5),
    (132, 188, "right", 9.7, 0.5),
    (340, 414, "right", 9.7, 0.5),
    (440, 520, "right", 9.7, 0.5),
    (640, 790, "left", 21.4, 0.9),
    (960, 1012, "right", 9, 0),
    (1050, 1112, "right", 9, 0),
    (1300, 1420, "left", 8.7, 0.5),
    (1450, 1520, "left", 8.7, 0.5),
    (1900, 2005, "left", 7.7, 0.5),
    (2400, 2545, "right", 16.2, 0.5),
    (2740, 2900, "left", 19.9, 0.9),
]
POSTS = [
    (775, "left", 24.5),
    (1110, "right", 13),
    (1420, "left", 13),
    (2082, "left", 11),
    (2450, "right", 20),
    (2920, "left", 23),
]
CONES = [
    (738, 762, "right"),
    (1032, 1050, "left"),
    (1412, 1436, "right"),
    (1996, 2020, "right"),
    (2440, 2462, "left"),
    (2815, 2840, "right"),
]


def beside(a, b, side, gap, every=10.0, up=0.0, face="road"):
    args = [SKALD, "--game", "labor", "track", "beside", "fahrzeug_ring", "--from", a, "--to", b, "--side", side]
    args += ["--gap", gap, "--every", every, "--raise", up, "--face", face]
    out = subprocess.run([str(x) for x in args], cwd=ROOT, capture_output=True, text=True, encoding="utf8")
    if out.returncode:
        sys.exit(out.stdout + out.stderr)
    return json.loads(out.stdout)["rows"].split("\n")


def place(note, keys, rows):
    return f'# {note}\n[[place]]\ncolumns = "model x y z yaw"\n{keys}rows = """\n' + "\n".join(rows) + '\n"""\n'


boards = [
    f"fahrzeug_tafel{d} {r}"
    for s, side, ds in CORNERS
    for d in ds
    for r in beside(s - d, s - d, side, 4.2, face="drivers")
]
banners = []
for k, (a, b, side, gap, up) in enumerate(BANNERS):
    for i, r in enumerate(beside(a, b, side, gap, 6.15, up)):
        # Eine Firma kauft drei Tafeln nebeneinander
        banners.append(f"fahrzeug_bande{(k * 2 + i // 3) % 6} {r}")
posts = [f"fahrzeug_posten {r}" for s, side, gap in POSTS for r in beside(s, s, side, gap)]
cones = [f"fahrzeug_pylon {r}" for a, b, side in CONES for r in beside(a, b, side, 1.9, 6.0, 0.01)]
text = "# Boards, banners, marshal posts and cones along the track. Written by art/labor/fahrzeug/tafeln.py\n"
text += place("Metres to the corner", "", boards)
text += place("Banners behind the rails", "", banners)
text += place("Marshal posts", 'collider = { shape = "mesh" }\n', posts)
text += place(
    "Cones mark the inside of the corners and fly when they are hit",
    'mass = 1.8\ncollider = { shape = "box", size = [0.17, 0.25, 0.17], offset = [0, 0.25, 0] }\n',
    cones,
)
os.makedirs(os.path.dirname(TO), exist_ok=True)
with open(TO + ".neu", "w", encoding="utf8", newline="\n") as f:
    f.write(text)
os.replace(TO + ".neu", TO)
print(len(boards), "Tafeln,", len(banners), "Banden,", len(posts), "Posten,", len(cones), "Pylone")
