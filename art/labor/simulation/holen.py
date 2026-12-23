"""Texturen der Stadt von Poly Haven (CC0) nach games/labor/textures.  python art/labor/simulation/holen.py [--schau]"""

import io, json, os, sys, urllib.request
import numpy as np
from PIL import Image

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.normpath(os.path.join(HIER, "..", "..", ".."))
ZIEL = os.path.join(WURZEL, "games", "labor", "textures")
LAGER = os.path.join(WURZEL, "cache", "quellen", "simulation")
SAETZE = {
    "clay_roof_tiles_03": ("ziegel", "2k"),
    "grey_roof_tiles": ("schiefer", "1k"),
    "reed_roof_04": ("reet", "1k"),
    "white_stucco_02": ("putz", "1k"),
    "castle_wall_slates": ("mauer", "1k"),
    "cobblestone_floor_04": ("pflaster", "2k"),
    "dirt_floor": ("weg", "1k"),
    "farm_furrows": ("acker", "1k"),
    "medieval_wood": ("bretter", "1k"),
}
KARTEN = (("Diffuse", "base"), ("nor_dx", "norm"), ("arm", "orm"), ("Displacement", "height"))


def hole(u):
    f = os.path.join(LAGER, u.split("/")[-1].split("?")[0])
    if not os.path.exists(f):
        os.makedirs(LAGER, exist_ok=True)
        r = urllib.request.Request(u, headers={"User-Agent": "asset-fetch/1.0"})
        d = urllib.request.urlopen(r, timeout=300).read()
        open(f, "wb").write(d)
    return open(f, "rb").read()


def schau(namen):
    """Kleine Bilder nebeneinander, zum Aussuchen"""
    w = 8
    blatt = Image.new("RGB", (w * 200, (len(namen) + w - 1) // w * 200))
    for i, n in enumerate(namen):
        b = Image.open(io.BytesIO(hole(f"https://cdn.polyhaven.com/asset_img/thumbs/{n}.png?width=200&height=200")))
        blatt.paste(b.convert("RGB").resize((196, 196)), (i % w * 200, i // w * 200))
    blatt.save(os.path.join(LAGER, "schau.png"))


def lade(name, neu, gross):
    liste = json.loads(hole(f"https://api.polyhaven.com/files/{name}?x={name}"))
    for k, z in KARTEN:
        o = os.path.join(ZIEL, f"simulation_{neu}_{z}.png")
        if k not in liste or os.path.exists(o):
            continue
        b = Image.open(io.BytesIO(hole(liste[k][gross]["png"]["url"])))
        if b.mode.startswith("I"):
            b = Image.fromarray((np.asarray(b, np.float32) / 257).astype(np.uint8))
        b.convert("L" if z == "height" else "RGB").save(o)
        print(os.path.basename(o), b.size, flush=True)


if __name__ == "__main__":
    if "--schau" in sys.argv:
        schau(sys.argv[2:])
    else:
        for n, (neu, gross) in SAETZE.items():
            lade(n, neu, gross)
