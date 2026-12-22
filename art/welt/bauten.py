"""Turm, Burg und Tempel, dazu Mühle, Tor, Masten und Lichterketten"""

import tomllib

import numpy as np
from orte import ROOT

from .gelaende import hoehe
from .lage import LA, ah, ax, az, dreh, h0, tx, tz, x0, z0
from .schreiber import block, ent, frei, titel


def turm_burg():
    """Turm mit Leuchtfeuer und die Burg auf ihrem Felsen"""
    titel("Turm und Burg")
    ent(
        "turm",
        tx,
        tz,
        100,
        name="turm",
        glow=1,
        light=dict(pos=[0, 13.4, 0], power=22, range=26, **{**LA, "radius": 0.3}),
    )
    block("entity", name="burg", model="burg", pos=[ax, ah + 0.2, az], rot=[-28, 0, 0], glow=1, snow=0.75)


def tempel():
    """Der Tempel: übernimmt die Arena aus Winterwacht und stellt das Schwert hinein"""
    titel("Tempel: die Arena aus Winterwacht")
    A = tomllib.load(open(ROOT + "/games/winterwacht/scenes/winterwacht.toml", "rb"))
    for e in A["entity"]:
        p = e.get("pos", [0, 0, 0])
        if e.get("character") or e.get("model") in (None, "terrain", "mountains", "sword") or p[2] > 18:
            continue
        e = dict(e)
        e["pos"] = [p[0] + x0, p[1] + (0 if e.get("ground") else h0), p[2] + z0]
        e.pop("tags", None)
        e["name"] = "t_" + e["name"] if e.get("name") else None
        if e["model"] in ("bannkreis",) or "menhir" in e["model"]:
            e["glow"] = 1.0
        block("entity", **e)
    block(
        "entity",
        name="schwert",
        model="sword",
        pos=[x0, h0 + 1.43, z0],
        rot=[0, 0, -90],
        glow=1.6,
        snow=0,
        light=dict(pos=[0, 0, 0], color=[0.3, 0.7, 1.0], power=6, radius=0.2, range=9),
    )


def muehle_tor():
    """Mühle und Dorftor"""
    titel("Mühle, Tor, Masten, Lichterketten")
    MU = (-26.5, -50.0, 38.0)
    frei("muehle", MU[0], hoehe(*MU[:2]) - 0.15, MU[1], MU[2], name="muehle", glow=1, snow=0.8)
    dx, dz = dreh(0, 2.42, MU[2])
    frei("fluegel", MU[0] + dx, hoehe(*MU[:2]) - 0.15 + 8.6, MU[1] + dz, MU[2], name="fluegel", snow=0.35)
    TO = (3.0, -44.6, 3.0)
    frei("holztor", TO[0], hoehe(*TO[:2]) - 0.1, TO[1], TO[2], name="tor", glow=1, snow=0.7)
    for s in (-1, 1):
        block(
            "entity",
            model="handlaterne",
            pos=[TO[0] + 1.5 * s, hoehe(*TO[:2]) + 2.0, TO[1]],
            visible=False,
            light=dict(pos=[0, 0.45, 0], power=4.5, range=10, **LA),
        )


def lichterketten():
    """Masten und die Lichterketten dazwischen"""
    MA = [(-10.6, -0.6, 200), (3.6, -3.4, 250), (5.0, 7.9, 300), (-8.9, 14.6, 120)]
    for x, z, a in MA + [(-0.4, -48.8, 20), (6.6, -48.6, 160), (13.0, 47.6, 200), (9.0, 52.6, 220)]:
        ent("mast", x, z, a, snow=0.5, wind=True)
    for i in range(4):
        a, b = np.array(MA[i][:2]), np.array(MA[(i + 1) % 4][:2])
        c = (a + b) / 2
        L = np.linalg.norm(b - a)
        m = "lichter0" if L < 12.6 else "lichter1"
        frei(
            m,
            c[0],
            5.05,
            c[1],
            float(np.degrees(np.arctan2(-(b - a)[1], (b - a)[0]))),
            scale=L / (11 if m == "lichter0" else 14) * 0.985,
            name="kette_%d" % i,
            glow=1,
            snow=0,
            wind=True,
            light=dict(pos=[0, -1.0, 0], color=[1, 0.50, 0.20], power=7, radius=0.8, range=15),
        )
