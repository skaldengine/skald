"""Brustplatte, Traufen und Spange"""

import numpy as np

from held_form import Form
from sdf import V, rot
from ..form import R, o_
from ..grund import baue, setzen, vorlage, zusammen
from ..ruestung import KASTEN_R, brust, dach, spange, traufen
from ..werk import beide, fest, gussteil, lamellen, seil, spiegel


@baue
def brust_(z):
    return gussteil(
        brust(z),
        KASTEN_R["brust"],
        0.0010,
        105000,
        {2: "o_bronze", 1: "o_gold", 5: "o_jade", 6: "o_gruenspan", 4: "o_dunkel"},
        lambda P: fest(P, chest=1.0),
    )


@baue
def traufen_(z):
    w = lambda P: fest(P, clav_r=0.68, arm_r=0.32)
    out = gussteil(
        traufen(),
        KASTEN_R["traufen"],
        0.0012,
        98000,
        {2: "o_bronze", 1: "o_gold", 5: "o_jade", 6: "o_gruenspan", 0: "o_leder"},
        w,
    )
    for j in range(3):  # Glöckchen an den Ecken
        for a in (-1, 1):
            p = dach(j, a, 1.0) - V(0, 0.012, 0)
            out += setzen(vorlage("glocke"), rot("y", 40 * j), p - V(0, 0.012, 0), 0.72, w) + [
                seil(np.array([p, p - V(0, 0.013, 0)]), 0.0010, w)
            ]
    ax = R.d
    f = V(0, 0, -1)  # Lamellen am Oberarm
    for i in range(5):
        h = 0.105 + 0.032 * i
        rr = 0.080 - 0.0038 * i
        n = 9
        th = np.radians(np.linspace(-118, 118, n + 1) + (12.5 if i % 2 else 0) - 6)
        th = th[: n + (0 if i % 2 else 1)]
        D = np.cos(th)[:, None] * o_ + np.sin(th)[:, None] * f
        Xt = -np.sin(th)[:, None] * o_ + np.cos(th)[:, None] * f
        C = R.A + ax * h + D * (rr + 0.0016 * (np.arange(len(th)) % 2))[:, None]
        Y = np.broadcast_to(-ax, C.shape) * np.cos(0.13) + D * -np.sin(0.13)
        Xx = np.where((np.cross(Xt, Y) * D).sum(1)[:, None] > 0, Xt, -Xt)
        out += lamellen(
            C,
            Xx,
            Y,
            0.037,
            0.050,
            rr,
            20 + i,
            w=lambda P: fest(P, arm_r=1.0),
            oben=i == 0,
            mat="o_lamelle" if i in (1, 3) else "o_bronze",
        )
    return zusammen([spiegel(p) for p in out])


@baue
def spange_(z):
    b = [
        spiegel(p)
        for p in gussteil(
            spange(),
            KASTEN_R["spange"],
            0.0008,
            40000,
            {2: "o_bronze", 1: "o_gold", 5: "o_jade", 6: "o_gruenspan", 4: "o_dunkel", 0: "o_bronze"},
            lambda P: fest(P, fore_r=1.0),
        )
    ]
    if not z:  # rechts nur noch lose Reifen
        S = Form(False)
        [
            S.ring(
                R.E + (R.W - R.E) * h + V(0, 0, 0.002 * i),
                R.d + V(0.1 * i, 0.06, 0.12 * (i - 1)),
                r,
                0.0036 + 0.0008 * (i == 1),
                tag=i % 2 + 1,
            )
            for i, (h, r) in enumerate(((0.90, 0.0275), (0.935, 0.0270), (0.965, 0.0265)))
        ]
        S.rauh(0.0006, 60, 3)
        b += gussteil(
            S,
            ((0.38, 0.92, -0.03), (0.56, 1.08, 0.11)),
            0.0008,
            14000,
            {2: "o_gruenspan", 1: "o_bronze"},
            lambda P: fest(P, fore_r=1.0),
        )
    S = Form(False)
    S.ring(R.F + V(0, 0.035, 0.0), (0.1, 1, 0.05), 0.036, 0.0060, tag=2)
    S.ring(R.F + V(0, 0.050, 0.0), (-0.06, 1, 0.1), 0.0355, 0.0040, tag=1)
    [
        S.ell(R.F + V(np.cos(a) * 0.042, 0.035, np.sin(a) * 0.042), (0.0052,) * 3, 0.001, tag=5)
        for a in np.linspace(0, 6.28, 9)[:-1]
    ]
    return b + beide(
        gussteil(
            S,
            ((0.03, 0.09, -0.05), (0.17, 0.16, 0.09)),
            0.001,
            12000,
            {2: "o_bronze", 1: "o_gold", 5: "o_jade"},
            lambda P: fest(P, shin_r=1.0),
        )
    )
