import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, lend, link  # noqa: E402

MODELS = """fern_02_a fern_02_b fern_02_c fern_02_d grass_medium_01_large_b grass_medium_01_mid_a grass_medium_01_mid_b
grass_medium_01_mid_c grass_medium_01_tall_a grass_medium_01_tall_b grass_medium_01_small_a grass_medium_02_a
grass_medium_02_b grass_medium_02_c grass_medium_02_e weed_plant_02_a weed_plant_02_c shrub_01_a
rock_moss_set_01_rock01 rock_moss_set_01_rock02 rock_moss_set_01_rock04 rock_moss_set_02_rock07
rock_moss_set_02_rock10 namaqualand_boulder_02 island_tree_02 tree_stump_01 meadow0
meadow1 meadow2 herb0 herb1 high0 hero sword""".split()
SENTENCES = """fern_02 grass_medium_01 grass_medium_02 weed_plant_02 shrub_01 rock_moss_set_01 rock_moss_set_02
namaqualand_boulder_02 island_tree_02 island_tree_02_leaves island_tree_02_branches tree_stump_01 celandine_01
dandelion_01 shrub_sorrel_01 mossy_rock rock_pitted_mossy cave_rock_2 cave_rock_boulder_dry cave_marble_cliff_05
forest_leaves_02 forrest_ground_01 ganges_river_pebbles dead_tree_trunk h_trim h_brocade h_bronze h_iron h_hair
h_slat h_leather h_linen h_patina h_mud h_cord h_quilt h_wool""".split()

if __name__ == "__main__":
    lend({m: m for m in MODELS}, "climbing_", SENTENCES)
    link(STORE / "skies/sunflowers.hdr", LABOR / "skies/climbing_sky.hdr")
