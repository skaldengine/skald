"""Vorhandene Modelle und Texturen für das Wetterlabor übernehmen, mit eigenen Namen für Netz, Material und Textursatz.
-> games/labor/{models,textures}/himmel_*   python art/labor/himmel/dinge.py"""

import json
import os
import shutil
import struct

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
KLAMM, ALLE, ZIEL = ROOT + "/games/klamm/", ROOT + "/cache/art/", ROOT + "/games/labor/"

MODELLE = {
    "kiefer0": ("kiefer0", ALLE),
    "kiefer1": ("kiefer3", ALLE),
    "haus": ("haus1", ALLE),
    "boot": ("boot", ALLE),
    "findling": ("boulder_01", KLAMM),
    **{f"stein{k}": (f"rock_moss_set_01_rock0{k + 1}", KLAMM) for k in range(6)},
}
SAETZE = {
    "wiese": "forrest_ground_01",
    "weg": "brown_mud_leaves_01",
    "fels": "mossy_rock",
    "kies": "ganges_river_pebbles",
}


def modell(neu, alt, wo):
    with open(wo + f"models/{alt}.skraw", "rb") as f:
        assert f.read(4) == b"SKRW"
        kopf = json.loads(f.read(struct.unpack("<I", f.read(4))[0]))
        rest = f.read()
    kopf["materials"] = ["himmel_" + m for m in kopf["materials"]]
    b = json.dumps(kopf).encode()
    b += b" " * (-len(b) % 4)
    p = ZIEL + f"models/himmel_{neu}.skraw"
    with open(p + ".tmp", "wb") as f:
        f.write(b"SKRW" + struct.pack("<I", len(b)) + b + rest)
    os.replace(p + ".tmp", p)
    print(neu, kopf["tris"], kopf["materials"], flush=True)
    return kopf["materials"]


def satz(neu, alt, wo):
    for t in ("base", "norm", "orm", "height", "alpha", "mask"):
        a = wo + f"textures/{alt}_{t}.png"
        if os.path.exists(a):
            z = ZIEL + f"textures/himmel_{neu}_{t}.png"
            if t == "norm" and neu in SAETZE:
                # Manche Scans liegen im Mittel schief: Eine Wiese wäre in der Abendsonne dunkel
                b = np.asarray(Image.open(a)).astype(np.float32)
                b[..., :2] -= b[..., :2].mean((0, 1)) - 127.5
                Image.fromarray(b.clip(0, 255).astype(np.uint8)).save(z)
            else:
                shutil.copyfile(a, z)


if __name__ == "__main__":
    os.makedirs(ZIEL + "models", exist_ok=True)
    stoffe = sorted({m for n, (a, w) in MODELLE.items() for m in modell(n, a, w)})
    for m in stoffe:
        alt = m[len("himmel_") :]
        if os.path.exists(KLAMM + f"textures/{alt}_base.png"):
            satz(alt, alt, KLAMM)
            print("Satz", m)
    for n, a in SAETZE.items():
        satz(n, a, KLAMM)
