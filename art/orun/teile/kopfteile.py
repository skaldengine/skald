"""Maske, Schädel, Geweih, Krone und Gesicht"""

from held_form import Form
from ..form import MG, R, Satz
from ..grund import KOPF, baue
from ..kopf import KASTEN_KOPF, gesicht, geweih, krone, maske, schaedel
from ..leib import Riss
from ..werk import gussteil


@baue
def maske_(z):
    return gussteil(
        maske(z),
        KASTEN_KOPF["maske"],
        0.00075,
        115000,
        {0: "o_jade", 1: "o_gold", 4: "o_dunkel", 7: "o_naht2" if z else "o_naht", "s": 0.55},
        KOPF,
    )


@baue
def schaedel_(z):
    return gussteil(
        schaedel(),
        KASTEN_KOPF["schaedel"],
        0.00100,
        95000,
        {0: "o_knochen", 1: "o_zahn", 2: "o_bronze", 4: "o_knochen"},
        KOPF,
    )


@baue
def geweih_(z):
    return gussteil(geweih(z), KASTEN_KOPF["geweih"], 0.0021, 80000, {0: "o_geweih", 1: "o_gold", 2: "o_bronze"}, KOPF)


@baue
def krone_(z):
    return gussteil(
        krone(z),
        KASTEN_KOPF["krone"],
        0.0013,
        85000,
        {2: "o_bronze", 1: "o_gold", 5: "o_jade", 3: "o_sinter", 4: "o_dunkel"},
        KOPF,
    )


@baue
def gesicht_(z):
    w = lambda P: R.weights(P, ["head", "neck", "chest"], 0.06)
    S = gesicht(z)
    S = Riss(S, Satz(None, MG).P(2.6, 0.95, 7.0), 0.034, seed=5, f=62.0, breit=0.075, tief=0.0016, m=6) if z else S
    out = gussteil(
        S,
        KASTEN_KOPF["gesicht"],
        0.0012 if z else 0.0020,
        95000 if z else 24000,
        {0: "o_haut", 1: "o_zahn", 4: "o_dunkel", 6: "o_riss"},
        w,
    )
    if z:
        E = Form(False)
        G = Satz(E, MG)
        G.E(2.6, 0.95, 5.7, 0.62, 0.52, 0.5)
        G.E(2.45, 1.15, 5.5, 0.8, 0.35, 0.4, 0.3)
        G.E(2.8, 0.7, 5.5, 0.5, 0.5, 0.4, 0.3)
        E.rauh(0.0016, 130, 3)
        out += gussteil(E, ((-0.02, 1.64, -0.16), (0.09, 1.76, -0.08)), 0.0006, 6000, {0: "o_glut"}, KOPF)
    return out
