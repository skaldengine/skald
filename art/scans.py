"""Scans von Poly Haven (https://polyhaven.com, Lizenz CC0): nach cache/scans laden und in den Ordner eines Spiels
einbauen. Was ein Spiel braucht, steht bei ihm."""

import hashlib
import json
import os
import subprocess
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from orte import ROOT
from PIL import Image
from szenen import programm

Image.MAX_IMAGE_PIXELS = None
SCANS = Path(ROOT, "cache", "scans")
# Pflanzen und Steine, die als ganze Sammlung in einer Datei liegen: je Teil ein Modell
MENGEN = {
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


def datei(ziel, e):
    if ziel.exists() and ziel.stat().st_size == e["size"]:
        return
    d = hole(e["url"])
    assert hashlib.md5(d).hexdigest() == e["md5"], ziel
    ziel.parent.mkdir(parents=True, exist_ok=True)
    ziel.write_bytes(d)


def eins(a):
    art, name, res = a
    try:
        f = json.loads(hole(f"https://api.polyhaven.com/files/{name}"))
        if art == "modelle":
            g = f["gltf"][res]["gltf"]
            datei(SCANS / art / name / f"{name}.gltf", g)
            for p, e in g["include"].items():
                datei(SCANS / art / name / p, e)
            # Die Umrisse der Blätter stehen nicht in der glTF-Datei
            for k in ("Alpha", "leaves_alpha"):
                if k in f:
                    datei(SCANS / art / name / "alpha.png", f[k][res]["png"])
        elif art == "himmel":
            datei(SCANS / art / f"{name}.hdr", f["hdri"][res]["hdr"])
        else:
            for k, w in (("base", "Diffuse"), ("norm", "nor_dx"), ("arm", "arm"), ("height", "Displacement")):
                if w in f:
                    e = f[w][res]
                    t = "png" if w == "Displacement" else "jpg"
                    datei(SCANS / art / name / f"{k}.{t}", e[t])
        return f"ok {name}"
    except Exception as x:
        return f"FEHLER {name}: {x}"


def laden(alle):
    """alle: (modelle|texturen|himmel, Name, Auflösung). Vorhandenes wird übersprungen"""
    with ThreadPoolExecutor(4) as p:
        for r in p.map(eins, alle):
            print(r, flush=True)


def blaetter(name):
    """Setzt den Umriss in die Farbtextur ein und gibt die angepasste glTF-Datei zurück"""
    o = SCANS / "modelle" / name
    g = json.loads((o / f"{name}.gltf").read_text())
    if not (o / "alpha.png").exists():
        return o / f"{name}.gltf"
    a = Image.open(o / "alpha.png")
    a = Image.fromarray((np.asarray(a) >> 8).astype(np.uint8)) if a.mode.startswith("I") else a.convert("L")
    for m in g["materials"]:
        if m.get("alphaMode", "OPAQUE") == "OPAQUE":
            continue
        m["alphaMode"] = "MASK"
        bild = g["images"][g["textures"][m["pbrMetallicRoughness"]["baseColorTexture"]["index"]]["source"]]
        if bild["uri"].endswith("_rgba.png"):
            continue
        d = Image.open(o / bild["uri"]).convert("RGB")
        d.putalpha(a.resize(d.size, Image.LANCZOS))
        bild["uri"] = "textures/" + Path(bild["uri"]).stem + "_rgba.png"
        bild["mimeType"] = "image/png"
        d.save(o / bild["uri"], compress_level=1)
    z = o / f"{name}_blatt.gltf"
    z.write_text(json.dumps(g))
    return z


def modell(name, spiel):
    """Einbauen mit `skald import`. spiel: Name oder Ordner"""
    cmd = [programm(), "--game", str(spiel), "import", str(blaetter(name)), "--name", name, "--static"]
    cmd += ["--split"] if name in MENGEN else []
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf8", cwd=ROOT)
    print(name, "ok" if r.returncode == 0 else (r.stdout + r.stderr)[-600:], flush=True)


def textur(name, ordner):
    """Satz aus Farbe, Normale, Verdeckung/Rauheit/Metall und Höhe nach ordner/<name>_*.png"""
    o, z = SCANS / "texturen" / name, Path(ordner)
    z.mkdir(parents=True, exist_ok=True)

    def ablegen(b, teil):
        # Daneben schreiben und umbenennen: eine zweite Verknüpfung auf das alte Bild behält ihren Inhalt
        neben = z / f"{name}_{teil}.png.tmp"
        b.save(neben, "PNG", compress_level=1)
        os.replace(neben, z / f"{name}_{teil}.png")

    for quelle, teil in (("base", "base"), ("norm", "norm"), ("arm", "orm")):
        ablegen(Image.open(o / f"{quelle}.jpg").convert("RGB"), teil)
    h = np.asarray(Image.open(o / "height.png")).astype(np.float32)
    h = h[..., 0] if h.ndim == 3 else h
    a, b = np.percentile(h, [0.2, 99.8])
    ablegen(Image.fromarray((np.clip((h - a) / max(b - a, 1e-6), 0, 1) * 255 + 0.5).astype(np.uint8)), "height")
    print(name, h.shape, a, b, flush=True)
