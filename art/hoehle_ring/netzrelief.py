"""Relief als Höhe für das Netz der Platten"""

import numpy as np
from scipy.ndimage import map_coordinates

from .baecker import TEX
from .zeichnung import R0, R1, RM, SR, UM


def relief(x, z, _b={}):
    """Weiches Relief für das Netz, Höhe 0…1"""
    if not _b:
        for n in ("ring", "siegel"):
            _b[n] = np.load(TEX + f"../../../cache/{n}_relief.npy")
    r = np.hypot(x, z)
    if r.max() < 3.3:
        b = _b["siegel"]
        k = b.shape[0] / (2 * SR)
        return map_coordinates(
            b, [(z.ravel() + SR) * k - 0.5, (x.ravel() + SR) * k - 0.5], order=1, mode="nearest"
        ).reshape(x.shape)
    b = _b["ring"]
    k = b.shape[1] / UM
    s = ((np.arctan2(z, x) + np.pi / 2) % (2 * np.pi)) * RM
    return map_coordinates(b, [((r - R0) * k).ravel() - 0.5, s.ravel() * k - 0.5], order=1, mode="grid-wrap").reshape(
        x.shape
    ) * ((r > R0 + 0.05) & (r < R1 - 0.05))
