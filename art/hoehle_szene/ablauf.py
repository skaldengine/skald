"""Setzt die Szene zusammen"""

import numpy as np

from orte import ROOT
from .bauwerk import bruestung, feuerschalen, rohbau, tageslicht
from .buch import Buch, KOPF
from .gestein import kristalle, rand_oeffnung, tropfsteine
from .gewaesser import dunst, uferbewuchs, wasser
from .knochen import gerippe, ketten
from .raenge import figuren, galerien
from .schmuck import ampeln, behang
from .zugang import stollen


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
    # ---------------------------------------------------------------- Stollen
    stollen(r, ding, licht, huelle)
    open(ROOT + "/games/hoehle/scenes/hoehle.toml", "w", encoding="utf8", newline="\n").write(KOPF + "\n".join(buch.T))
    print("Szene:", len(buch.T), "Einträge,", buch.lichter, "Lichter")
