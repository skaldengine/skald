import io, json, os, sys, urllib.request
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
TARGET = os.path.join(ROOT, "tests", "lab", "textures")
STORE = os.path.join(ROOT, "cache", "sources", "simulation")
SENTENCES = {
    "clay_roof_tiles_03": ("brick", "2k"),
    "grey_roof_tiles": ("slate", "1k"),
    "reed_roof_04": ("reet", "1k"),
    "white_stucco_02": ("plaster", "1k"),
    "castle_wall_slates": ("rampart", "1k"),
    "cobblestone_floor_04": ("paving", "2k"),
    "dirt_floor": ("way", "1k"),
    "farm_furrows": ("field", "1k"),
    "medieval_wood": ("boards", "1k"),
}
MAPS = (("Diffuse", "base"), ("nor_dx", "norm"), ("arm", "orm"), ("Displacement", "height"))


def hole(u):
    f = os.path.join(STORE, u.split("/")[-1].split("?")[0])
    if not os.path.exists(f):
        os.makedirs(STORE, exist_ok=True)
        r = urllib.request.Request(u, headers={"User-Agent": "asset-fetch/1.0"})
        d = urllib.request.urlopen(r, timeout=300).read()
        open(f, "wb").write(d)
    return open(f, "rb").read()


def show(names):
    w = 8
    leaf = Image.new("RGB", (w * 200, (len(names) + w - 1) // w * 200))
    for i, n in enumerate(names):
        b = Image.open(io.BytesIO(hole(f"https://cdn.polyhaven.com/asset_img/thumbs/{n}.png?width=200&height=200")))
        leaf.paste(b.convert("RGB").resize((196, 196)), (i % w * 200, i // w * 200))
    leaf.save(os.path.join(STORE, "show.png"))


def load(name, new, big):
    listing = json.loads(hole(f"https://api.polyhaven.com/files/{name}?x={name}"))
    for k, z in MAPS:
        o = os.path.join(TARGET, f"simulation_{new}_{z}.png")
        if k not in listing or os.path.exists(o):
            continue
        b = Image.open(io.BytesIO(hole(listing[k][big]["png"]["url"])))
        if b.mode.startswith("I"):
            b = Image.fromarray((np.asarray(b, np.float32) / 257).astype(np.uint8))
        b.convert("L" if z == "height" else "RGB").save(o)
        print(os.path.basename(o), b.size, flush=True)


if __name__ == "__main__":
    if "--show" in sys.argv:
        show(sys.argv[2:])
    else:
        for n, (new, big) in SENTENCES.items():
            load(n, new, big)
