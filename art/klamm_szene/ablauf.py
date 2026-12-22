"""Setzt die Szene zusammen"""

import numpy as np

from klamm import SPIEL, UFER, fluss_x, pfad_x
from .buch import Buch, KOPF, f
from .felswaende import karstnadeln, rueckwand, talende, vorspruenge, waende
from .fluss import wasser
from .kessel import bloecke, fallsteine, schwellen, statue
from .polster import felsbewuchs
from .talgrund import talboden, wiesen
from .trittfelsen import trittfelsen
from .uferweg import gangkristalle, inschriften, laternen, totholz, wegsaum


def szene():
    r = np.random.default_rng(7)
    buch = Buch()
    T, ding, wand, streu = buch.T, buch.ding, buch.wand, buch.streu
    waende(ding)
    vorspruenge(r, wand)
    rueckwand(ding)
    karstnadeln(r, T)
    talende(ding)
    statue(ding)
    bloecke(r, ding)
    schwellen(r, ding)
    totholz(r, ding)
    laternen(r, ding)
    inschriften(ding)
    gangkristalle(ding)
    wegsaum(r, ding)
    # ---------------- Bewuchs
    lin = lambda fx: "[" + ", ".join(f([float(fx(z)), float(z)]) for z in range(-24, 77, 5)) + "]"
    FL = lin(fluss_x)
    PF = (
        "["
        + ", ".join(
            f([float(x), float(z)])
            for x, z in [(p[0], p[1]) for p in UFER[:10][::-1]] + [(pfad_x(z), z) for z in range(-14, 77, 5)]
        )
        + "]"
    )
    talgras = dict(wind="true", rt="false", align=0.6, far=26)
    talboden(streu, FL, PF)
    W3, H2 = wiesen(streu, FL, PF, talgras)
    felsbewuchs(streu, talgras, W3, H2)
    fallsteine(ding)
    trittfelsen(ding)
    W = wasser()
    open(SPIEL + "scenes/klamm.toml", "w", encoding="utf8", newline="\n").write(KOPF + "\n".join(T) + "\n" + W)
    print("Szene", len(T), flush=True)
