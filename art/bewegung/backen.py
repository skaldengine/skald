"""Bäckt eine Bewegung: aus wenigen Schlüsselposen wird eine Pose je Bild"""

from .drehung import nz
from .felder import NEUTRAL, V4
from .fuesse import alle_setzen, anzeige
from .gestell import Lage
from .haltung import ZweiteHand, haende_begrenzen, huefte_senken, klinge_heben, koerper_drehen
from .lauf import Lauf
from .leben import nachfedern, zittern
from .pruefen import pose_pruefen, zusammenfassen


def backen(fig, name, c, posen, clips, lint=None):
    """Zeiten und Posen (Engine-Schlüssel) auf festem Raster; lint sammelt Auffälligkeiten"""
    l = Lauf(fig, name, c, posen, clips)
    nachfedern(l)
    zittern(l)
    FQ = alle_setzen(l)
    koerper_drehen(l)
    FE = {f: anzeige(l, FQ[f]) for f in V4}
    links = ZweiteHand(c.get("griff", l.o["griff"]))
    A, funde = [], []
    for i in range(l.N):
        P = {f: (l.out[f][i] if f in l.out else FQ[f][i]).copy() for f in NEUTRAL}
        P["zeig"] = {f: FE[f][i] for f in V4}
        g = Lage(l.R, P)
        if not l.frei:
            g = huefte_senken(l.R, P, g)
        haende_begrenzen(l.R, P, g)
        hand = g.mid + P["hand_r"]
        P["blade"] = klinge_heben(nz(P["blade"]), hand, l.o["waffe"])
        links.fasse(l.R, P, g, hand, P["blade"])
        A.append(P)
        if lint is not None:
            funde += [(l.t[i], m) for m in pose_pruefen(l, P, g, hand)]
    if funde:
        lint += zusammenfassen(name, funde)
    return l.t, A
