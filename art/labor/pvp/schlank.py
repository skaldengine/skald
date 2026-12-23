"""Letzter Schritt nach den anderen: kleinere Texturen für alles, was man nie von nahem sieht, damit das Depot in seine
300 MB passt.  python art/labor/pvp/schlank.py"""

import glob
import os

import mensch  # noqa: F401  (setzt den Pfad zu art/)
from orte import ROOT
from PIL import Image

T = os.path.join(ROOT, "games", "labor", "textures")
KANTE = {
    "pvp_maske_*": 1024, "pvp_gewehr_accesories_*": 512,
    "pvp_granate_*": 512, "pvp_overhead_crane_overhead_crane_trim_*": 512, "pvp_barrier_02_*": 512,
    "pvp_generator_*": 512,
}  # fmt: skip
# Geholt, aber nicht aufgestellt
WEG = ("models/pvp_flood_lights.*", "textures/pvp_flood_lights_*", "models/pvp_fluorescent_lights.*",
       "textures/pvp_fluorescent_lights_*", "textures/pvp_gitter_*")  # fmt: skip


def kleiner(p, kante):
    b = Image.open(p)
    if max(b.size) <= kante:
        return
    b = b.resize((kante, kante * b.size[1] // b.size[0]), Image.LANCZOS)
    b.save(p + ".neu", "PNG", optimize=True)
    # Neu schreiben und umbenennen: Die Datei kann ein harter Verweis sein
    os.replace(p + ".neu", p)


if __name__ == "__main__":
    for muster, kante in KANTE.items():
        for p in glob.glob(os.path.join(T, muster + ".png")):
            kleiner(p, kante)
    for m in WEG:
        for p in glob.glob(os.path.join(ROOT, "games", "labor", m)):
            os.remove(p)
