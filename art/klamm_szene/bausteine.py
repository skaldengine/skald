"""Modelle der Klamm in Gruppen und Punkte am Uferweg"""

from klamm import UFER_N, UFER_P, boden_y, ufer

by = lambda x, z: float(boden_y([x], [z])[0])


def ding_block(x, z, k):
    return float(ufer(x, z)[0]) < 1.25 + 0.95 * k and z < -18


FELS = 'tags = ["fels"]'
M1 = [f"rock_moss_set_01_rock0{i}" for i in range(1, 7)]
M2 = [f"rock_moss_set_02_rock{i:02}" for i in range(7, 14)]
GR = [f"grass_medium_01_{a}" for a in ("large_a", "large_b", "large_c", "mid_a", "mid_b", "tall_a", "tall_b")]
GH = [f"grass_medium_02_{a}" for a in "bcde"]
FERN = ["fern_02_b", "fern_02_c", "fern_02_b", "fern_02_a"]


def gang(l, u):
    j = min(int(l / 0.1), len(UFER_P) - 1)
    n = UFER_N[j]
    return float(UFER_P[j, 0] - n[1] * u), float(UFER_P[j, 2]), float(UFER_P[j, 1] + n[0] * u)
