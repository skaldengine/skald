"""Ein Mensch aus den freien Daten von MakeHuman (CC0): Form, Haltung, Gewichte, Kleider.
Geholt werden sie von mensch_holen.py. Engine-Achsen: y oben, Blick nach −z, rechts +x, Meter."""

import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
from orte import ROOT

MH = os.path.join(ROOT, "cache", "pvp_quellen", "mh")
F = np.float64
ARM = np.array([0.60, -0.80, 0.0])
INNEN = np.array([-0.80, -0.60, 0.0])


def ein(v):
    v = np.asarray(v, F)
    return v / np.linalg.norm(v, axis=-1, keepdims=True).clip(1e-12)


def dreh(achse, grad):
    a = ein(achse)
    w = np.radians(grad)
    K = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + np.sin(w) * K + (1 - np.cos(w)) * K @ K


def zu(a, b):
    """kürzeste Drehung von a nach b"""
    a, b = ein(a), ein(b)
    v = np.cross(a, b)
    s = np.linalg.norm(v)
    return np.eye(3) if s < 1e-9 else dreh(v, np.degrees(np.arctan2(s, a @ b)))


def halb(R, t=0.5):
    """ein Teil einer Drehung"""
    w = np.degrees(np.arccos(np.clip((np.trace(R) - 1) / 2, -1, 1)))
    a = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]])
    return np.eye(3) if w < 1e-6 else dreh(a, w * t)


def rahmen(vorn, seite):
    """Achsen als Spalten: vorn, Fläche nach außen, quer"""
    x = ein(vorn)
    y = ein(np.asarray(seite, F) - x * (x @ seite))
    return np.stack([x, y, np.cross(x, y)], 1)


def obj(pfad):
    """Ecken, Texturpunkte und Vierecke je Gruppe"""
    v, t, g, name = [], [], {}, ""
    for z in open(pfad, encoding="utf8", errors="replace"):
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


# Knochen von MakeHuman → Knochen von Skald. Was fehlt, erbt vom Elternknochen
KARTE = {
    "root": "hips", "pelvis": "hips", "spine05": "hips", "spine04": "spine", "spine03": "spine", "spine02": "chest",
    "spine01": "chest", "neck01": "neck", "neck02": "neck", "neck03": "head", "head": "head", "clavicle": "clav",
    "shoulder01": "clav", "upperarm01": "arm", "lowerarm01": "fore", "wrist": "hand", "finger2-1": "fingers",
    "finger3-1": "fingers", "finger4-1": "fingers", "finger5-1": "fingers", "upperleg01": "leg", "lowerleg01": "shin",
    "foot": "foot", "toe1-1": "toe", "toe2-1": "toe", "toe3-1": "toe", "toe4-1": "toe", "toe5-1": "toe",
}  # fmt: skip


class Mensch:
    def __init__(s, form=(("caucasian-male-young", 1.0), ("universal-male-young-maxmuscle-averageweight", 0.55),
                          ("universal-male-young-averagemuscle-averageweight", 0.45)), hoehe=1.79):  # fmt: skip
        s.v, s.vt, s.g = obj(os.path.join(MH, "base.obj"))
        for name, k in form:
            for z in open(os.path.join(MH, name + ".target")):
                w = z.split()
                if len(w) == 4 and w[0][0] != "#":
                    s.v[int(w[0])] += k * np.array([float(x) for x in w[1:]])
        s.dm = s.v.copy()
        haut = np.unique(s.g["body"][:, 0])
        lo, hi = s.v[haut, 1].min(), s.v[haut, 1].max()
        s.k = hoehe / (hi - lo)
        s.lo = lo
        s.v = s.welt(s.v)
        d = json.load(open(os.path.join(MH, "default.mhskel")))
        J = {k: s.v[x].mean(0) for k, x in d["joints"].items()}
        s.kopf = {k: J[b["head"]] for k, b in d["bones"].items()}
        s.eltern = {k: b["parent"] for k, b in d["bones"].items()}
        s.namen = [k for k in s._reihe()]
        w = json.load(open(os.path.join(MH, "default_weights.mhw")))["weights"]
        s.w = np.zeros((len(s.v), len(s.namen)))
        for k, x in w.items():
            x = np.array(x, F)
            s.w[x[:, 0].astype(int), s.namen.index(k)] = x[:, 1]
        s.w[s.w.sum(1) < 1e-6, s.namen.index("head")] = 1
        s.w /= s.w.sum(1, keepdims=True)
        s.R = {k: np.eye(3) for k in s.namen}

    def welt(s, v):
        """Dezimeter, Blick nach +z → Meter, Blick nach −z, Sohle auf 0"""
        return (np.asarray(v, F) - [0, s.lo, 0]) * s.k * [-1, 1, -1]

    def _reihe(s):
        fertig = []
        while len(fertig) < len(s.eltern):
            fertig += [k for k, e in s.eltern.items() if k not in fertig and (e is None or e in fertig)]
        return fertig

    # ---- Haltung: Drehungen gelten in der Welt, Kinder ohne eigene erben sie
    def setze(s, R):
        s.R, s.p = {}, {}
        for k in s.namen:
            e = s.eltern[k]
            s.R[k] = R[k] if k in R else (s.R[e] if e else np.eye(3))
            s.p[k] = s.kopf[k].copy() if e is None else s.p[e] + s.R[e] @ (s.kopf[k] - s.kopf[e])

    def biege(s, v, w):
        o = np.zeros_like(v)
        for i, k in enumerate(s.namen):
            m = w[:, i] > 0
            if m.any():
                o[m] += w[m, i, None] * ((v[m] - s.kopf[k]) @ s.R[k].T + s.p[k])
        return o

    def hand(s, seite, vorn, innen, krumm, daumen, R=None):
        """Hand ausrichten: vorn = Mittelhand entlang, innen = Handfläche. krumm: je Finger drei Winkel"""
        n = "." + seite
        h = s.kopf["wrist" + n]
        a = s.kopf["finger3-1" + n] - h
        quer = s.kopf["finger5-1" + n] - s.kopf["finger2-1" + n]
        flach = np.cross(a, quer) * (1 if seite == "R" else -1)
        B = rahmen(a, flach)
        H = rahmen(vorn, innen) @ B.T
        R = {} if R is None else R
        R["wrist" + n] = H
        # Achse, um die sich ein Finger zur Handfläche hin schließt
        A = rahmen(vorn, innen) * [1, 1, 1 if seite == "R" else -1]
        for f, w in krumm.items():
            r = H @ (s.kopf["finger%d-2%s" % (f, n)] - s.kopf["finger%d-1%s" % (f, n)])
            # Die Ruhehand ist gespreizt: Finger erst nebeneinander legen
            q = zu(r, A @ [1, 0.06, (3.4 - f) * SPREIZ]) @ H
            for i, g in enumerate(w):
                q = dreh(A[:, 2] * (1 if seite == "R" else -1), g) @ q
                R["finger%d-%d%s" % (f, i + 1, n)] = q
        q = H
        for i, z in enumerate(daumen):
            # Glieder des Daumens als Richtungen: vorn, zur Handfläche, zur Daumenseite
            a, b = "finger1-%d%s" % (i + 1, n), "finger1-%d%s" % (i + 2, n)
            r = s.kopf[b] - s.kopf[a] if b in s.kopf else r
            q = zu(q @ r, A @ z) @ q
            R[a] = q
        return R

    def arm(s, seite, oben, unten, R):
        """Ober- und Unterarm in diese Richtungen, die Drehung der Hand verteilt sich über den Unterarm"""
        n = "." + seite
        A = zu(s.kopf["lowerarm01" + n] - s.kopf["upperarm01" + n], oben)
        R["upperarm01" + n] = A
        R["upperarm02" + n] = A
        B = zu(A @ (s.kopf["wrist" + n] - s.kopf["lowerarm01" + n]), unten) @ A
        R["lowerarm01" + n] = B
        H = R.get("wrist" + n, B)
        d = H @ B.T
        # nur der Anteil um die Achse des Unterarms
        x = ein(unten)
        w = np.array([d[2, 1] - d[1, 2], d[0, 2] - d[2, 0], d[1, 0] - d[0, 1]]) / 2
        g = np.degrees(np.arctan2(w @ x, (np.trace(d) - 1) / 2))
        R["lowerarm01" + n] = dreh(x, g * 0.15) @ B
        R["lowerarm02" + n] = dreh(x, g * 0.6) @ B
        return R

    def stand(s, faust=None):
        """Ruhehaltung der Skald-Figuren: Arme schräg nach unten, Fäuste um einen Stab entlang z"""
        R = {}
        for seite, m in (("L", -1), ("R", 1)):
            x = np.array([m, 1, 1])
            n = "." + seite
            f = faust or FAUST
            s.hand(seite, ARM * x, INNEN * x, f["finger"], f["daumen"], R)
            s.arm(seite, ARM * x, ARM * x, R)
            b = s.kopf["lowerleg01" + n] - s.kopf["upperleg01" + n]
            R["upperleg01" + n] = zu(b, [0.015 * m, -1, 0.0])
            u = s.kopf["foot" + n] - s.kopf["lowerleg01" + n]
            R["lowerleg01" + n] = zu(u, [0.012 * m, -1, 0.045])
            z = ein((s.kopf["toe2-1" + n] - s.kopf["foot" + n]) * [1, 0, 1])
            R["foot" + n] = zu(z, [0.12 * m, 0, -1])
        s.setze(R)

    # ---- Kleider: jede Ecke hängt an drei Ecken der Haut
    def kleid(s, name):
        d = os.path.join(MH, "clothes", name)
        v, t, g = obj(os.path.join(d, name + ".obj"))
        skal, an, z = {}, False, []
        for l in open(os.path.join(d, name + ".mhclo"), encoding="utf8", errors="replace"):
            w = l.split()
            if not w:
                continue
            if w[0] in ("x_scale", "y_scale", "z_scale"):
                i = "xyz".index(w[0][0])
                skal[i] = abs(s.dm[int(w[1]), i] - s.dm[int(w[2]), i]) / float(w[3])
            elif w[0] == "verts":
                an = True
            elif w[0] in ("weights", "delete_verts"):
                an = False
            elif an:
                z.append([float(x) for x in w] if len(w) == 9 else [float(w[0])] * 3 + [1, 0, 0, 0, 0, 0])
        z = np.array(z)
        i, b, o = z[:, :3].astype(int), z[:, 3:6], z[:, 6:9] * [skal[0], skal[1], skal[2]]
        p = s.welt((s.dm[i] * b[..., None]).sum(1) + o)
        w = (s.w[i] * b.clip(0)[..., None]).sum(1)
        return p, w / w.sum(1, keepdims=True), t, np.concatenate(list(g.values()))

    # ---- Knochen und Gewichte für Skald
    def knochen(s):
        """Liste (Name, Elternnummer, Lage) in der jetzigen Haltung, dazu die Spalten der Gewichte"""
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
        ziel = []
        for k in s.namen:
            q = k
            while q.split(".")[0] not in KARTE:
                q = s.eltern[q]
            z = KARTE[q.split(".")[0]]
            z = z if z in idx else z + "_" + k[-1].lower()
            ziel.append(idx[z])
        s.ziel = np.array(ziel)
        return out

    def skald(s, w):
        """Gewichte der Haut → je Ecke vier Knochen von Skald"""
        W = np.zeros((len(w), s.ziel.max() + 1))
        for i, z in enumerate(s.ziel):
            W[:, z] += w[:, i]
        return vier(W)


def vier(W):
    o = np.argsort(-W, 1)[:, :4]
    x = np.take_along_axis(W, o, 1)
    return o.astype(np.uint8), x / x.sum(1, keepdims=True).clip(1e-9)


def liste(knochen):
    """Knochen im Format von skraw.write"""
    out = []
    for n, e, p in knochen:
        q = p - (knochen[e][2] if e >= 0 else 0)
        out.append(dict(name=n, parent=e, pos=[float(x) for x in q], rot=[0.0, 0.0, 0.0, 1.0]))
    return out


SPREIZ = 0.03
# Faust um einen Stab von 3,5 cm
FAUST = dict(
    finger={2: (56, 74, 40), 3: (62, 78, 45), 4: (66, 80, 45), 5: (70, 78, 45)},
    daumen=[(0.62, 0.62, 0.48), (0.80, 0.60, 0.02), (0.93, 0.18, -0.30)],
)
