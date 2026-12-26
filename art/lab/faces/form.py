import os, sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gaze import normals, shot
from head import EYE, SKIN, MIDDLE, age, weights, lid_free, polygons, subdivide, soft

ZW = "cache/faces/"


def tongue(p):
    a, b = 14062, 17039
    q = p[a:b]
    t = (np.abs(q[:, 0]) < 1.75) & (q[:, 1] < -2.6) & (q[:, 1] > -5.2) & (q[:, 2] < 9.6)
    k = soft((q[:, 2] - 5.0) / 4.2) * t
    up, out = np.zeros_like(p), np.zeros_like(p)
    up[a:b, 1] = k**1.5 * 0.95
    up[a:b, 2] = k * 0.15
    out[a:b, 2] = k * 0.85
    out[a:b, 1] = k * 0.30
    return up, out


MORE = {"browDown": 1.45, "browInnerUp": 1.4, "browOuterUp": 1.3, "noseSneer": 1.2, "mouthFrown": 1.2}


def make():
    d = np.load(ZW + "ict.npz")
    p = d["v"] + np.tensordot(weights(), d["ident"], 1)
    poly = polygons(d)
    skin = [q for q in poly if (q[0] < SKIN).all()]
    S, uv, quads = subdivide(skin, SKIN, d["uv"])
    targets = {}
    fine = lambda x: S @ x[:SKIN]
    P = fine(p)
    t = np.concatenate([quads[:, [0, 1, 2], 0], quads[:, [0, 2, 3], 0]])
    P = age(P, normals(P, t), t)
    for n, x in zip(d["names"], d["expr"]):
        x = x.astype(float) * next((m for a, m in MORE.items() if n.startswith(a)), 1)
        if n.startswith("Pupil"):
            continue
        if n.startswith("eyeLook"):
            for a, b in EYE.values():
                x[a:b] = 0
        y = fine(x)
        if n.startswith("eyeBlink"):
            y = lid_free(P, y, "l" if n.endswith("_L") else "r")
        targets[str(n)] = (y, x[SKIN:])
    for n, x in zip(("tongueUp", "tongueOut"), tongue(p)):
        targets[n] = (np.zeros_like(P), x[SKIN:])
    rest = d["tris"][(d["tris"] >= SKIN).all(1)] - SKIN
    ruv = d["tuv"][(d["tris"] >= SKIN).all(1)]
    np.savez(
        ZW + "head.npz",
        p=P,
        uv=uv,
        quads=quads,
        rest=p[SKIN:],
        rest_t=rest,
        rest_uv=d["uv"][ruv],
        names=np.array(list(targets)),
        targets=np.stack([z[0] for z in targets.values()]).astype(np.float32),
        targets_rest=np.stack([z[1] for z in targets.values()]).astype(np.float32),
        orig=(S.indices[S.indptr[:-1]]),
    )
    print("head: %d vertices, %d quads, %d targets" % (len(P), len(quads), len(targets)))
    return P, t, targets, p, rest


if __name__ == "__main__":
    from PIL import Image

    P, t, z, p, rest = make()
    s = lambda q, y: shot(q, t, y, (560, 720), 30, (0, 1.5, 0))
    inside = [s(P, 0), s(P, 35), s(P, 90)]
    e = lambda **k: P + sum(z[n][0] * w for n, w in k.items())
    inside2 = [
        s(e(eyeBlink_L=1, eyeBlink_R=1, jawOpen=0.6), 0),
        s(e(browDown_L=1, browDown_R=1, noseSneer_L=0.6, noseSneer_R=0.6), 35),
        s(
            e(browInnerUp_L=1, browInnerUp_R=1, mouthSmile_L=0.8, mouthSmile_R=0.8, cheekSquint_L=1, cheekSquint_R=1),
            20,
        ),
    ]
    Image.fromarray(np.concatenate([np.concatenate(inside, 1), np.concatenate(inside2, 1)], 0)).save(ZW + "form.png")
    for k, c in MIDDLE.items():
        o = np.linalg.norm(P - c, axis=1)
        print(k, "nearest skin at the eye", o.min().round(3))
