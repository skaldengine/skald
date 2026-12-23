"""Bürger als stehende Posen: gehen, tragen, herumstehen. Dazu das Pferdefuhrwerk. Aus Schläuchen um Gelenke, nur numpy.
python art/labor/simulation/leute.py [name …]"""

import sys
from figur import SCHRITTE, STEHEN, Pose, figur
from form import Form
from fuhrwerk import fuhrwerk

# Art, Farbe des Kleids, zweite Farbe, Kopf, was dazukommt, Körperbau. Andere Farben tragen sie durch `paints` in
# games/labor/sims/simulation.toml
LEUTE = dict(
    mann_a=("mann", "stoff_rost", "stoff_grau", "stroh", ("schurz", "bart"), (1.06, 1.12)),
    mann_b=("mann", "stoff_blau", "stoff_braun", "kapuze", ("tasche", "mantel"), (0.97, 0.95)),
    mann_c=("mann", "stoff_gruen", "stoff_grau", "filz", ("tasche", "bart"), (1.12, 1.3)),
    frau_a=("frau", "stoff_rot", "leinen", "haube", ("schuerze",), (1.0, 1.0)),
    frau_b=("frau", "stoff_blau", "leinen", "zopf", ("schuerze", "umhang"), (0.94, 0.93)),
    frau_c=("frau", "stoff_ocker", "stoff_braun", "haube", ("umhang",), (1.12, 1.2)),
    kind_a=("kind", "stoff_ocker", "stoff_grau", "haar", (), (0.96, 0.98)),
    kind_b=("kind", "stoff_gruen", "stoff_braun", "zopf", ("umhang",), (0.94, 0.95)),
)


def leute(name):
    art, farbe, zweit, hut, dazu, bau = LEUTE[name]
    kopf = 0.72 if art == "kind" else 1.0
    for i in range(SCHRITTE):
        for was, traegt in (("geht", False), ("traegt", True)):
            if art == "kind" and traegt:
                continue
            f = Form(7)
            f.stelle(k=kopf)
            figur(f, Pose(i / SCHRITTE, traegt), art, farbe, zweit, hut, traegt, dazu, bau)
            f.schreibe(f"{name}_{was}_{i}")
    for i in range(STEHEN):
        f = Form(7)
        f.stelle(k=kopf)
        figur(f, Pose(None, False, i / STEHEN), art, farbe, zweit, hut, False, dazu, bau)
        f.schreibe(f"{name}_steht_{i}")


if __name__ == "__main__":
    for n in LEUTE:
        if len(sys.argv) < 2 or n in sys.argv[1:]:
            leute(n)
    if len(sys.argv) < 2 or "karren" in sys.argv[1:]:
        for i in range(SCHRITTE):
            fuhrwerk(i / SCHRITTE, False).schreibe(f"karren_leer_{i}")
            fuhrwerk(i / SCHRITTE, True).schreibe(f"karren_voll_{i}")
