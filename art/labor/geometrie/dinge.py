"""Übernimmt gescannte Pflanzen, Felsen und Texturen der Klamm für das Labor, mit eigenem Namen und Material.
-> games/labor/{models,textures,skies}/geometrie_*.  python art/labor/geometrie/dinge.py"""

import json, os, shutil, struct, tomllib

SPIEL, KLAMM, VOR = "games/labor/", "games/klamm/", "geometrie_"
MODELLE = """jacaranda_tree tree_small_02 island_tree_01 island_tree_02 coastal_cliff_02 coastal_cliff_04
namaqualand_boulder_02 namaqualand_boulder_05 namaqualand_cliff_01 boulder_01 dead_tree_trunk shrub_01_a shrub_04_0
wiese0 wiese1 wiese2 fern_02_a fern_02_b fern_02_c grass_medium_01_mid_a grass_medium_01_mid_b grass_medium_01_mid_c
grass_medium_01_small_a grass_medium_02_a grass_medium_02_b grass_medium_02_c celandine_01_c celandine_01_d
dandelion_01_c""".split()
BODEN = ["forest_leaves_02", "ganges_river_pebbles", "mossy_rock", "rock_pitted_mossy"]
HIMMEL = "sunflowers"


def modell(name):
    """Dasselbe Netz, nur heißen seine Materialien anders. Liefert sie und die Zahl der Dreiecke"""
    with open(f"{KLAMM}models/{name}.skraw", "rb") as f:
        assert f.read(4) == b"SKRW"
        kopf = json.loads(f.read(struct.unpack("<I", f.read(4))[0]))
        alt = kopf["materials"]
        kopf["materials"] = [VOR + m for m in alt]
        b = json.dumps(kopf).encode()
        b += b" " * (-len(b) % 4)
        ziel = f"{SPIEL}models/{VOR}{name}.skraw"
        with open(ziel + ".tmp", "wb") as g:
            g.write(b"SKRW" + struct.pack("<I", len(b)) + b)
            shutil.copyfileobj(f, g, 1 << 24)
    os.replace(ziel + ".tmp", ziel)
    return alt, kopf["tris"]


def texturen(satz):
    for datei in os.listdir(KLAMM + "textures"):
        teil = datei[len(satz) + 1 :]
        if datei.startswith(satz + "_") and teil in ("base.png", "norm.png", "orm.png", "height.png", "alpha.png"):
            ziel = f"{SPIEL}textures/{VOR}{datei}"
            if not os.path.exists(ziel):
                shutil.copyfile(f"{KLAMM}textures/{datei}", ziel)


if __name__ == "__main__":
    stoffe = tomllib.load(open(KLAMM + "materials.toml", "rb"))
    saetze, gebraucht = set(BODEN), []
    for name in MODELLE:
        mats, tris = modell(name)
        print("%-26s %8d Dreiecke  %s" % (name, tris, ", ".join(mats)), flush=True)
        gebraucht += mats
        saetze |= {stoffe[m][k]["set"] for m in mats for k in "abc" if k in stoffe[m]}
    for s in sorted(saetze):
        texturen(s)
    os.makedirs(SPIEL + "skies", exist_ok=True)
    shutil.copyfile(f"{KLAMM}skies/{HIMMEL}.hdr", f"{SPIEL}skies/{VOR}{HIMMEL}.hdr")
    print("Texturen:", ", ".join(sorted(saetze)))
    print("Materialien:", ", ".join(dict.fromkeys(gebraucht)))
