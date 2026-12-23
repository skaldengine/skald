"""Modelle aus dem Lager ohne Schnee und mit eigenen Materialnamen, damit sie im Labor niemandem in die Quere kommen.
python art/labor/ki/leihen.py [Name …]      vorher: python art/labor/lager.py
-> games/labor/models/ki_<name>.skraw"""

import json
import os
import struct
import sys

import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path.insert(0, ROOT + "/art")
from skraw_lesen import lies

SPIEL = ROOT + "/games/labor/models/"
SCHNEE = {"schneedecke", "snow", "ice"}
NAMEN = "haus0 haus1 laterne handlaterne fass kiste karren brunnen sitzstamm buendel banner0 schild0 campfire schale"
NAMEN = (NAMEN + " kiefer0 kiefer1 kiefer2 kiefer3 truemmer0 truemmer1 truemmer2 rock0 rock1 rock2 wanderer").split()


def leihe(name):
    m = lies(f"{ROOT}/cache/lager/models/{name}.skraw")
    h = m["h"]
    weg = [i for i, k in enumerate(h["materials"]) if k in SCHNEE]
    t = m["T"][~np.isin(m["M"], weg)]
    mat = m["M"][~np.isin(m["M"], weg)]
    # Nur die Ecken behalten, die noch jemand braucht
    da = np.zeros(h["verts"], bool)
    da[t.ravel()] = True
    neu = np.cumsum(da) - 1
    bleibt = [i for i in range(len(h["materials"])) if i not in weg]
    platz = np.zeros(len(h["materials"]), np.uint32)
    platz[bleibt] = np.arange(len(bleibt))
    h = dict(h, verts=int(da.sum()), tris=len(t), materials=["ki_" + h["materials"][i] for i in bleibt])
    felder = [m[k][da] for k in ("P", "N", "uv", "col")]
    if not h["skinned"]:
        felder[3][:, 1] = 0
    else:
        felder += [m["J"][da], m["W"][da]]
    felder += [neu[t].astype("<u4"), platz[mat].astype("<u4")]
    if h.get("tangents"):
        felder.append(m["tan"][da])
    b = json.dumps(h).encode()
    b += b" " * (-len(b) % 4)
    ziel = f"{SPIEL}ki_{name}.skraw"
    with open(f"{ROOT}/cache/lager/models/{name}.skraw", "rb") as f:
        marke = f.read(4)
    with open(ziel + ".tmp", "wb") as f:
        f.write(marke + struct.pack("<I", len(b)) + b)
        for a in felder:
            f.write(a.tobytes())
    os.replace(ziel + ".tmp", ziel)
    print(name, len(t), h["materials"])


if __name__ == "__main__":
    for n in sys.argv[1:] or NAMEN:
        leihe(n)
