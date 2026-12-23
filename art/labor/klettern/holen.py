"""Pflanzen, Steine, Bäume, Texturen und die Hauptfigur aus dem Lager, unter eigenem Namen `klettern_…`. Herkunft:
LICENCES.md. Die Stoffe stehen in materials/klettern_fremd.toml.
python art/labor/klettern/holen.py      vorher: python art/labor/lager.py"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lager import LABOR, LAGER, leihen, verknuepfen  # noqa: E402

MODELLE = """fern_02_a fern_02_b fern_02_c fern_02_d grass_medium_01_large_b grass_medium_01_mid_a grass_medium_01_mid_b
grass_medium_01_mid_c grass_medium_01_tall_a grass_medium_01_tall_b grass_medium_01_small_a grass_medium_02_a
grass_medium_02_b grass_medium_02_c grass_medium_02_e weed_plant_02_a weed_plant_02_c shrub_01_a
rock_moss_set_01_rock01 rock_moss_set_01_rock02 rock_moss_set_01_rock04 rock_moss_set_02_rock07
rock_moss_set_02_rock10 namaqualand_boulder_02 island_tree_02 tree_stump_01 wiese0
wiese1 wiese2 kraut0 kraut1 hoch0 held sword""".split()
# Was die Modelle brauchen, dazu die Böden und Felsen des Parcours
SAETZE = """fern_02 grass_medium_01 grass_medium_02 weed_plant_02 shrub_01 rock_moss_set_01 rock_moss_set_02
namaqualand_boulder_02 island_tree_02 island_tree_02_leaves island_tree_02_branches tree_stump_01 celandine_01
dandelion_01 shrub_sorrel_01 mossy_rock rock_pitted_mossy hoehle_rock_2 hoehle_rock_boulder_dry hoehle_marble_cliff_05
forest_leaves_02 forrest_ground_01 ganges_river_pebbles dead_tree_trunk h_borte h_brokat h_bronze h_eisen h_haar
h_lamelle h_leder h_leinen h_patina h_schlamm h_schnur h_steppe h_wolle""".split()

if __name__ == "__main__":
    leihen({m: m for m in MODELLE}, "klettern_", SAETZE)
    verknuepfen(LAGER / "skies/sunflowers.hdr", LABOR / "skies/klettern_himmel.hdr")
