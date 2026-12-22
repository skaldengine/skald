"""Gesteine von Poly Haven (CC0) als Textursätze: python art/hoehle_texturen.py"""

import json, os, urllib.request, io
from PIL import Image

Image.MAX_IMAGE_PIXELS = None
Z = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + "/games/hoehle/textures/"


def hol(u):
    return urllib.request.urlopen(
        urllib.request.Request(u, headers={"User-Agent": "asset-fetch/1.0"}), timeout=300
    ).read()


for name, g in (("marble_cliff_05", "4k"), ("rock_boulder_dry", "2k"), ("rock_2", "2k")):
    F = json.loads(hol(f"https://api.polyhaven.com/files/{name}"))
    for k, z in (("Diffuse", "base"), ("nor_dx", "norm"), ("arm", "orm"), ("Displacement", "height")):
        ziel = f"{Z}hoehle_{name}_{z}.png"
        if os.path.exists(ziel):
            continue
        d = F[k][g]
        u = (d.get("png") or d["jpg"])["url"]
        b = Image.open(io.BytesIO(hol(u)))
        if b.mode.startswith("I"):
            import numpy as np

            a = np.asarray(b).astype(float)
            b = Image.fromarray((255 * (a - a.min()) / max(a.max() - a.min(), 1)).astype("u1"))
        b.convert("L" if z == "height" else "RGB").save(ziel, compress_level=1)
        print(name, z, b.size, u, flush=True)
