"""Maße und Dreiecke aller Modelle.  python art/masse.py [name …]"""

import glob, json, os, struct, sys, numpy as np

D = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "cache", "art", "models")
for f in [os.path.join(D, a + ".skraw") for a in sys.argv[1:]] or sorted(glob.glob(D + "/*.skraw")):
    with open(f, "rb") as q:
        b = q.read(8)
        h = json.loads(q.read(struct.unpack("<I", b[4:8])[0]))
        P = np.fromfile(q, "<f4", h["verts"] * 3).reshape(-1, 3)
    lo, hi = P.min(0), P.max(0)
    print(
        "%-14s %9d  x %6.2f…%6.2f  y %6.2f…%6.2f  z %6.2f…%6.2f  %s"
        % (os.path.basename(f)[:-6], h["tris"], lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], " ".join(h["materials"]))
    )
