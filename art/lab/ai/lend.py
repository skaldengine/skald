import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path.insert(0, ROOT + "/art")
from skraw_read import lies

GAME = ROOT + "/tests/lab/models/"
SNOW = {"snowcover", "snow", "ice"}
NAMES = "house0 house1 lantern handlantern barrel crate cart well seatlog bundle banner0 shield0 campfire bowl"
NAMES = (NAMES + " pine0 pine1 pine2 pine3 debris0 debris1 debris2 rock0 rock1 rock2 wanderer").split()


def loan(name):
    m = lies(f"{ROOT}/cache/store/models/{name}.skraw")
    h = m["h"]
    way = [i for i, k in enumerate(h["materials"]) if k in SNOW]
    t = m["T"][~np.isin(m["M"], way)]
    mat = m["M"][~np.isin(m["M"], way)]
    da = np.zeros(h["verts"], bool)
    da[t.ravel()] = True
    new = np.cumsum(da) - 1
    stays = [i for i in range(len(h["materials"])) if i not in way]
    square = np.zeros(len(h["materials"]), np.uint32)
    square[stays] = np.arange(len(stays))
    h = dict(h, verts=int(da.sum()), tris=len(t), materials=["ai_" + h["materials"][i] for i in stays])
    fields = [m[k][da] for k in ("P", "N", "uv", "col")]
    if not h["skinned"]:
        fields[3][:, 1] = 0
    else:
        fields += [m["J"][da], m["W"][da]]
    fields += [new[t].astype("<u4"), square[mat].astype("<u4")]
    if h.get("tangents"):
        fields.append(m["tan"][da])
    b = json.dumps(h).encode()
    b += b" " * (-len(b) % 4)
    target = f"{GAME}ai_{name}.skraw"
    with open(f"{ROOT}/cache/store/models/{name}.skraw", "rb") as f:
        mark = f.read(4)
    with open(target + ".tmp", "wb") as f:
        f.write(mark + struct.pack("<I", len(b)) + b)
        for a in fields:
            f.write(a.tobytes())
    os.replace(target + ".tmp", target)
    print(name, len(t), h["materials"])


if __name__ == "__main__":
    for n in sys.argv[1:] or NAMES:
        loan(n)
