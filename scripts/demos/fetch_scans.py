"""Lädt die CC0-Scans von `klamm` von Poly Haven (https://polyhaven.com, Lizenz CC0) nach cache/scans.
Aufruf: python scripts/demos/fetch_scans.py            Vorhandenes wird übersprungen."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "art"))
from scans import laden  # noqa: E402

MODELLE = {
    "island_tree_01": "2k",
    "island_tree_02": "2k",
    "tree_small_02": "2k",
    "jacaranda_tree": "2k",
    "fern_02": "2k",
    "nettle_plant": "2k",
    "shrub_01": "2k",
    "shrub_04": "2k",
    "shrub_sorrel_01": "2k",
    "weed_plant_02": "2k",
    "dandelion_01": "1k",
    "periwinkle_plant": "1k",
    "grass_medium_01": "1k",
    "grass_medium_02": "1k",
    "moss_01": "2k",
    "celandine_01": "1k",
    "rock_moss_set_01": "4k",
    "rock_moss_set_02": "4k",
    "boulder_01": "4k",
    "rock_09": "4k",
    "rock_07": "4k",
    "namaqualand_boulder_02": "4k",
    "namaqualand_boulder_05": "4k",
    "coastal_cliff_02": "4k",
    "coastal_cliff_04": "4k",
    "mountainside": "4k",
    "namaqualand_cliff_01": "4k",
    "namaqualand_cliff_02": "4k",
    "rock_face_01": "4k",
    "rock_face_02": "4k",
    "root_cluster_01": "2k",
    "dead_tree_trunk": "2k",
    "dead_tree_trunk_02": "2k",
    "tree_stump_01": "2k",
    "tree_stump_02": "2k",
    "dry_branches_medium_01": "2k",
    "bark_debris_01": "1k",
    "gothic_statue": "4k",
    "stone_fire_pit": "2k",
    "wooden_lantern_01": "2k",
}
TEXTUREN = {
    n: "4k"
    for n in (
        "forrest_ground_01",
        "forest_leaves_02",
        "leaves_forest_ground",
        "mossy_rock",
        "ganges_river_pebbles",
        "river_small_rocks",
        "monastery_stone_floor",
        "brown_mud_leaves_01",
        "mossy_stone_wall",
        "rock_pitted_mossy",
    )
}
HIMMEL = {
    n: "4k"
    for n in (
        "qwantani_late_afternoon_puresky",
        "table_mountain_2_puresky",
        "kloofendal_misty_morning_puresky",
        "sunflowers_puresky",
        "belfast_sunset_puresky",
        "kloppenheim_06_puresky",
    )
}


if __name__ == "__main__":
    alle = (
        [("texturen", n, r) for n, r in TEXTUREN.items()]
        + [("himmel", n, r) for n, r in HIMMEL.items()]
        + [("modelle", n, r) for n, r in MODELLE.items()]
    )
    laden(alle)
