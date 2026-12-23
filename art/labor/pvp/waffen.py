"""Die Waffen der Arena. Lauf nach −z, oben y, Ursprung in der Mitte der Greifhand.
Jede gibt es zweimal: pvp_<name> ganz, für die Hand der Figur, und pvp_<name>_ich ohne die beweglichen Teile, die
in der Ich-Ansicht einzeln stehen.   python art/labor/pvp/waffen.py [--blick]"""

import glob
import os
import sys

import numpy as np

import gltf
from flinte import FLINTE_SCHAFT, FLINTE_VERSCHLUSS, flinte, flinte_schaft, flinte_verschluss
from formen import Waffe
from orte import ROOT
from smg import SMG_MAGAZIN, SMG_VERSCHLUSS, smg, smg_magazin, smg_verschluss
from waffen_teile import MESSING, patrone


# ---------------- Geholt: Gewehr, Pistole, Machete, Granate (Poly Haven, CC0)
def quelle(n):
    f = glob.glob(os.path.join(ROOT, "cache", "pvp_quellen", n, "*.gltf"))[0]
    return {(a, b): (P, N, uv, T) for a, b, P, N, uv, T in gltf.lies(f)}


def nimm(w, q, namen, stoff, um, dreh=lambda v: np.stack([v[:, 2], v[:, 1], -v[:, 0]], 1), nur=""):
    for (a, b), (P, N, uv, T) in q.items():
        if a in namen and (not nur or b.endswith(nur)):
            s = stoff if isinstance(stoff, str) else stoff[b]
            w._dazu(s, dreh(P) - np.asarray(um, float), dreh(N), T, uv=uv)


G = "bolt_action_rifle_7_62"
GEWEHR = {G: "pvp_gewehr", G + "_accesories": "pvp_gewehr_accesories", G + "_accesories_glass": "pvp_waffe_glas"}
GRIFF = np.array([0, -0.014, 0.352])
SCHLOSS = np.array([0, 0.0520, 0.225])
P3 = "service_pistol_"
PISTOLE = np.array([0, 0.140, 0.018])


def gewehr(w, teile=True):
    q = quelle(G)
    nimm(w, q, (G, G + "_scope", G + "_wrap", G + "_trigger"), GEWEHR, GRIFF)
    if teile:
        nimm(w, q, (G + "_bolt_a", G + "_bolt_b"), GEWEHR, GRIFF)


def pistole(w, teile=True):
    q = quelle("service_pistol")
    nimm(w, q, (P3 + "pistol_b", P3 + "hammer_b", P3 + "trigger_b"), "pvp_pistole", PISTOLE)
    if teile:
        nimm(w, q, (P3 + "slide_b",), "pvp_pistole", PISTOLE)
        nimm(w, q, (P3 + "magazine_empty",), "pvp_pistole", PISTOLE + [0, 0, 0.0930])


def fertig():
    w = Waffe()
    smg(w)
    w.schreibe("pvp_smg_ich")
    smg_verschluss(w, SMG_VERSCHLUSS)
    smg_magazin(w, SMG_MAGAZIN)
    w.schreibe("pvp_smg")
    w = Waffe()
    flinte(w)
    w.schreibe("pvp_flinte_ich")
    flinte_schaft(w, FLINTE_SCHAFT)
    flinte_verschluss(w, FLINTE_VERSCHLUSS)
    w.schreibe("pvp_flinte")
    for n, f in (
        ("smg_verschluss", smg_verschluss),
        ("smg_magazin", smg_magazin),
        ("flinte_schaft", flinte_schaft),
        ("flinte_verschluss", flinte_verschluss),
    ):
        w = Waffe()
        f(w)
        w.schreibe("pvp_" + n)
    w = Waffe()
    patrone(w, np.zeros(3), np.eye(3))
    w.schreibe("pvp_patrone")
    w = Waffe()
    w.dreh(
        MESSING,
        [
            (0.0095, 0),
            (0.0095, 0.0049),
            (0.0085, 0.0049),
            (0.0080, 0.0042),
            (0.0070, 0.0049),
            (-0.0095, 0.0047),
            (-0.0095, 0.0040),
            (0.004, 0.0040),
            (0.004, 0),
        ],
        n=14,
    )
    w.schreibe("pvp_huelse")
    for n, f in (("gewehr", gewehr), ("pistole", pistole)):
        for z, t in (("", True), ("_ich", False)):
            w = Waffe()
            f(w, t)
            w.schreibe("pvp_" + n + z)
    q = quelle(G)
    w = Waffe()
    nimm(w, q, (G + "_bolt_a", G + "_bolt_b"), GEWEHR, SCHLOSS)
    w.schreibe("pvp_gewehr_schloss")
    print("Schloss bei", SCHLOSS - GRIFF)
    w = Waffe()
    nimm(w, q, (G + "_bullet_54mm",), GEWEHR, np.array([0, -0.0545, 0.200]))
    w.schreibe("pvp_gewehr_patrone")
    q = quelle("service_pistol")
    w = Waffe()
    nimm(w, q, (P3 + "slide_b",), "pvp_pistole", PISTOLE)
    w.schreibe("pvp_pistole_schlitten")
    w = Waffe()
    nimm(w, q, (P3 + "magazine_empty",), "pvp_pistole", PISTOLE + [0, 0, 0.0930])
    w.schreibe("pvp_pistole_magazin")
    w = Waffe()
    nimm(
        w,
        quelle("machete"),
        ("machete",),
        "pvp_machete",
        [0, 0, 0.145],
        lambda v: np.stack([-v[:, 0], -v[:, 2], -v[:, 1]], 1),
    )
    w.schreibe("pvp_machete")
    w = Waffe()
    nimm(w, quelle("stick_grenade"), ("stick_grenade",), "pvp_granate", [0, 0.03, 0], lambda v: v)
    w.schreibe("pvp_granate")


if __name__ == "__main__":
    fertig()
    if "--blick" in sys.argv:
        import punktbild

        for n in ("smg", "flinte", "pistole", "gewehr", "machete"):
            punktbild.bild(punktbild.modell("pvp_" + n), ("rechts", "links", "auge", "oben"), 330).save(
                "cache/pvp_w_%s.png" % n
            )
