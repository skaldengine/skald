"""Wasser, Ufer und Dunst"""

import numpy as np

from hoehle_form import WASSER, hohl
from sdf import F
from .buch import by, strahl


def wasser(tab):
    """Spiegel, Becken, Wasserfälle und ihr Sprühnebel"""
    # ---------------------------------------------------------------- Wasser
    tab(
        "water",
        name="spiegel",
        pos=[0, WASSER, 0],
        size=[70, 70],
        waves=0.02,
        clear=1.6,
        color=[0.006, 0.014, 0.014],
        foam=0,
    )
    tab(
        "water",
        name="lache",
        pos=[6, -0.55, 66],
        size=[16, 13],
        waves=0.03,
        clear=2.5,
        color=[0.02, 0.035, 0.03],
        foam=0,
    )
    for i, (w, rr, b) in enumerate(((158, 28.8, 2.7), (-121, 29.5, 2.1), (-55, 29.0, 3.1))):
        a = np.radians(w)
        x, z = rr * np.cos(a), rr * np.sin(a)
        p, n, t = strahl((x, 12, z), (0, 1, 0))
        y = float(p[0, 1]) + 0.6
        ax, az = x * 1.05, z * 1.05
        tab(
            "water",
            name=f"fall{i}",
            path=[
                [ax, y, az, b * 0.7],
                [x + (ax - x) * 0.6, y - 0.25, z + (az - z) * 0.6, b * 0.8],
                [x, WASSER + 0.02, z, b],
                [x * 0.95, WASSER, z * 0.95, b * 1.3],
            ],
            flow=1.2,
            clear=5.0,
            color=[0.05, 0.08, 0.08],
        )
        tab("mist", pos=[x, 0.8, z], size=[4.5, 2.6, 4.5], density=0.10, rise=0.25)
    tab(
        "water",
        name="vorhang",
        path=[[-8, 11, 105, 6], [-7.6, 10.7, 103, 6.5], [-7.4, 1.35, 101.6, 7], [-7.2, 1.2, 99.5, 7]],
        flow=1.4,
        clear=5.0,
        color=[0.06, 0.10, 0.10],
    )
    tab("mist", pos=[-7, 2.4, 100.5], size=[4.5, 3.4, 4], density=0.12, rise=0.3)


def uferbewuchs(r, ding):
    """Am Ufer wachsen Stümpfe und Blöcke"""
    for _ in range(170):
        a = r.uniform(0, 2 * np.pi)
        R = r.uniform(29, 38)
        x, z = R * np.cos(a), R * np.sin(a) - 2
        if abs(x) < 8 or hohl(np.array([[x, 3.0, z]], F))[0] > -1.2:
            continue
        y = by(x, z)
        if r.random() < 0.4:
            ding(
                f"hoehle_stumpf{r.integers(0, 2)}",
                (x, y - 0.2, z),
                r.uniform(0, 360),
                r.uniform(0.45, 1.3),
                r.normal(0, 3),
                r.normal(0, 3),
            )
        else:
            ding(
                r.choice(
                    [
                        "rock_moss_set_01_rock01",
                        "rock_moss_set_01_rock02",
                        "rock_moss_set_01_rock04",
                        "rock_moss_set_01_rock06",
                        "rock_moss_set_02_rock08",
                        "rock_moss_set_02_rock11",
                        "boulder_01",
                    ]
                ),
                (x, y - 0.15, z),
                r.uniform(0, 360),
                r.uniform(0.8, 2.4),
                r.normal(0, 8),
                r.normal(0, 8),
            )


def dunst(tab):
    """Dunst in Schichten"""
    # ---------------------------------------------------------------- Dunst
    for p, s, d in (
        ((3, 1.2, -6), (24, 2.2, 24), 0.012),
        ((0, 9, -40), (15, 9, 8), 0.02),
        ((-30, 3, 0), (9, 5, 24), 0.02),
        ((30, 3, 0), (9, 5, 24), 0.02),
        ((0, 5, 30), (6, 4, 5), 0.03),
        ((5, 1.5, 65), (7, 3, 7), 0.03),
    ):
        tab("mist", pos=list(p), size=list(s), density=d, rise=0.05)
