import hashlib
import json
import os
import subprocess
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from places import ROOT
from PIL import Image
from scenery import program

Image.MAX_IMAGE_PIXELS = None
SCANS = Path(ROOT, "cache", "scans")
AMOUNTS = {
    "fern_02",
    "grass_medium_01",
    "grass_medium_02",
    "moss_01",
    "celandine_01",
    "rock_moss_set_01",
    "rock_moss_set_02",
    "periwinkle_plant",
    "dandelion_01",
    "nettle_plant",
    "shrub_sorrel_01",
    "weed_plant_02",
    "bark_debris_01",
    "dry_branches_medium_01",
    "root_cluster_01",
    "shrub_01",
    "shrub_04",
}


def hole(url):
    r = urllib.request.Request(url, headers={"User-Agent": "asset-fetch/1.0"})
    return urllib.request.urlopen(r, timeout=120).read()


def file(target, e):
    if target.exists() and target.stat().st_size == e["size"]:
        return
    d = hole(e["url"])
    assert hashlib.md5(d).hexdigest() == e["md5"], target
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(d)


def one(a):
    art, name, res = a
    try:
        f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))
        if art == "models":
            g = f["gltf"][res]["gltf"]
            file(SCANS / art / name / f"{name}.gltf", g)
            for p, e in g["include"].items():
                file(SCANS / art / name / p, e)
            for k in ("Alpha", "leaves_alpha"):
                if k in f:
                    file(SCANS / art / name / "alpha.png", f[k][res]["png"])
        elif art == "sky":
            file(SCANS / art / f"{name}.hdr", f["hdri"][res]["hdr"])
        else:
            for k, w in (("base", "Diffuse"), ("norm", "nor_dx"), ("arm", "arm"), ("height", "Displacement")):
                if w in f:
                    e = f[w][res]
                    t = "png" if w == "Displacement" else "jpg"
                    file(SCANS / art / name / f"{k}.{t}", e[t])
        return f"ok {name}"
    except Exception as x:
        return f"ERRORS {name}: {x}"


def load(every):
    with ThreadPoolExecutor(4) as p:
        for r in p.map(one, every):
            print(r, flush=True)


def leaves(name):
    o = SCANS / "models" / name
    g = json.loads((o / f"{name}.gltf").read_text())
    if not (o / "alpha.png").exists():
        return o / f"{name}.gltf"
    a = Image.open(o / "alpha.png")
    a = Image.fromarray((np.asarray(a) >> 8).astype(np.uint8)) if a.mode.startswith("I") else a.convert("L")
    for m in g["materials"]:
        if m.get("alphaMode", "OPAQUE") == "OPAQUE":
            continue
        m["alphaMode"] = "MASK"
        picture = g["images"][g["textures"][m["pbrMetallicRoughness"]["baseColorTexture"]["index"]]["source"]]
        if picture["uri"].endswith("_rgba.png"):
            continue
        d = Image.open(o / picture["uri"]).convert("RGB")
        d.putalpha(a.resize(d.size, Image.LANCZOS))
        picture["uri"] = "textures/" + Path(picture["uri"]).stem + "_rgba.png"
        picture["mimeType"] = "image/png"
        d.save(o / picture["uri"], compress_level=1)
    z = o / f"{name}_leaf.gltf"
    z.write_text(json.dumps(g))
    return z


def model(name, game):
    cmd = [program(), "--game", str(game), "import", str(leaves(name)), "--name", name, "--static"]
    cmd += ["--split"] if name in AMOUNTS else []
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf8", cwd=ROOT)
    print(name, "ok" if r.returncode == 0 else (r.stdout + r.stderr)[-600:], flush=True)


def texture(name, folder):
    o, z = SCANS / "textures" / name, Path(folder)
    z.mkdir(parents=True, exist_ok=True)

    def shelve(b, part):
        beside = z / f"{name}_{part}.png.tmp"
        b.save(beside, "PNG", compress_level=1)
        os.replace(beside, z / f"{name}_{part}.png")

    for source, part in (("base", "base"), ("norm", "norm"), ("arm", "orm")):
        shelve(Image.open(o / f"{source}.jpg").convert("RGB"), part)
    h = np.asarray(Image.open(o / "height.png")).astype(np.float32)
    h = h[..., 0] if h.ndim == 3 else h
    a, b = np.percentile(h, [0.2, 99.8])
    shelve(Image.fromarray((np.clip((h - a) / max(b - a, 1e-6), 0, 1) * 255 + 0.5).astype(np.uint8)), "height")
    print(name, h.shape, a, b, flush=True)
