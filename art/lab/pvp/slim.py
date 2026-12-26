import glob
import os

import human  # noqa: F401
from places import ROOT
from PIL import Image

T = os.path.join(ROOT, "tests", "lab", "textures")
EDGE = {
    "pvp_mask_*": 1024, "pvp_rifle_accesories_*": 512,
    "pvp_granate_*": 512, "pvp_overhead_crane_overhead_crane_trim_*": 512, "pvp_barrier_02_*": 512,
    "pvp_generator_*": 512,
}  # fmt: skip
WAY = ("models/pvp_flood_lights.*", "textures/pvp_flood_lights_*", "models/pvp_fluorescent_lights.*",
       "textures/pvp_fluorescent_lights_*", "textures/pvp_grid_*")  # fmt: skip


def smaller(p, edge):
    b = Image.open(p)
    if max(b.size) <= edge:
        return
    b = b.resize((edge, edge * b.size[1] // b.size[0]), Image.LANCZOS)
    b.save(p + ".new", "PNG", optimize=True)
    os.replace(p + ".new", p)


if __name__ == "__main__":
    for pattern, edge in EDGE.items():
        for p in glob.glob(os.path.join(T, pattern + ".png")):
            smaller(p, edge)
    for m in WAY:
        for p in glob.glob(os.path.join(ROOT, "tests", "lab", m)):
            os.remove(p)
