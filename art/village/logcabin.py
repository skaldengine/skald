import numpy as np
from sdf import V, noise
from stuffs import snow

from .roofs import Roofs
from .wood import tl, varia
from .openings import Openings
from .walls import Walls


class House(Walls, Openings, Roofs):
    def parts(s):
        w, t = s.L / 2 + s.before + 0.3, s.W / 2 + s.before + 0.35
        vz = s.W / 2 + (s.arbour[2] if s.arbour else 0) + 0.9

        def glass(P, N, C):
            C[:, 0] = 1
            C[:, 2] = np.clip(0.55 + 0.45 * noise(P, V(1.2, 1.6, 1.2), 3, seed=s.s), 0.1, 1)
            C[:, 1] = 0

        def weiss(P, N, C):
            C[:, 0] = C[:, 0] ** 0.5
            C[:, 1] = 0

        roofc = (lambda p: np.minimum(s.shingles(p), s.arbourroof(p))) if s.arbour else s.shingles
        return [
            tl(
                s.beam,
                (-s.L / 2 - 0.6, 0.2, -s.W / 2 - 0.6),
                (s.L / 2 + 0.6, s.H + 0.2, s.W / 2 + 0.6),
                0.0125,
                "blockwood",
                varia(0.5, 0.5, 0.9),
            ),
            tl(s.gable, (-w, s.H - 0.6, -t - 0.3), (w, s.first + 1.2, t + 0.3), 0.0110, "beam", varia()),
            tl(
                s.frame,
                (-s.L / 2 - 0.4, -0.15, -s.W / 2 - 0.4),
                (s.L / 2 + 0.4, s.H + 2.5, vz),
                0.0090,
                "beam",
                varia(),
            ),
            tl(
                s.plinth,
                (-s.L / 2 - 0.4, -1.15, -s.W / 2 - 0.4),
                (s.L / 2 + 0.4, s.first + 1.3, s.W / 2 + 0.4),
                0.0125,
                "ruin",
                snow(),
            ),
            tl(
                roofc,
                (-w, s.H - 1.3, -t - 0.2),
                (w, s.first + 0.3, max(t + 0.2, vz)),
                0.0115,
                "shingle",
                varia(0.5, 0.5, 2.0),
            ),
            tl(
                s.snowroof,
                (-w - 0.2, s.H - 1.4, -t - 0.4),
                (w + 0.2, s.first + 0.6, max(t + 0.4, vz + 0.2)),
                0.0260,
                "snowcover",
                weiss,
            ),
            tl(
                s.discs,
                (-s.L / 2 - 0.2, 0.2, -s.W / 2 - 0.2),
                (s.L / 2 + 0.2, s.H + 2.4, s.W / 2 + 0.2),
                0.0300,
                "window",
                glass,
            ),
        ]


H0 = House(
    11,
    8.4,
    5.8,
    2.75,
    1.05,
    -1.3,
    [
        ("v", 1.5, 1.65, 1.0, 0.95),
        ("v", 3.1, 1.65, 0.8, 0.95),
        ("h", -2.2, 1.65, 0.9, 0.9),
        ("h", 1.6, 1.65, 1.2, 0.9),
        ("l", 0, 1.65, 1.0, 0.95),
        ("r", -0.8, 1.65, 0.9, 0.95),
        ("r", 0.0, 3.9, 0.7, 0.8),
        ("l", 0.0, 3.9, 0.7, 0.8),
    ],
    (1.9, -0.2),
)
H1 = House(
    23,
    5.6,
    4.8,
    2.45,
    1.18,
    1.1,
    [
        ("v", -1.2, 1.55, 1.1, 0.9),
        ("h", 0.2, 1.55, 0.9, 0.85),
        ("l", 0.3, 1.55, 0.9, 0.85),
        ("r", -0.6, 1.55, 0.8, 0.85),
        ("r", 0, 3.45, 0.6, 0.65),
    ],
    (-1.3, 0.1),
    0.5,
)
H2 = House(
    37,
    10.6,
    7.0,
    3.35,
    1.12,
    0,
    [
        ("v", -3.9, 1.8, 1.1, 1.1),
        ("v", -2.1, 1.8, 0.9, 1.1),
        ("v", 2.1, 1.8, 0.9, 1.1),
        ("v", 3.9, 1.8, 1.1, 1.1),
        ("h", -3.2, 1.8, 1.1, 1.0),
        ("h", 0, 1.8, 1.1, 1.0),
        ("h", 3.2, 1.8, 1.1, 1.0),
        ("l", -1.5, 1.8, 1.0, 1.0),
        ("l", 1.5, 1.8, 1.0, 1.0),
        ("r", -1.5, 1.8, 1.0, 1.0),
        ("r", 1.5, 1.8, 1.0, 1.0),
        ("l", 0, 4.7, 1.2, 1.1),
        ("r", 0, 4.7, 1.2, 1.1),
    ],
    (-2.8, 0.3),
    0.7,
    (-3.0, 3.0, 1.6),
)
