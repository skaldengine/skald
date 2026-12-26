import sys, os

sys.path.insert(0, os.path.dirname(__file__))
import bpy
from places import ROOT
from sword import build

if __name__ == "__main__":
    for o in build().objects:
        print(o.name, len(o.data.polygons))
    os.makedirs(ROOT + "/cache/blend", exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=ROOT + "/cache/blend/sword.blend", compress=False)
