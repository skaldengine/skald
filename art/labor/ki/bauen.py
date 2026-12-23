"""Alles für die Szene ki der Reihe nach.  python art/labor/ki/bauen.py [mauern|holz|waffen|boden|leihen|koerper] …"""

import os
import sys

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path[:0] = [ROOT + "/art", HIER]
import figure  # zuerst: stellt ein, wie viel gerechnet wird
import holz
import mauern
import skraw
import waffen

FORMEN = dict(
    mauer0=lambda: mauern.mauer(11),
    mauer1=lambda: mauern.mauer(23),
    bresche=mauern.bresche,
    ecke=mauern.ecke,
    torbau=mauern.torbau,
    treppe=mauern.treppe,
    steg=holz.steg,
    fluegel=holz.fluegel,
    dach=holz.dach,
    pult=holz.pult,
    siegelstein=holz.siegelstein,
    speer=waffen.speer,
    schwert=waffen.schwert,
    bogen=waffen.bogen,
    pfeil=waffen.pfeil,
    helm=waffen.helm,
    koecher=waffen.koecher,
)


def form(n):
    t = FORMEN[n]()
    skraw.write(f"{ROOT}/games/labor/models/ki_{n}.skraw", t if isinstance(t, list) else [t])


if __name__ == "__main__":
    import multiprocessing as mp

    A = sys.argv[1:]
    L = [n for n in FORMEN if not A or n in A]
    if L:
        with mp.Pool(min(4, len(L))) as p:
            p.map(form, L, 1)
    if not A or "boden" in A:
        import gelaende

        gelaende.bauen()
    if not A or "koerper" in A:
        import koerper

        koerper.bauen()
    if not A or "leihen" in A:
        import leihen

        for n in leihen.NAMEN:
            leihen.leihe(n)
