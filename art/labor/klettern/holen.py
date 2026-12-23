"""Pflanzen, Steine, Bäume, Texturen und die Hauptfigur aus dem Spiel klamm übernehmen, unter eigenem Namen
`klettern_…`. Herkunft: LICENCES.md. Texturen werden als Hardlink angelegt.  python art/labor/klettern/holen.py"""

import json, os, re, struct

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
VON, NACH = ROOT + "/games/klamm/", ROOT + "/games/labor/"
VOR = "klettern_"

MODELLE = """fern_02_a fern_02_b fern_02_c fern_02_d grass_medium_01_large_b grass_medium_01_mid_a grass_medium_01_mid_b
grass_medium_01_mid_c grass_medium_01_tall_a grass_medium_01_tall_b grass_medium_01_small_a grass_medium_02_a
grass_medium_02_b grass_medium_02_c grass_medium_02_e weed_plant_02_a weed_plant_02_c shrub_01_a
rock_moss_set_01_rock01 rock_moss_set_01_rock02 rock_moss_set_01_rock04 rock_moss_set_02_rock07
rock_moss_set_02_rock10 namaqualand_boulder_02 island_tree_02 tree_stump_01 wiese0 wiese1 wiese2 kraut0 kraut1 hoch0 held sword""".split()
# Diese Werkstoffe braucht der Parcours selbst
SAETZE = """mossy_rock rock_pitted_mossy hoehle_rock_2 hoehle_rock_boulder_dry hoehle_marble_cliff_05 forest_leaves_02
forrest_ground_01 ganges_river_pebbles dead_tree_trunk h_leinen h_eisen""".split()


def kopf(f):
    b = open(f, "rb").read(8)
    n = struct.unpack("<I", b[4:])[0]
    return json.loads(open(f, "rb").read(8 + n)[8:]), 8 + n


def quelle(name):
    """Eigene Modelle des Spiels gehen vor, sonst das gemeinsame Lager"""
    a = VON + f"models/{name}.skraw"
    return a if os.path.exists(a) else ROOT + f"/cache/art/models/{name}.skraw"


def modell(name):
    """Nur die Namen der Werkstoffe im Kopf ändern, der Rest bleibt Byte für Byte"""
    h, o = kopf(quelle(name))
    alt = h["materials"]
    h["materials"] = [VOR + m for m in alt]
    b = json.dumps(h).encode()
    b += b" " * (-len(b) % 4)
    ziel = NACH + f"models/{VOR}{name}.skraw"
    with open(quelle(name), "rb") as q, open(ziel + ".tmp", "wb") as z:
        q.seek(o)
        z.write(b"SKRW" + struct.pack("<I", len(b)) + b)
        while t := q.read(1 << 24):
            z.write(t)
    os.replace(ziel + ".tmp", ziel)
    return alt


def haupt():
    stoffe = []
    for m in MODELLE:
        stoffe += [s for s in modell(m) if s not in stoffe]
    text = open(VON + "materials.toml", encoding="utf8").read()
    tafel = {m[1]: m[2].strip() for m in re.finditer(r"^\[(\w+)\][^\n]*\n(.*?)(?=^\[|^# |\Z)", text, re.M | re.S)}
    saetze = set(SAETZE)
    eigen = {re.sub(r"_[a-z]+\.png$", "", f) for f in os.listdir(VON + "textures")}
    um = lambda m: f'set = "{VOR if m[1] in eigen else ""}{m[1]}"'
    aus = ["# From the game klamm, written by art/labor/klettern/holen.py"]
    for s in stoffe:
        saetze |= set(re.findall(r'set = "(\w+)"', tafel[s]))
        aus += [f"[{VOR}{s}]", re.sub(r'set = "(\w+)"', um, tafel[s])]
    for s in sorted(saetze):
        for f in os.listdir(VON + "textures"):
            if re.fullmatch(re.escape(s) + r"_(base|norm|orm|height|alpha|mask)\.png", f):
                z = NACH + "textures/" + VOR + f
                if not os.path.exists(z):
                    os.link(os.path.realpath(VON + "textures/" + f), z)
    open(NACH + "materials/klettern_fremd.toml", "w", encoding="utf8", newline="\n").write("\n".join(aus) + "\n")
    himmel = NACH + "skies/klettern_himmel.hdr"
    os.makedirs(NACH + "skies", exist_ok=True)
    if not os.path.exists(himmel):
        os.link(os.path.realpath(VON + "skies/sunflowers.hdr"), himmel)
    print(len(stoffe), "Werkstoffe,", len(saetze), "Texturen")


if __name__ == "__main__":
    os.makedirs(NACH + "materials", exist_ok=True)
    haupt()
