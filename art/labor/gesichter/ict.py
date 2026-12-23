"""Liest das freie Kopfmodell ICT-FaceKit (MIT, siehe LICENCES.md) einmal ein und legt es als ict.npz ab.
python -I art/labor/gesichter/ict.py cache/gesichter/ict/ICT-FaceKit-master/FaceXModel cache/gesichter/ict.npz"""

import glob, os, sys
import numpy as np


def corners(path):
    """Ecken, UV und Flächen (Ort, UV) einer OBJ-Datei"""
    v, t, f = [], [], []
    for z in open(path, encoding="ascii", errors="replace"):
        p = z.split()
        if not p:
            continue
        if p[0] == "v":
            v.append([float(a) for a in p[1:4]])
        elif p[0] == "vt":
            t.append([float(a) for a in p[1:3]])
        elif p[0] == "f":
            f.append([[int(a) - 1 for a in q.split("/")[:2]] for q in p[1:]])
    return np.array(v), np.array(t), f


def places(path):
    return np.array([[float(a) for a in z.split()[1:4]] for z in open(path) if z.startswith("v ")])


def main(src, dst):
    v, uv, f = corners(os.path.join(src, "generic_neutral_mesh.obj"))
    # Flächen in Dreiecke zerlegen, jedes merkt sich seine Fläche
    tris, tuv, of = [], [], []
    for k, q in enumerate(f):
        for i in range(1, len(q) - 1):
            c = (q[0], q[i], q[i + 1])
            tris.append([a[0] for a in c])
            tuv.append([a[1] for a in c])
            of.append(k)
    names = sorted(os.path.basename(p)[:-4] for p in glob.glob(os.path.join(src, "*.obj")))
    ident = [n for n in names if n.startswith("identity")]
    expr = [n for n in names if not n.startswith("identity") and n != "generic_neutral_mesh"]
    get = lambda n: (places(os.path.join(src, n + ".obj")) - v).astype(np.float32)
    np.savez_compressed(
        dst,
        v=v.astype(np.float32),
        uv=uv.astype(np.float32),
        tris=np.array(tris, np.int32),
        tuv=np.array(tuv, np.int32),
        of=np.array(of, np.int32),
        ident=np.stack([get(n) for n in ident]),
        expr=np.stack([get(n) for n in expr]),
        names=np.array(expr),
    )


if __name__ == "__main__":
    main(*sys.argv[1:])
