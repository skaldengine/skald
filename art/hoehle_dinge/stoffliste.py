import json
import os
import struct

import szenen
from orte import ROOT
from skraw import Part, write
from .werkstatt import M, SPIEL, lade


def scans():
    from PIL import Image

    Image.MAX_IMAGE_PIXELS = None
    for n, mat, neu in (
        ("wirbel", "hoehle_wirbel", "hoehle_wirbel"),
        ("raeucher", "hoehle_raeucher", "hoehle_raeucher"),
        ("fluegelwesen", "hoehle_fluegelwesen", "hoehle_fluegelwesen"),
        ("buddha", "hoehle_buddha", "hoehle_buddha"),
        ("versammlung", "hoehle_versammlung", "hoehle_versammlung"),
        ("paradies", "hoehle_paradies", "hoehle_paradies"),
    ):
        P, N, U, C, T, m, mats = lade("hoehle_" + n)
        lo, hi = P.min(0), P.max(0)
        q = (lo + hi) / 2
        q[1] = q[1] if n == "wirbel" else lo[1]
        write(M + neu + ".skraw", [Part(mat, P - q, N, T, U, C)])
        print("   ", neu, (hi - lo).round(2))
    kleiner()


def kleiner():
    from PIL import Image

    Image.MAX_IMAGE_PIXELS = None
    for n in ("wirbel", "raeucher", "buddha", "versammlung", "paradies", "marble_cliff_05"):
        for k in ("base", "norm", "orm", "height"):
            f = SPIEL + f"textures/hoehle_{n}_{k}.png"
            b = Image.open(f)
            if b.size[0] > 2048:
                b = b.resize((2048, 2048 * b.size[1] // b.size[0]), Image.LANCZOS)
                b.save(f + ".neu", "PNG", compress_level=1)
                os.replace(f + ".neu", f)
                print("   ", n, k, b.size, flush=True)


def stoffe():
    import re

    K = open(ROOT + "/games/klamm/materials.toml", encoding="utf8").read()
    H = open(ROOT + "/art/hoehle_stoffe.toml", encoding="utf8").read()
    teile = {}
    for t in re.split(r"(?m)^(?=\[)", K + "\n" + H):
        if t.startswith("["):
            teile[t[1 : t.index("]")]] = t.rstrip() + "\n"
    G = open(SPIEL + "game.toml", encoding="utf8").read()
    namen = szenen.modelle(SPIEL, "hoehle") | set(re.findall(r'"(\w+)"', G[G.index("preload") :])) | {"wanderer"}
    auf = set()
    for n in namen:
        for p in (M, ROOT + "/cache/art/models/"):
            if os.path.exists(p + n + ".skraw"):
                with open(p + n + ".skraw", "rb") as f:
                    f.read(4)
                    (k,) = struct.unpack("<I", f.read(4))
                    auf |= set(json.loads(f.read(k))["materials"])
                break
    fehlt = auf - set(teile)
    print("Stoffe", len(auf), "fehlt", fehlt)
    open(SPIEL + "materials.toml", "w", encoding="utf8", newline="\n").write(
        "\n".join(t for n, t in teile.items() if n in auf)
    )
