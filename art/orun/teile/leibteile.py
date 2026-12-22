"""Arme, Füße und Rumpf"""

import numpy as np

from held_form import Form, nz
from sdf import V
from ..form import PROF, R
from ..grund import baue
from ..kopf import Umbau
from ..leib import KASTEN_L, fuss, hand_l, hand_r, klaue, rumpf_z
from ..werk import beide, glatt_w, gussteil, spiegel

HAND = lambda n: lambda P: R.weights(P, ["arm_" + n, "fore_" + n, "hand_" + n, "fingers_" + n], 0.026)


@baue
def arme(z):
    m = {0: "o_haut", 1: "o_nagel"}
    l = [spiegel(p) for p in gussteil(hand_l(), KASTEN_L["hand_l"], 0.0010, 68000, m, HAND("r"))]
    return l + (
        gussteil(
            klaue(),
            KASTEN_L["klaue"],
            0.0011,
            150000,
            {0: "o_schuppe", 1: "o_kralle", 2: "o_haut", 4: "o_riss"},
            lambda P: R.weights(P, ["clav_r", "arm_r", "fore_r", "hand_r", "fingers_r"], 0.030),
        )
        if z
        else gussteil(hand_r(), KASTEN_L["hand_r"], 0.0010, 62000, m, HAND("r"))
    )


@baue
def fuesse(z):
    return beide(
        gussteil(
            fuss()
            if z
            else Umbau(
                fuss(),
                lambda p: 0.0035 * np.abs(nz(p, (12, 34, 12), 3, 0.5, 6)) * (p[:, 1] > 0.44),
                0.012,
                lambda p, m: np.where((m == 0) & (p[:, 1] > 0.44 + 0.02 * nz(p, 20, 2)), 2, m),
            ),
            KASTEN_L["fuss"],
            0.0015,
            26000,
            {0: "o_haut", 1: "o_nagel", 2: "o_leinen2"},
            lambda P: R.weights(P, ["leg_r", "shin_r", "foot_r", "toe_r"], 0.05),
        )
    )


@baue
def rumpf(z):
    w = glatt_w(["hips", "spine", "chest", "neck", "clav", "arm"], 0.07)
    if z:
        return gussteil(
            rumpf_z(),
            KASTEN_L["rumpf_z"],
            0.0014,
            170000,
            {0: "o_haut", 1: "o_rippe", 2: "o_fleisch", 3: "o_glut", 4: "o_riss"},
            w,
        )
    # Untergewand am Oberkörper: über der Brust gekreuzt, in Zugfalten
    S = Form()
    S.rumpf(PROF, 0.010)
    S.kurve([R.A - R.d * 0.05, R.A + R.d * 0.03], [0.046, 0.036], 0.05, glatt=False)
    S.ell((0, 1.36, 0.115), (0.105, 0.11, 0.062), 0.05, sp=False)
    S.kurve([(0, 1.44, 0.045), (0, 1.52, 0.030)], [0.075, 0.056], 0.03, sp=False)
    S.ebene((0, 0.93, 0), (0, -1, 0), 0.01)
    S.ebene(R.A + R.d * 0.09, R.d, 0.004)
    for i, o in enumerate((0.0, 0.010, 0.021)):
        [
            S.kurve(
                [
                    V(s * (0.062 + o), 1.535 - o * 0.4, 0.02),
                    V(s * (0.054 + o), 1.50, -0.030),
                    V(s * (0.020 + o), 1.43, -0.070),
                    V(-s * (0.045 - o), 1.33, -0.105),
                ],
                [0.0055, 0.0065, 0.0065, 0.006],
                0.004,
                sp=False,
                form=1.7,
            )
            for s in (1, -1)
        ]
    out = gussteil(
        Umbau(S, lambda p: 0.006 * np.abs(nz(p, (13, 26, 13), 3, 0.5, 4)) - 0.002 + 0.0012 * nz(p, 60, 3, s=5), 0.02),
        ((-0.27, 0.92, -0.17), (0.27, 1.58, 0.22)),
        0.0025,
        24000,
        {0: "o_leinen2"},
        w,
    )
    for p in out:  # linke Schulter: unter der Schale der Traufen weg, sonst drückt sie in der Bewegung durch
        weg = (p.pos[:, 0] < -0.122) & (p.pos[:, 1] > 1.37)
        p.tris = p.tris[~weg[p.tris].any(1)]
    return out
