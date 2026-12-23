"""Texturen und Pflanzen der Klangszene: aus den CC0-Scans der Klamm (Poly Haven), verkleinert und umbenannt.
python art/labor/klang/quelle.py   Quellen in LICENCES.md"""

import json, os, struct
from PIL import Image

WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
VON, NACH = os.path.join(WURZEL, "games/klamm"), os.path.join(WURZEL, "games/labor")
BILDER = dict(
    hoehle_rock_2=("rock", 2048),
    hoehle_rock_boulder_dry=("cave", 2048),
    forrest_ground_01=("meadow", 2048),
    brown_mud_leaves_01=("path", 2048),
    rock_pitted_mossy=("pits", 1024),
    grass_medium_01=("grass", 1024),
)
MODELLE = {
    "grass_medium_01_" + a: "grass_" + b
    for a, b in (
        ("mid_b", "mid0"),
        ("mid_c", "mid1"),
        ("small_a", "small0"),
        ("small_b", "small1"),
        ("tall_a", "tall0"),
        ("tall_c", "tall1"),
    )
}


def bilder():
    for alt, (neu, n) in BILDER.items():
        for k in ("base", "height", "norm", "orm", "alpha"):
            p = os.path.join(VON, "textures", f"{alt}_{k}.png")
            if os.path.exists(p):
                b = Image.open(p)
                b = b.resize((n, n), Image.LANCZOS) if b.size[0] > n else b
                b.save(os.path.join(NACH, "textures", f"klang_{neu}_{k}.png"), compress_level=5)


def modelle():
    """Nur der Materialname im Kopf ändert sich"""
    for alt, neu in MODELLE.items():
        b = open(os.path.join(VON, "models", alt + ".skraw"), "rb").read()
        n = struct.unpack("<I", b[4:8])[0]
        h = json.loads(b[8 : 8 + n])
        h["materials"] = [m.replace("grass_medium_01", "klang_grass") for m in h["materials"]]
        k = json.dumps(h).encode()
        k += b" " * (-len(k) % 4)
        with open(os.path.join(NACH, "models", f"klang_{neu}.skraw"), "wb") as f:
            f.write(b[:4] + struct.pack("<I", len(k)) + k + b[8 + n :])


if __name__ == "__main__":
    bilder()
    modelle()
