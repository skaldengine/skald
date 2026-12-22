"""Baut das Schwert (Form, Gravur, Materialien) -> cache/blend/sword.blend
Im Raum des Schwerts: +X = Klingenspitze, Y = Parierstange, Z = Fläche der Klinge. Gebaut in cm, abgelegt in m."""

import sys, os

sys.path.insert(0, os.path.dirname(__file__))
import bpy
from orte import ROOT
from sword import bau

if __name__ == "__main__":
    for o in bau().objects:
        print(o.name, len(o.data.polygons))
    os.makedirs(ROOT + "/cache/blend", exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=ROOT + "/cache/blend/sword.blend", compress=False)
