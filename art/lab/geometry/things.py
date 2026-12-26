import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import LABOR, STORE, lend, sets_inside_labor, link  # noqa: E402

BEFORE = "geometry_"
MODELS = """jacaranda_tree tree_small_02 island_tree_01 island_tree_02 coastal_cliff_02 coastal_cliff_04
namaqualand_boulder_02 namaqualand_boulder_05 namaqualand_cliff_01 boulder_01 dead_tree_trunk shrub_01_a shrub_04_0
meadow0 meadow1 meadow2 fern_02_a fern_02_b fern_02_c grass_medium_01_mid_a grass_medium_01_mid_b grass_medium_01_mid_c
grass_medium_01_small_a grass_medium_02_a grass_medium_02_b grass_medium_02_c celandine_01_c celandine_01_d
dandelion_01_c""".split()
SKY = "sunflowers"

if __name__ == "__main__":
    lend({m: m for m in MODELS}, BEFORE, [s.removeprefix(BEFORE) for s in sets_inside_labor() if s.startswith(BEFORE)])
    link(STORE / "skies" / f"{SKY}.hdr", LABOR / "skies" / f"{BEFORE}{SKY}.hdr")
