import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
from places import ROOT

MH = os.path.join(ROOT, "cache", "pvp_sources", "mh")
F = np.float64
ARM = np.array([0.60, -0.80, 0.0])
INSIDE = np.array([-0.80, -0.60, 0.0])


def into(v):
    v = np.asarray(v, F)
    return v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-12)


def turn(axis, degree):
    a = into(axis)
    w = np.radians(degree)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + np.sin(w) * K + (1 - np.cos(w)) * K @ K


def shut(a, b):
    a, b = into(a), into(b)
    v = np.cross(a, b)
    s = np.linalg.norm(v)
    return np.eye(3) if s < 1e-9 else turn(v, np.degrees(np.arctan2(s, a @ b)))


def half(R, t=0.5):
    w = np.degrees(np.arccos(np.clip((np.trace(R) - 1) / 2, -1, 1)))
    a = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]])
    return np.eye(3) if w < 1e-6 else turn(a, w * t)


def frame(front, side):
    x = into(front)
    y = into(np.asarray(side, F) - x * (x @ side))
    return np.stack([x, y, np.cross(x, y)], 1)


def obj(route):
    v, t, g, name = [], [], {}, ""
    for z in open(route, encoding="utf8", errors="replace"):
        w = z.split()
        if not w:
            continue
        if w[0] == "v":
            v.append([float(x) for x in w[1:4]])
        elif w[0] == "vt":
            t.append([float(x) for x in w[1:3]])
        elif w[0] == "g":
            name = w[1]
        elif w[0] == "f":
            e = [x.split("/") for x in w[1:]]
            e = e if len(e) == 4 else e + [e[-1]]
            g.setdefault(name, []).append([[int(x[0]) - 1 for x in e], [int(x[1] or 1) - 1 for x in e]])
    return np.array(v, F), np.array(t, F), {k: np.array(x, int) for k, x in g.items()}


CHART = {
    "root": "hips", "pelvis": "hips", "spine05": "hips", "spine04": "spine", "spine03": "spine", "spine02": "chest",
    "spine01": "chest", "neck01": "neck", "neck02": "neck", "neck03": "head", "head": "head", "clavicle": "clav",
    "shoulder01": "clav", "upperarm01": "arm", "lowerarm01": "fore", "wrist": "hand", "finger2-1": "fingers",
    "finger3-1": "fingers", "finger4-1": "fingers", "finger5-1": "fingers", "upperleg01": "leg", "lowerleg01": "shin",
    "foot": "foot", "toe1-1": "toe", "toe2-1": "toe", "toe3-1": "toe", "toe4-1": "toe", "toe5-1": "toe",
}  # fmt: skip


class Human:
    def __init__(s, form=(("caucasian-male-young", 1.0), ("universal-male-young-maxmuscle-averageweight", 0.55),
                          ("universal-male-young-averagemuscle-averageweight", 0.45)), height=1.79):  # fmt: skip
        s.v, s.vt, s.g = obj(os.path.join(MH, "base.obj"))
        for name, k in form:
            for z in open(os.path.join(MH, name + ".target")):
                w = z.split()
                if len(w) == 4 and w[0][0] != "#":
                    s.v[int(w[0])] += k * np.array([float(x) for x in w[1:]])
        s.dm = s.v.copy()
        skin = np.unique(s.g["body"][:, 0])
        lo, hi = s.v[skin, 1].min(), s.v[skin, 1].max()
        s.k = height / (hi - lo)
        s.lo = lo
        s.v = s.world(s.v)
        d = json.load(open(os.path.join(MH, "default.mhskel")))
        J = {k: s.v[x].mean(0) for k, x in d["joints"].items()}
        s.head = {k: J[b["head"]] for k, b in d["bones"].items()}
        s.parents = {k: b["parent"] for k, b in d["bones"].items()}
        s.names = [k for k in s._row()]
        w = json.load(open(os.path.join(MH, "default_weights.mhw")))["weights"]
        s.w = np.zeros((len(s.v), len(s.names)))
        for k, x in w.items():
            x = np.array(x, F)
            s.w[x[:, 0].astype(int), s.names.index(k)] = x[:, 1]
        s.w[s.w.sum(1) < 1e-6, s.names.index("head")] = 1
        s.w /= s.w.sum(1, keepdims=True)
        s.R = {k: np.eye(3) for k in s.names}

    def world(s, v):
        return (np.asarray(v, F) - [0, s.lo, 0]) * s.k * [-1, 1, -1]

    def _row(s):
        finished = []
        while len(finished) < len(s.parents):
            finished += [k for k, e in s.parents.items() if k not in finished and (e is None or e in finished)]
        return finished

    def put(s, R):
        s.R, s.p = {}, {}
        for k in s.names:
            e = s.parents[k]
            s.R[k] = R[k] if k in R else (s.R[e] if e else np.eye(3))
            s.p[k] = s.head[k].copy() if e is None else s.p[e] + s.R[e] @ (s.head[k] - s.head[e])

    def bend(s, v, w):
        o = np.zeros_like(v)
        for i, k in enumerate(s.names):
            m = w[:, i] > 0
            if m.any():
                o[m] += w[m, i, None] * ((v[m] - s.head[k]) @ s.R[k].T + s.p[k])
        return o

    def hand(s, side, front, inside, crooked, thumb, R=None):
        n = "." + side
        h = s.head["wrist" + n]
        a = s.head["finger3-1" + n] - h
        across = s.head["finger5-1" + n] - s.head["finger2-1" + n]
        flat = np.cross(a, across) * (1 if side == "R" else -1)
        B = frame(a, flat)
        H = frame(front, inside) @ B.T
        R = {} if R is None else R
        R["wrist" + n] = H
        A = frame(front, inside) * [1, 1, 1 if side == "R" else -1]
        for f, w in crooked.items():
            r = H @ (s.head["finger%d-2%s" % (f, n)] - s.head["finger%d-1%s" % (f, n)])
            q = shut(r, A @ [1, 0.06, (3.4 - f) * SPREAD]) @ H
            for i, g in enumerate(w):
                q = turn(A[:, 2] * (1 if side == "R" else -1), g) @ q
                R["finger%d-%d%s" % (f, i + 1, n)] = q
        q = H
        for i, z in enumerate(thumb):
            a, b = "finger1-%d%s" % (i + 1, n), "finger1-%d%s" % (i + 2, n)
            r = s.head[b] - s.head[a] if b in s.head else r
            q = shut(q @ r, A @ z) @ q
            R[a] = q
        return R

    def arm(s, side, upper, bottom, R):
        n = "." + side
        A = shut(s.head["lowerarm01" + n] - s.head["upperarm01" + n], upper)
        R["upperarm01" + n] = A
        R["upperarm02" + n] = A
        B = shut(A @ (s.head["wrist" + n] - s.head["lowerarm01" + n]), bottom) @ A
        R["lowerarm01" + n] = B
        H = R.get("wrist" + n, B)
        d = H @ B.T
        x = into(bottom)
        w = np.array([d[2, 1] - d[1, 2], d[0, 2] - d[2, 0], d[1, 0] - d[0, 1]]) / 2
        g = np.degrees(np.arctan2(w @ x, (np.trace(d) - 1) / 2))
        R["lowerarm01" + n] = turn(x, g * 0.15) @ B
        R["lowerarm02" + n] = turn(x, g * 0.6) @ B
        return R

    def stand(s, fist=None):
        R = {}
        for side, m in (("L", -1), ("R", 1)):
            x = np.array([m, 1, 1])
            n = "." + side
            f = fist or FIST
            s.hand(side, ARM * x, INSIDE * x, f["finger"], f["thumb"], R)
            s.arm(side, ARM * x, ARM * x, R)
            b = s.head["lowerleg01" + n] - s.head["upperleg01" + n]
            R["upperleg01" + n] = shut(b, [0.015 * m, -1, 0.0])
            u = s.head["foot" + n] - s.head["lowerleg01" + n]
            R["lowerleg01" + n] = shut(u, [0.012 * m, -1, 0.045])
            z = into((s.head["toe2-1" + n] - s.head["foot" + n]) * [1, 0, 1])
            R["foot" + n] = shut(z, [0.12 * m, 0, -1])
        s.put(R)

    def dress(s, name):
        d = os.path.join(MH, "clothes", name)
        v, t, g = obj(os.path.join(d, name + ".obj"))
        skal, on, z = {}, False, []
        for l in open(os.path.join(d, name + ".mhclo"), encoding="utf8", errors="replace"):
            w = l.split()
            if not w:
                continue
            if w[0] in ("x_scale", "y_scale", "z_scale"):
                i = "xyz".index(w[0][0])
                skal[i] = abs(s.dm[int(w[1]), i] - s.dm[int(w[2]), i]) / float(w[3])
            elif w[0] == "verts":
                on = True
            elif w[0] in ("weights", "delete_verts"):
                on = False
            elif on:
                z.append([float(x) for x in w] if len(w) == 9 else [float(w[0])] * 3 + [1, 0, 0, 0, 0, 0])
        z = np.array(z)
        i, b, o = z[:, :3].astype(int), z[:, 3:6], z[:, 6:9] * [skal[0], skal[1], skal[2]]
        p = s.world((s.dm[i] * b[..., None]).sum(1) + o)
        w = (s.w[i] * b.clip(0)[..., None]).sum(1)
        return p, w / w.sum(1, keepdims=True), t, np.concatenate(list(g.values()))

    def bone(s):
        P = s.p
        m = lambda k: P[k]
        out = [("hips", -1, (m("upperleg01.L") + m("upperleg01.R")) / 2 + [0, 0.03, 0])]
        out += [("spine", 0, m("spine04")), ("chest", 1, m("spine02")), ("neck", 2, m("neck01"))]
        out += [("head", 3, m("neck03"))]
        for n in "lr":
            N = "." + n.upper()
            k = len(out)
            out += [("clav_" + n, 2, m("clavicle" + N)), ("arm_" + n, k, m("upperarm01" + N))]
            out += [("fore_" + n, k + 1, m("lowerarm01" + N)), ("hand_" + n, k + 2, m("wrist" + N))]
            f = (m("finger2-1" + N) + m("finger5-1" + N)) / 2
            out += [("fingers_" + n, k + 3, f), ("leg_" + n, 0, m("upperleg01" + N))]
            out += [("shin_" + n, k + 5, m("lowerleg01" + N)), ("foot_" + n, k + 6, m("foot" + N))]
            out += [("toe_" + n, k + 7, m("toe2-1" + N))]
        idx = {b[0]: i for i, b in enumerate(out)}
        target = []
        for k in s.names:
            q = k
            while q.split(".")[0] not in CHART:
                q = s.parents[q]
            z = CHART[q.split(".")[0]]
            z = z if z in idx else z + "_" + k[-1].lower()
            target.append(idx[z])
        s.target = np.array(target)
        return out

    def skald(s, w):
        W = np.zeros((len(w), s.target.max() + 1))
        for i, z in enumerate(s.target):
            W[:, z] += w[:, i]
        return four(W)


def four(W):
    o = np.argsort(-W, 1)[:, :4]
    x = np.take_along_axis(W, o, 1)
    return o.astype(np.uint8), x / x.sum(1, keepdims=True).clip(1e-9)


def listing(bone):
    out = []
    for n, e, p in bone:
        q = p - (bone[e][2] if e >= 0 else 0)
        out.append(dict(name=n, parent=e, pos=[float(x) for x in q], rot=[0.0, 0.0, 0.0, 1.0]))
    return out


SPREAD = 0.03
FIST = dict(
    finger={2: (56, 74, 40), 3: (62, 78, 45), 4: (66, 80, 45), 5: (70, 78, 45)},
    thumb=[(0.62, 0.62, 0.48), (0.80, 0.60, 0.02), (0.93, 0.18, -0.30)],
)
