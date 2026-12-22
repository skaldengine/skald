"""Kurznamen für die Orte aus plan.py, Maße der Häuser, Licht der Laternen, Drehungen"""

import numpy as np
from plan import BRUECKE, BURG, PLATZ, TEMPEL, TURM

bx, bz, bl = BRUECKE
px, pz, _ = PLATZ
tx, tz, _, _ = TURM
ax, az, ah, _ = BURG
x0, z0, h0 = TEMPEL
GR = {"haus0": (8.4, 5.8, 2.75, -1.3), "haus1": (5.6, 4.8, 2.45, 1.1), "haus2": (10.6, 7.0, 3.35, 0)}
LA = dict(color=[1, 0.47, 0.16], radius=0.12, flicker=0.12)


def dreh(x, z, a):
    a = np.radians(a)
    return x * np.cos(a) + z * np.sin(a), -x * np.sin(a) + z * np.cos(a)  # um y wie in der Engine


nach = lambda dx, dz: float(
    np.degrees(np.arctan2(dx, dz))
)  # Drehung, bei der +z eines Modells in Richtung (dx, dz) zeigt
