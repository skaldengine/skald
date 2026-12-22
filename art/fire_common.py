"""Lagerfeuer: Lage der Scheite und Material der Flammen. Für fire.py und nature_assets.py"""

import numpy as np
from mathutils import Vector


# campfire layout in local campfire space (m): (start, end, radius)
def logs():
    rn = np.random.RandomState(11)
    L = []
    for i in range(7):
        a = i * 2 * np.pi / 7 + rn.uniform(-0.18, 0.18)
        R = rn.uniform(0.24, 0.30)
        top = rn.uniform(0.33, 0.42)
        d = np.array([np.cos(a), np.sin(a)])
        L.append((np.array([*(d * R), 0.0]), np.array([*(-d * rn.uniform(0.03, 0.08)), top]), rn.uniform(0.028, 0.040)))
    L.append((np.array([0.05, -0.25, 0.055]), np.array([0.62, -0.10, 0.075]), 0.072))  # big logs pushed into the fire
    L.append((np.array([-0.10, -0.20, 0.05]), np.array([-0.60, -0.30, 0.06]), 0.060))
    L.append((np.array([-0.30, 0.12, 0.05]), np.array([0.30, 0.22, 0.06]), 0.058))
    return L


def fire_material():
    import bpy
    from lib import Sh

    s = Sh("Fire")
    s.N.remove(s.bsdf)
    fl = s.attr("flame")
    de = s.attr("density")
    f = s.ramp(fl, 0.04, 0.92, 0, 1, smooth=False)
    col = s.cramp(f, [(0, (1, 0.22, 0.010)), (0.35, (1, 0.29, 0.016)), (0.70, (1, 0.40, 0.035)), (1, (1, 0.56, 0.10))])
    st = s.m("MULTIPLY", s.m("POWER", f, 1.5), 52.0)
    em = s.n("Emission", Color=col, Strength=st)
    s.L.new(em, s.out.inputs["Volume"])
    return s.mat
