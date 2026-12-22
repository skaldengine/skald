"""Stellt die Szene von Weltenflug zusammen."""

from . import bauten, beiwerk, bewuchs, dorf, felsen
from .schreiber import KOPF, O


def szene():
    """Ganze Szene als Text. Die Reihenfolge zählt: Alle Abschnitte teilen sich zwei Würfel"""
    O[:] = [KOPF]
    dorf.tal()
    dorf.haeuser()
    dorf.laternen()
    dorf.platz()
    dorf.kram()
    dorf.zaeune()
    bauten.turm_burg()
    bauten.tempel()
    felsen.burgfelsen()
    felsen.haenge()
    felsen.ufer()
    felsen.schlucht()
    beiwerk.am_ufer()
    bauten.muehle_tor()
    bauten.lichterketten()
    beiwerk.an_haeusern()
    beiwerk.efeu()
    bewuchs.kiefern()
    bewuchs.steine_kraut()
    bewuchs.laubholz()
    bewuchs.tempelrand()
    return "\n".join(O)
