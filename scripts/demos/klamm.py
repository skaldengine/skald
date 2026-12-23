"""Bereitet das Spiel `klamm` vor: Scans aus cache/scans werden Modelle, Texturen und Himmel in games/klamm.
Aufruf: python scripts/demos/fetch_scans.py && python scripts/demos/klamm.py [modelle|texturen|himmel] [Name ...]"""

import json, subprocess, sys
from pathlib import Path
import numpy as np
from PIL import Image

Image.MAX_IMAGE_PIXELS = None
WURZEL = Path(__file__).resolve().parents[2]
SCANS, SPIEL = WURZEL / "cache" / "scans", WURZEL / "games" / "klamm"
sys.path.insert(0, str(WURZEL / "art"))
from szenen import programm  # noqa: E402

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


def modelle(nur):
    for o in sorted((SCANS / "modelle").iterdir()):
        if nur and o.name not in nur:
            continue
        cmd = [programm(), "--game", "klamm", "import", str(blaetter(o.name)), "--name", o.name, "--static"] + (
            ["--split"] if o.name in MENGEN else []
        )
        r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf8", cwd=WURZEL)
        print(o.name, "ok" if r.returncode == 0 else (r.stdout + r.stderr)[-600:], flush=True)


def texturen(nur):
    z = SPIEL / "textures"
    z.mkdir(parents=True, exist_ok=True)
    for o in sorted((SCANS / "texturen").iterdir()):
        if nur and o.name not in nur:
            continue
        Image.open(o / "base.jpg").convert("RGB").save(z / f"{o.name}_base.png", compress_level=1)
        Image.open(o / "norm.jpg").convert("RGB").save(z / f"{o.name}_norm.png", compress_level=1)
        Image.open(o / "arm.jpg").convert("RGB").save(z / f"{o.name}_orm.png", compress_level=1)
        h = np.asarray(Image.open(o / "height.png")).astype(np.float32)
        h = h[..., 0] if h.ndim == 3 else h
        a, b = np.percentile(h, [0.2, 99.8])
        Image.fromarray((np.clip((h - a) / max(b - a, 1e-6), 0, 1) * 255 + 0.5).astype(np.uint8)).save(
            z / f"{o.name}_height.png", compress_level=1
        )
        print(o.name, h.shape, a, b, flush=True)


def hdr(p):
    """Liest Radiance .hdr (RGBE, zeilenweise gepackt)"""
    d = p.read_bytes()
    k = d.index(b"\n\n") + 2
    e = d.index(b"\n", k)
    _, h, _, w = d[k:e].split()
    h, w, k = int(h), int(w), e + 1
    z = np.zeros((h, 4, w), np.uint8)
    for y in range(h):
        k += 4
        for c in range(4):
            x = 0
            while x < w:
                n = d[k]
                if n > 128:
                    z[y, c, x : x + n - 128] = d[k + 1]
                    x += n - 128
                    k += 2
                else:
                    z[y, c, x : x + n] = np.frombuffer(d, np.uint8, n, k + 1)
                    x += n
                    k += n + 1
    return (z[:, :3] * np.ldexp(1.0, z[:, 3:].astype(int) - 136)).transpose(0, 2, 1).astype(np.float32)


def himmel(nur):
    import shutil
    from scipy.ndimage import gaussian_filter

    (SPIEL / "skies").mkdir(parents=True, exist_ok=True)
    for p in sorted((SCANS / "himmel").glob("*.hdr")):
        shutil.copy2(p, SPIEL / "skies" / p.name.replace("_puresky", ""))
        b = hdr(p)
        l = b.max(-1)
        y, x = np.unravel_index(gaussian_filter(l, 3).argmax(), l.shape)
        r = max(1, int(l.shape[1] * 0.004))
        f = b[max(y - r, 0) : y + r, max(x - r, 0) : x + r].reshape(-1, 3).max(0)
        print(
            p.stem,
            "u %.4f" % ((x + 0.5) / l.shape[1]),
            "Höhe %.1f" % (90 - (y + 0.5) / l.shape[0] * 180),
            "Farbe",
            (f / f.max()).round(2),
            "max",
            l.max(),
            flush=True,
        )


if __name__ == "__main__":
    was = sys.argv[1] if len(sys.argv) > 1 else "alles"
    nur = set(sys.argv[2:])
    for k, f in (("texturen", texturen), ("himmel", himmel), ("modelle", modelle)):
        if was in (k, "alles"):
            f(nur)
