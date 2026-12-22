"""Der Lindwurm: geflügelter Drache, 26 m Spannweite, rund 17 m lang. Leib, Kopf und Glieder aus Abstandsfunktionen,
Schuppen als Verschiebung, Flughaut als Tuch zwischen den Fingern. Texturen: art/lindwurm_haut.py"""

import leise  # zuerst: stellt ein, wie viel gerechnet wird, bevor numpy geladen ist

from .skelett import (
    ART,
    BAL,
    BON,
    ELL,
    F,
    FEIN,
    FER,
    FING,
    GL,
    HAND,
    HUE,
    IDX,
    KNI,
    LS,
    NS,
    PI,
    POS,
    SCH,
    V,
    ZEHEN,
    bone,
    einheit,
    gl,
    ss,
)
from .rumpf import BR, OB, UN, ZS, d_arm, d_bein, d_leib, koerper, radius
from .schaedel import AUGE, lippe, oberkopf, unterkiefer
from .relief import narben, schuppen
from .netze import bogen, dorn, fest, gewichte, gitter, kurve, normalen, rohr, spur, tuch, vier, wirbel
from .fluegel import ARM, FK, am_leib, auf, feld, fg, finger, huelle, vorhaut, zwischen_fingern
from .tier import auge, kopf, leib, richte, zaehne
from .dornen import hoerner, kopfhoerner, krallen, nasenhoecker, rueckenkamm
