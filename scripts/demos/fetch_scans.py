"""Lädt CC0-Scans von Poly Haven (https://polyhaven.com, Lizenz CC0) nach cache/scans.
Aufruf: python scripts/demos/fetch_scans.py            Vorhandenes wird übersprungen."""

import json, hashlib, sys, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ZIEL = Path(__file__).resolve().parents[2] / "cache" / "scans"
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


def hole(url):
    return urllib.request.urlopen(
        urllib.request.Request(url, headers={"User-Agent": "asset-fetch/1.0"}), timeout=120
    ).read()


def datei(ziel, e):
    if ziel.exists() and ziel.stat().st_size == e["size"]:
        return
    d = hole(e["url"])
    assert hashlib.md5(d).hexdigest() == e["md5"], ziel
    ziel.parent.mkdir(parents=True, exist_ok=True)
    ziel.write_bytes(d)


def eins(a):
    art, name, res = a
    try:
        f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))
        if art == "modelle":
            g = f["gltf"][res]["gltf"]
            datei(ZIEL / art / name / f"{name}.gltf", g)
            for p, e in g["include"].items():
                datei(ZIEL / art / name / p, e)
            # Die Umrisse der Blätter stehen nicht in der glTF-Datei
            for k in ("Alpha", "leaves_alpha"):
                if k in f:
                    datei(ZIEL / art / name / "alpha.png", f[k][res]["png"])
        elif art == "himmel":
            datei(ZIEL / art / f"{name}.hdr", f["hdri"][res]["hdr"])
        else:
            for k, w in (("base", "Diffuse"), ("norm", "nor_dx"), ("arm", "arm"), ("height", "Displacement")):
                if w in f:
                    e = f[w][res]
                    t = "png" if w == "Displacement" else "jpg"
                    datei(ZIEL / art / name / f"{k}.{t}", e[t])
        return f"ok {name}"
    except Exception as x:
        return f"FEHLER {name}: {x}"


if __name__ == "__main__":
    alle = (
        [("texturen", n, r) for n, r in TEXTUREN.items()]
        + [("himmel", n, r) for n, r in HIMMEL.items()]
        + [("modelle", n, r) for n, r in MODELLE.items()]
    )
    with ThreadPoolExecutor(4) as p:
        for r in p.map(eins, alle):
            print(r, flush=True)
