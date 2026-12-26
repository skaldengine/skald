import os
import sys

import numpy as np
from scipy.spatial import cKDTree

import mesh
import dotpicture
from human import ROOT, Human, into, frame
from textile import folds
import skraw
from sdf import noise

OUT = os.path.join(ROOT, "tests", "lab", "models")
F = np.float32
THICK = 0.0112
FAR = (82, 96, 62)

RIGHT = dict(
    front=(0.20, -0.30, -0.93), inside=(-1, 0.0, -0.18), bottom=(-0.20, 0.46, -0.86), upper=(0.10, -0.50, -0.86),
    thumb=[(0.42, 0.72, 0.55), (0.80, 0.58, 0.10), (0.97, 0.20, -0.10)], firm={2: (14, 34, 22)},
)  # fmt: skip
LINKS = dict(
    front=(0.52, 0.10, -0.85), inside=(0.22, 0.97, 0.10), bottom=(0.42, 0.34, -0.84), upper=(-0.30, -0.70, -0.64),
    thumb=[(0.50, 0.45, 0.74), (0.72, 0.66, 0.20), (0.80, 0.58, -0.08)], firm={},
)  # fmt: skip
HANDS = {
    "smg": (
        dict(RIGHT, point=(0.0150, -0.020, 0.030)),
        dict(LINKS, point=(0.000, 0.0405, -0.238)),
    ),
    "flinte": (
        dict(
            RIGHT, point=(0.0180, -0.012, 0.030), front=(0.20, -0.16, -0.96), inside=(-0.97, -0.06, -0.2),
            bottom=(-0.42, 0.62, -0.66), upper=(0.10, -0.30, -0.95),
            firm={2: (10, 26, 18)},
        ),
        dict(LINKS, point=(0.000, -0.0005, -0.402), bottom=(0.34, 0.30, -0.89), upper=(0.22, -0.12, -0.96), long=2.8),
    ),
    "rifle": (
        dict(
            RIGHT, point=(0.0180, 0.010, 0.020), front=(0.18, -0.60, -0.78), inside=(-0.96, -0.12, -0.2),
            firm={2: (10, 26, 18)},
        ),
        dict(LINKS, point=None, z=-0.330),
    ),
    "pistol": (
        dict(RIGHT, point=(0.0140, 0.004, 0.024), front=(0.16, -0.18, -0.97)),
        dict(
            LINKS, point=(-0.0280, -0.010, 0.008), front=(0.05, -0.42, -0.90), inside=(1, -0.10, -0.25),
            bottom=(0.42, 0.30, -0.86), thumb=[(0.62, 0.30, 0.72), (0.93, 0.10, 0.35), (0.99, 0.12, 0.05)],
        ),
    ),
    "machete": (
        dict(
            RIGHT, point=(0.0135, 0.002, -0.050), front=(0.10, -0.97, 0.22), inside=(-1, -0.10, 0.0),
            bottom=(-0.30, -0.80, -0.52), upper=(0.10, -0.10, -0.99), firm={},
            thumb=[(0.42, 0.72, 0.55), (0.62, 0.78, 0.10), (0.60, 0.70, -0.40)],
        ),
        None,
    ),
}  # fmt: skip


def points(P, T, spacing=0.0022):
    e = P[T]
    fl = np.linalg.norm(np.cross(e[:, 1] - e[:, 0], e[:, 2] - e[:, 0]), axis=1) / 2
    k = np.minimum((fl / spacing**2 * 1.6).astype(int) + 1, 20000)
    w = np.repeat(np.arange(len(T)), k)
    rng = np.random.default_rng(2)
    r, s = np.sqrt(rng.random(len(w)))[:, None], rng.random(len(w))[:, None]
    return e[w, 0] * (1 - r) + e[w, 1] * r * (1 - s) + e[w, 2] * r * s


class Picture:
    def __init__(s):
        M = s.M = Human()
        M.stand()
        K = M.bone()
        idx = {k[0]: i for i, k in enumerate(K)}
        s.calm = M.bend(M.v, M.w)
        W = np.zeros((len(M.v), len(K)))
        for i, z in enumerate(M.target):
            W[:, z] += M.w[:, i]
        q = M.g["body"][:, 0]
        arm = s.arm = K[idx["arm_r"]][2]
        x = np.where(s.calm[:, :1] > 0, 1, -1) * np.array([[1.0, 0, 0]]) + [[0, 1, 1]]
        s.long = ((s.calm - arm * x) * x) @ np.array([0.6, -0.8, 0])
        hand = W[:, [idx["hand_l"], idx["hand_r"], idx["fingers_l"], idx["fingers_r"]]].sum(1)
        m, l = s.calm[q].mean(1), s.long[q].mean(1)
        s.meshes = {}
        for n, v in (("L", -1), ("R", 1)):
            side = m[:, 0] * v > 0.2
            s.meshes[n] = (
                q[side & ((hand[q].min(1) > 0.35) | (l > 0.505))],
                q[side & (l > 0.12) & (l < 0.525) & (hand[q].max(1) < 0.75)],
            )

    def finger(s, n, R, w, f):
        K = s.M.head
        k = [K["finger%d-%d.%s" % (f, i, n)] for i in (1, 2, 3)]
        p = [w + R["wrist." + n] @ (k[0] - K["wrist." + n])]
        for i in range(3):
            v = k[i + 1] - k[i] if i < 2 else (k[2] - k[1]) * 0.86
            p.append(p[-1] + R["finger%d-%d.%s" % (f, i + 1, n)] @ v)
        return p

    def posture(s, n, h, tree):
        M = s.M
        A = frame(h["front"], h["inside"])
        R = M.hand(n, h["front"], h["inside"], {3: (0, 0, 0)}, h["thumb"])
        K = M.head
        middle = R["wrist." + n] @ ((K["finger3-1." + n] - K["wrist." + n]) * 0.70)
        wrist = np.array(h["point"], float) - middle - A[:, 1] * 0.0205
        crooked = {}
        for f in (2, 3, 4, 5):
            if f in h["firm"]:
                crooked[f] = h["firm"][f]
                continue
            g = [0, 0, 0]
            for i in range(3):
                before = 1.0
                while g[i] < FAR[i]:
                    g[i] += 3
                    p = s.finger(n, M.hand(n, h["front"], h["inside"], {f: g}, []), wrist, f)
                    t = np.linspace(0.35 if i == 0 else 0.1, 1, 6)[:, None]
                    d = tree.query(p[i] + (p[i + 1] - p[i]) * t)[0].min()
                    if d < THICK and d < before:
                        g[i] -= 3
                        break
                    before = d
            crooked[f] = tuple(g)
        print("   %s fingers" % n, crooked)
        R = M.hand(n, h["front"], h["inside"], crooked, h["thumb"])
        M.arm(n, into(h["upper"]), into(h["bottom"]), R)
        M.put(R)
        return wrist - M.p["wrist." + n]

    def build(s, n, h, tree):
        way = s.posture(n, h, tree)
        B = s.M.bend(s.M.v, s.M.w) + way
        nb = mesh.normals(B, mesh.three(s.M.g["body"][:, 0]))
        out = []
        for textile, q in zip(("pvp_glove", "pvp_jacket"), s.meshes[n]):
            q, (p, nn, r, l) = mesh.only(q, B, nb, s.calm, s.long[:, None])
            l = l[:, 0]
            if textile == "pvp_glove":
                p = p + nn * (0.0020 + 0.013 * np.clip((0.555 - l) / 0.04, 0, 1))[:, None]
            else:
                p = p - into(h["upper"]) * (np.clip(0.25 - l, 0, 1) * h.get("long", 0))[:, None]
                p = mesh.smoothen(p, q, 5, 0.6)
                p = p + nn * (0.014 - 0.006 * np.clip((l - 0.40) / 0.1, 0, 1))[:, None]
            for _ in range(2):
                p, q, (r, _l) = mesh.fine(p, q, (r, r[:, :1]))
            nn = mesh.normals(p, mesh.three(q))
            if textile == "pvp_jacket":
                p = p + nn * folds(r, nn, s.arm, 1.05)[:, None] * 1.25
            else:
                p = p + nn * (noise(r.astype(F), 150, 2, seed=4) * 0.0006)[:, None]
            nn = mesh.normals(p, mesh.three(q))
            A = mesh.neighbours(q, len(p))
            hollow = p
            for _ in range(4):
                hollow = A @ hollow
            deep = ((hollow - p) * nn).sum(1)
            C = np.zeros((len(p), 4), F)
            C[:, 0] = np.clip(1 - deep * 190, 0.3, 1)
            C[:, 2] = np.clip(0.42 + 0.3 * noise(r.astype(F), 9, 2, seed=3) - deep * 70, 0, 1)
            out.append(skraw.Part(textile, p, nn, mesh.three(q), None, C))
        return out


def bottom(P, z):
    m = np.abs(P[:, 2] - z) < 0.02
    return (0.0, float(P[m, 1].min()), z)


def finished(names, gaze):
    b = Picture()
    for name in names:
        print(name)
        parts = dotpicture.model("pvp_" + name)
        O = np.concatenate([points(p, t) for p, t, _ in parts])
        every = list(parts)
        for n, h, word in zip("RL", HANDS[name], ("right", "links")):
            if not h:
                continue
            if h["point"] is None:
                h = dict(h, point=bottom(O, h["z"]))
            t = b.build(n, h, cKDTree(O))
            skraw.write(os.path.join(OUT, "pvp_hand_%s_%s.skraw" % (name, word)), t)
            for x, f in zip(t, ((0.35, 0.33, 0.30), (0.62, 0.55, 0.40))):
                f = np.array(f) * (1 if n == "R" else (0.8, 1.0, 1.25))
                every.append((np.asarray(x.pos, float), x.tris.astype(int), f))
            O = np.concatenate([O, points(np.asarray(t[0].pos, float), t[0].tris.astype(int))])
        if gaze:
            a = ("right", "links", dotpicture.slanted(8, 12), dotpicture.slanted(-50, 20), dotpicture.slanted(200, 10))
            dotpicture.picture(every, a, 520).save(os.path.join(ROOT, "cache", "pvp_h_%s.png" % name))


if __name__ == "__main__":
    finished([a for a in sys.argv[1:] if a[0] != "-"] or list(HANDS), "--gaze" in sys.argv)
