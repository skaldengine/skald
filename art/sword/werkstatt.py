"""Leere Blender-Szene mit der Sammlung SWORD, in die alle Teile kommen; Hilfen für Netze"""

import bpy
import numpy as np
from lib import mesh_obj, new_coll

bpy.ops.wm.read_factory_settings(use_empty=True)
C = new_coll("SWORD")
CM = 0.01


def add(name, vf, mat, **attrs):
    v, f = vf
    n = len(v)
    at = dict(cav=np.zeros(n), enam=np.zeros(n))
    at.update(attrs)
    return mesh_obj(name, np.asarray(v) * CM, f, mat, at, coll=C)


def blur(a, n0, n1):
    """box blur (twice); axis0 clamped, axis1 periodic"""
    for _ in range(2):
        k = 2 * n0 + 1
        p = np.pad(a, ((n0 + 1, n0), (0, 0)), mode="edge")
        c = np.cumsum(p, 0, dtype=np.float64)
        a = (c[k:] - c[:-k]) / k
        if n1:
            k = 2 * n1 + 1
            p = np.pad(a, ((0, 0), (n1 + 1, n1)), mode="wrap")
            c = np.cumsum(p, 1, dtype=np.float64)
            a = (c[:, k:] - c[:, :-k]) / k
    return a
