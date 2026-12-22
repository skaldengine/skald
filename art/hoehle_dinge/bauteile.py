"""Rechnet die Tempelteile als Netze"""

import numpy as np

from sdf import V, box, noise, rot, st
from .tempel import bruecke, bruestung, gebaelk, nische, rahmen, saeule, sockel, thron, tor, treppe
from .werkstatt import alt, fest, fleck


def bau():
    fest("hoehle_saeule", saeule, (-1.8, -0.05, -1.8), (1.8, 7.15, 1.8), 0.034, maske=fleck())

    fest("hoehle_gebaelk", gebaelk, (-3.05, -0.05, -1.95), (3.05, 4.3, 1.95), 0.036, maske=fleck())

    fest("hoehle_nische", nische, (-2.8, -0.05, -1.6), (2.8, 6.3, 0.85), 0.034, maske=fleck())

    fest("hoehle_bruestung", bruestung, (-2.2, -0.05, -0.35), (2.2, 1.75, 0.35), 0.022, maske=fleck(0.9))

    fest(
        "hoehle_treppe",
        treppe,
        (-4.9, -0.9, 20.3),
        (4.9, 3.6, 27.3),
        0.042,
        maske=lambda P, N: st(0.1, 0.6, noise(P, 0.5, 3)) * (N[:, 1] > 0.6),
    )

    fest("hoehle_tor", tor, (-7.6, -0.05, -1.9), (7.6, 11.6, 1.8), 0.048, maske=fleck(0.6))

    fest("hoehle_sockel", sockel, (-0.85, -0.05, -0.85), (0.85, 1.1, 0.85), 0.018, maske=fleck(1.2))

    fest("hoehle_thron", thron, (-7.6, -0.05, -5.6), (7.6, 9.4, 5.8), 0.05, maske=fleck(0.6))

    fest(
        "hoehle_bruecke",
        bruecke,
        (-3.6, -2.6, -4.4),
        (3.6, 0.5, 4.4),
        0.042,
        maske=lambda P, N: st(0.0, 0.5, noise(P, 0.5, 3)) * (N[:, 1] > 0.6),
    )

    fest("hoehle_rahmen", rahmen, (-2.4, -0.3, -0.6), (2.4, 2.15, 0.45), 0.024, maske=fleck(1.1))
    # Trümmer: Säulenstück, Quader
    D90 = rot("z", 90)
    fest(
        "hoehle_truemmer0",
        lambda p: np.maximum(saeule(p @ D90.T + V(0, 3.2, 0)), np.abs(p[:, 0] + 0.5 * noise(p, 0.8, 3)) - 1.5),
        (-2.0, -0.8, -0.8),
        (2.0, 0.8, 0.8),
        0.03,
        maske=fleck(),
    )
    fest(
        "hoehle_truemmer1",
        lambda p: (
            np.maximum(
                box(p, (0, 0.4, 0), (0.95, 0.42, 0.62), 0.05), (p @ V(0.6, 0.5, 0.62)) - 0.75 + 0.25 * noise(p, 1.2, 4)
            )
            + alt(p, 1.3, 3)
        ),
        (-1.1, -0.1, -0.8),
        (1.1, 0.95, 0.8),
        0.026,
        maske=fleck(),
    )
