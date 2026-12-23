"""Pflanzen, Felsen, Böden und Himmel aus dem Lager für das Geometrielabor, mit eigenem Namen und Material.
-> games/labor/{models,textures,skies}/geometrie_*   python art/labor/geometrie/dinge.py
vorher: python art/labor/lager.py"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, leihen, saetze_im_labor, verknuepfen  # noqa: E402

VOR = "geometrie_"
MODELLE = """jacaranda_tree tree_small_02 island_tree_01 island_tree_02 coastal_cliff_02 coastal_cliff_04
namaqualand_boulder_02 namaqualand_boulder_05 namaqualand_cliff_01 boulder_01 dead_tree_trunk shrub_01_a shrub_04_0
wiese0 wiese1 wiese2 fern_02_a fern_02_b fern_02_c grass_medium_01_mid_a grass_medium_01_mid_b grass_medium_01_mid_c
grass_medium_01_small_a grass_medium_02_a grass_medium_02_b grass_medium_02_c celandine_01_c celandine_01_d
dandelion_01_c""".split()
HIMMEL = "sunflowers"

if __name__ == "__main__":
    # Welche Textursätze dazugehören, sagen die Stoffe des Labors
    leihen({m: m for m in MODELLE}, VOR, [s.removeprefix(VOR) for s in saetze_im_labor() if s.startswith(VOR)])
    verknuepfen(LAGER / "skies" / f"{HIMMEL}.hdr", LABOR / "skies" / f"{VOR}{HIMMEL}.hdr")
