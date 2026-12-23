"""Bekannte Modelle aus Winterwacht für das Labor: gleiche Netze, Stoffe mit eigenem Namen (szenen_…), damit sich die
Themen des Labors nicht in die Quere kommen. Quelle ist cache/art/models, selbst gemacht von art/dorf.py, art/fire.py.
-> games/labor/models/szenen_*.skraw, games/labor/materials/szenen.toml.  python art/labor/szenen/modelle.py"""

import json
import os
import shutil
import struct
import tomllib

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../.."))
ZIEL = ROOT + "/games/labor/"
MODELLE = """haus1 laterne zaun0 zaun1 fass kiste karren brunnen campfire woodpile birke0 birke1 birke2 muehle
sitzstamm handlaterne""".split()


def text(v):
    if isinstance(v, bool):
        return str(v).lower()
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {text(x)}" for k, x in v.items()) + " }"
    return json.dumps(v)


def main():
    stoffe = tomllib.load(open(ROOT + "/games/weltenflug/materials.toml", "rb"))
    namen = set()
    os.makedirs(ZIEL + "models", exist_ok=True)
    for m in MODELLE:
        with open(f"{ROOT}/cache/art/models/{m}.skraw", "rb") as f:
            marke = f.read(4)
            kopf = json.loads(f.read(struct.unpack("<I", f.read(4))[0]))
            namen |= set(kopf["materials"])
            kopf["materials"] = ["szenen_" + s for s in kopf["materials"]]
            b = json.dumps(kopf).encode()
            b += b" " * (-len(b) % 4)
            ziel = f"{ZIEL}models/szenen_{m}.skraw"
            with open(ziel + ".tmp", "wb") as z:
                z.write(marke + struct.pack("<I", len(b)) + b)
                shutil.copyfileobj(f, z)
            os.replace(ziel + ".tmp", ziel)
    with open(ZIEL + "materials/szenen.toml", "w", encoding="utf8", newline="\n") as f:
        f.write("# Materials of the scene 'szenen', from Weltenflug. Written by art/labor/szenen/modelle.py\n")
        for n in sorted(namen):
            f.write(f"[szenen_{n}]\n" + "".join(f"{k} = {text(v)}\n" for k, v in stoffe[n].items()))
    print(len(MODELLE), "Modelle,", len(namen), "Stoffe")


if __name__ == "__main__":
    main()
