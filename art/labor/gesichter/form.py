"""Baut Kopf mit Formzielen und legt ihn als kopf.npz ab. python art/labor/gesichter/form.py"""

import os, sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blick import normals, shot
from kopf import AUGE, HAUT, MITTE, altern, gewichte, lid_frei, polygons, subdivide, weich

ZW = "cache/gesichter/"


def zunge(p):
    """Zwei eigene Ziele: Zungenspitze an den Gaumen, Zunge zwischen die Zähne. p: alle Ecken von ICT"""
    a, b = 14062, 17039
    q = p[a:b]
    # Die Zunge ist der Teil dieser Gruppe, der in der Mitte oben liegt
    t = (np.abs(q[:, 0]) < 1.75) & (q[:, 1] < -2.6) & (q[:, 1] > -5.2) & (q[:, 2] < 9.6)
    k = weich((q[:, 2] - 5.0) / 4.2) * t
    up, out = np.zeros_like(p), np.zeros_like(p)
    up[a:b, 1] = k**1.5 * 0.95
    up[a:b, 2] = k * 0.15
    out[a:b, 2] = k * 0.85
    out[a:b, 1] = k * 0.30
    return up, out


# Alte Haut ist weich und wandert weiter als die des jungen Modells
MEHR = {"browDown": 1.45, "browInnerUp": 1.4, "browOuterUp": 1.3, "noseSneer": 1.2, "mouthFrown": 1.2}


def bauen():
    d = np.load(ZW + "ict.npz")
    p = d["v"] + np.tensordot(gewichte(), d["ident"], 1)
    poly = polygons(d)
    haut = [q for q in poly if (q[0] < HAUT).all()]
    S, uv, quads = subdivide(haut, HAUT, d["uv"])
    ziele = {}
    fein = lambda x: S @ x[:HAUT]
    P = fein(p)
    t = np.concatenate([quads[:, [0, 1, 2], 0], quads[:, [0, 2, 3], 0]])
    P = altern(P, normals(P, t), t)
    for n, x in zip(d["names"], d["expr"]):
        x = x.astype(float) * next((m for a, m in MEHR.items() if n.startswith(a)), 1)
        if n.startswith("Pupil"):
            continue
        if n.startswith("eyeLook"):
            for a, b in AUGE.values():
                x[a:b] = 0
        y = fein(x)
        if n.startswith("eyeBlink"):
            y = lid_frei(P, y, "l" if n.endswith("_L") else "r")
        ziele[str(n)] = (y, x[HAUT:])
    for n, x in zip(("tongueUp", "tongueOut"), zunge(p)):
        ziele[n] = (np.zeros_like(P), x[HAUT:])
    rest = d["tris"][(d["tris"] >= HAUT).all(1)] - HAUT
    ruv = d["tuv"][(d["tris"] >= HAUT).all(1)]
    np.savez(
        ZW + "kopf.npz",
        p=P,
        uv=uv,
        quads=quads,
        rest=p[HAUT:],
        rest_t=rest,
        rest_uv=d["uv"][ruv],
        namen=np.array(list(ziele)),
        ziele=np.stack([z[0] for z in ziele.values()]).astype(np.float32),
        ziele_rest=np.stack([z[1] for z in ziele.values()]).astype(np.float32),
        orig=(S.indices[S.indptr[:-1]]),
    )
    print("Kopf: %d Ecken, %d Vierecke, %d Ziele" % (len(P), len(quads), len(ziele)))
    return P, t, ziele, p, rest


if __name__ == "__main__":
    from PIL import Image

    P, t, z, p, rest = bauen()
    s = lambda q, y: shot(q, t, y, (560, 720), 30, (0, 1.5, 0))
    im = [s(P, 0), s(P, 35), s(P, 90)]
    e = lambda **k: P + sum(z[n][0] * w for n, w in k.items())
    im2 = [
        s(e(eyeBlink_L=1, eyeBlink_R=1, jawOpen=0.6), 0),
        s(e(browDown_L=1, browDown_R=1, noseSneer_L=0.6, noseSneer_R=0.6), 35),
        s(
            e(browInnerUp_L=1, browInnerUp_R=1, mouthSmile_L=0.8, mouthSmile_R=0.8, cheekSquint_L=1, cheekSquint_R=1),
            20,
        ),
    ]
    Image.fromarray(np.concatenate([np.concatenate(im, 1), np.concatenate(im2, 1)], 0)).save(ZW + "form.png")
    for k, c in MITTE.items():
        o = np.linalg.norm(P - c, axis=1)
        print(k, "nächste Haut am Auge", o.min().round(3))
