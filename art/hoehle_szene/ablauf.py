"""Setzt die Szene zusammen"""

import numpy as np

import szenen
from orte import ROOT
from .bauwerk import bruestung, feuerschalen, rohbau, tageslicht
from .buch import Buch, KOPF
from .gestein import kristalle, rand_oeffnung, tropfsteine
from .gewaesser import dunst, uferbewuchs, wasser
from .knochen import gerippe, ketten
from .raenge import figuren, galerien
from .schmuck import ampeln, behang


def szene():
    r = np.random.default_rng(7)
    buch = Buch()
    tab, ding, licht, huelle = buch.tab, buch.ding, buch.licht, buch.huelle
    rohbau(ding)
    wasser(tab)
    tageslicht(licht)
    feuerschalen(r, ding, huelle)
    bruestung(r, ding, huelle)
    gerippe(r, ding)
    ketten(r, ding)
    figuren(ding, licht)
    galerien(r, ding, licht)
    tropfsteine(r, ding)
    uferbewuchs(r, ding)
    kristalle(r, ding)
    behang(r, ding)
    ampeln(r, ding, licht)
    rand_oeffnung(r, ding)
    dunst(tab)
    szenen.schreibe(ROOT + "/games/klamm", "hoehle", KOPF + "\n".join(buch.T), andere=("gang", "geschichte"))
    print("Szene:", len(buch.T), "Einträge,", buch.lichter, "Lichter")
