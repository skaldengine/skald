"""Lädt CC0-Texturen von Poly Haven und legt sie als Sätze nach games/labor/textures. Siehe LICENCES.md."""

import hashlib, io, json, os, urllib.request
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
TO = os.path.join(HERE, "..", "..", "..", "games", "labor", "textures")
SETS = {"asphalt": ("asphalt_track", "2k")}
MAPS = {"base": "Diffuse", "norm": "nor_dx", "orm": "arm", "height": "Displacement"}


def fetch(url):
    r = urllib.request.Request(url, headers={"User-Agent": "asset-fetch/1.0"})
    return urllib.request.urlopen(r, timeout=120).read()


if __name__ == "__main__":
    for name, (source, res) in SETS.items():
        files = json.loads(fetch(f"https://api.polyhaven.com/files/{source}"))
        for part, key in MAPS.items():
            to = os.path.join(TO, f"fahrzeug_{name}_{part}.png")
            if os.path.exists(to):
                continue
            e = files[key][res]["png"]
            d = fetch(e["url"])
            assert hashlib.md5(d).hexdigest() == e["md5"], to
            im = Image.open(io.BytesIO(d))
            if part == "height":
                a = np.asarray(im).astype(np.float32)
                a = a if a.ndim == 2 else a[..., 0]
                a = (a - a.min()) / max(float(np.ptp(a)), 1e-6)
                im = Image.fromarray((a * 255 + 0.5).astype(np.uint8))
            else:
                a = np.asarray(im.convert("RGB")) if im.mode != "I;16" else np.asarray(im)
                im = Image.fromarray(a)
            im.save(to + ".neu", "PNG")
            os.replace(to + ".neu", to)
            print(
                name,
                part,
                im.size,
                os.path.getsize(to) >> 10,
                "KB",
                "Mittel",
                np.asarray(im).reshape(-1, len(im.getbands())).mean(0).round(1),
            )
