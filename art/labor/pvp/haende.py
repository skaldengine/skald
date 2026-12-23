"""Hände und Ärmel für die Ich-Ansicht: je Waffe eine rechte und eine linke, um genau diese Waffe geschlossen.
Achsen und Ursprung wie die Waffe (waffen.py), deshalb liegen sie ohne weitere Angaben richtig.
python art/labor/pvp/haende.py [--blick] [waffe …]"""

import os
import sys

import numpy as np
from scipy.spatial import cKDTree

import netz
import punktbild
from mensch import ROOT, Mensch, ein, rahmen
from stoff import falten
import skraw
from sdf import noise

OUT = os.path.join(ROOT, "games", "labor", "models")
F = np.float32
DICK = 0.0112
WEIT = (82, 96, 62)

# punkt: wo die Handfläche anliegt. vorn: Mittelhand, innen: Handfläche, unten: Unterarm zur Hand hin, oben: Oberarm.
# fest: Finger mit festen Winkeln (2 = Zeigefinger), alle anderen schließen sich, bis sie anliegen
RECHTS = dict(
    vorn=(0.20, -0.30, -0.93), innen=(-1, 0.0, -0.18), unten=(-0.20, 0.46, -0.86), oben=(0.10, -0.50, -0.86),
    daumen=[(0.42, 0.72, 0.55), (0.80, 0.58, 0.10), (0.97, 0.20, -0.10)], fest={2: (14, 34, 22)},
)  # fmt: skip
LINKS = dict(
    vorn=(0.52, 0.10, -0.85), innen=(0.22, 0.97, 0.10), unten=(0.42, 0.34, -0.84), oben=(-0.30, -0.70, -0.64),
    daumen=[(0.50, 0.45, 0.74), (0.72, 0.66, 0.20), (0.80, 0.58, -0.08)], fest={},
)  # fmt: skip
HAENDE = {
    "smg": (
        dict(RECHTS, punkt=(0.0150, -0.020, 0.030)),
        dict(LINKS, punkt=(0.000, 0.0405, -0.238)),
    ),
    "flinte": (
        dict(
            RECHTS, punkt=(0.0180, -0.012, 0.030), vorn=(0.20, -0.16, -0.96), innen=(-0.97, -0.06, -0.2),
            unten=(-0.42, 0.62, -0.66), oben=(0.10, -0.30, -0.95),
            fest={2: (10, 26, 18)},
        ),
        # Fast gestreckt: die Schulter bleibt neben dem Auge, sonst sieht man beim Zielen in den Ärmel
        dict(LINKS, punkt=(0.000, -0.0005, -0.402), unten=(0.34, 0.30, -0.89), oben=(0.22, -0.12, -0.96), lang=2.8),
    ),
    "gewehr": (
        dict(
            RECHTS, punkt=(0.0180, 0.010, 0.020), vorn=(0.18, -0.60, -0.78), innen=(-0.96, -0.12, -0.2),
            fest={2: (10, 26, 18)},
        ),
        dict(LINKS, punkt=None, z=-0.330),
    ),
    "pistole": (
        dict(RECHTS, punkt=(0.0140, 0.004, 0.024), vorn=(0.16, -0.18, -0.97)),
        dict(
            LINKS, punkt=(-0.0280, -0.010, 0.008), vorn=(0.05, -0.42, -0.90), innen=(1, -0.10, -0.25),
            unten=(0.42, 0.30, -0.86), daumen=[(0.62, 0.30, 0.72), (0.93, 0.10, 0.35), (0.99, 0.12, 0.05)],
        ),
    ),
    "machete": (
        dict(
            RECHTS, punkt=(0.0135, 0.002, -0.050), vorn=(0.10, -0.97, 0.22), innen=(-1, -0.10, 0.0),
            unten=(-0.30, -0.80, -0.52), oben=(0.10, -0.10, -0.99), fest={},
            daumen=[(0.42, 0.72, 0.55), (0.62, 0.78, 0.10), (0.60, 0.70, -0.40)],
        ),
        None,
    ),
}  # fmt: skip


def punkte(P, T, abstand=0.0022):
    """Dichte Punkte auf der Oberfläche"""
    e = P[T]
    fl = np.linalg.norm(np.cross(e[:, 1] - e[:, 0], e[:, 2] - e[:, 0]), axis=1) / 2
    k = np.minimum((fl / abstand**2 * 1.6).astype(int) + 1, 20000)
    w = np.repeat(np.arange(len(T)), k)
    rng = np.random.default_rng(2)
    r, s = np.sqrt(rng.random(len(w)))[:, None], rng.random(len(w))[:, None]
    return e[w, 0] * (1 - r) + e[w, 1] * r * (1 - s) + e[w, 2] * r * s


class Bild:
    """Der Mensch in Ruhe, einmal geladen: Netze von Handschuh und Ärmel je Seite"""

    def __init__(s):
        M = s.M = Mensch()
        M.stand()
        K = M.knochen()
        idx = {k[0]: i for i, k in enumerate(K)}
        s.ruhe = M.biege(M.v, M.w)
        W = np.zeros((len(M.v), len(K)))
        for i, z in enumerate(M.ziel):
            W[:, z] += M.w[:, i]
        q = M.g["body"][:, 0]
        arm = s.arm = K[idx["arm_r"]][2]
        x = np.where(s.ruhe[:, :1] > 0, 1, -1) * np.array([[1.0, 0, 0]]) + [[0, 1, 1]]
        s.lang = ((s.ruhe - arm * x) * x) @ np.array([0.6, -0.8, 0])
        hand = W[:, [idx["hand_l"], idx["hand_r"], idx["fingers_l"], idx["fingers_r"]]].sum(1)
        m, l = s.ruhe[q].mean(1), s.lang[q].mean(1)
        s.netze = {}
        for n, v in (("L", -1), ("R", 1)):
            seite = m[:, 0] * v > 0.2
            s.netze[n] = (
                q[seite & ((hand[q].min(1) > 0.35) | (l > 0.505))],
                q[seite & (l > 0.12) & (l < 0.525) & (hand[q].max(1) < 0.75)],
            )

    def finger(s, n, R, w, f):
        """Gelenke eines Fingers samt Spitze"""
        K = s.M.kopf
        k = [K["finger%d-%d.%s" % (f, i, n)] for i in (1, 2, 3)]
        p = [w + R["wrist." + n] @ (k[0] - K["wrist." + n])]
        for i in range(3):
            v = k[i + 1] - k[i] if i < 2 else (k[2] - k[1]) * 0.86
            p.append(p[-1] + R["finger%d-%d.%s" % (f, i + 1, n)] @ v)
        return p

    def haltung(s, n, h, baum):
        """Drehungen der Hand und die Verschiebung, mit der die Handfläche am Punkt liegt"""
        M = s.M
        A = rahmen(h["vorn"], h["innen"])
        R = M.hand(n, h["vorn"], h["innen"], {3: (0, 0, 0)}, h["daumen"])
        K = M.kopf
        mitte = R["wrist." + n] @ ((K["finger3-1." + n] - K["wrist." + n]) * 0.70)
        wrist = np.array(h["punkt"], float) - mitte - A[:, 1] * 0.0205
        krumm = {}
        for f in (2, 3, 4, 5):
            if f in h["fest"]:
                krumm[f] = h["fest"][f]
                continue
            g = [0, 0, 0]
            for i in range(3):
                vor = 1.0
                while g[i] < WEIT[i]:
                    g[i] += 3
                    p = s.finger(n, M.hand(n, h["vorn"], h["innen"], {f: g}, []), wrist, f)
                    t = np.linspace(0.35 if i == 0 else 0.1, 1, 6)[:, None]
                    d = baum.query(p[i] + (p[i + 1] - p[i]) * t)[0].min()
                    # Berührt er schon am Anfang, darf er sich noch lösen
                    if d < DICK and d < vor:
                        g[i] -= 3
                        break
                    vor = d
            krumm[f] = tuple(g)
        print("   %s Finger" % n, krumm)
        R = M.hand(n, h["vorn"], h["innen"], krumm, h["daumen"])
        M.arm(n, ein(h["oben"]), ein(h["unten"]), R)
        M.setze(R)
        return wrist - M.p["wrist." + n]

    def bau(s, n, h, baum):
        weg = s.haltung(n, h, baum)
        B = s.M.biege(s.M.v, s.M.w) + weg
        nb = netz.normalen(B, netz.drei(s.M.g["body"][:, 0]))
        out = []
        for stoff, q in zip(("pvp_handschuh", "pvp_jacke"), s.netze[n]):
            q, (p, nn, r, l) = netz.nur(q, B, nb, s.ruhe, s.lang[:, None])
            l = l[:, 0]
            if stoff == "pvp_handschuh":
                p = p + nn * (0.0020 + 0.013 * np.clip((0.555 - l) / 0.04, 0, 1))[:, None]
            else:
                # lang: Oberarm gestreckt, damit der offene Ärmel hinter dem Auge endet
                p = p - ein(h["oben"]) * (np.clip(0.25 - l, 0, 1) * h.get("lang", 0))[:, None]
                p = netz.glaetten(p, q, 5, 0.6)
                p = p + nn * (0.014 - 0.006 * np.clip((l - 0.40) / 0.1, 0, 1))[:, None]
            for _ in range(2):
                p, q, (r, _l) = netz.fein(p, q, (r, r[:, :1]))
            nn = netz.normalen(p, netz.drei(q))
            if stoff == "pvp_jacke":
                p = p + nn * falten(r, nn, s.arm, 1.05)[:, None] * 1.25
            else:
                p = p + nn * (noise(r.astype(F), 150, 2, seed=4) * 0.0006)[:, None]
            nn = netz.normalen(p, netz.drei(q))
            A = netz.nachbarn(q, len(p))
            hohl = p
            for _ in range(4):
                hohl = A @ hohl
            tief = ((hohl - p) * nn).sum(1)
            C = np.zeros((len(p), 4), F)
            C[:, 0] = np.clip(1 - tief * 190, 0.3, 1)
            C[:, 2] = np.clip(0.42 + 0.3 * noise(r.astype(F), 9, 2, seed=3) - tief * 70, 0, 1)
            out.append(skraw.Part(stoff, p, nn, netz.drei(q), None, C))
        return out


def unten(P, z):
    """Tiefster Punkt der Waffe um z herum"""
    m = np.abs(P[:, 2] - z) < 0.02
    return (0.0, float(P[m, 1].min()), z)


def fertig(namen, blick):
    b = Bild()
    for name in namen:
        print(name)
        teile = punktbild.modell("pvp_" + name)
        O = np.concatenate([punkte(p, t) for p, t, _ in teile])
        alle = list(teile)
        for n, h, wort in zip("RL", HAENDE[name], ("rechts", "links")):
            if not h:
                continue
            if h["punkt"] is None:
                h = dict(h, punkt=unten(O, h["z"]))
            t = b.bau(n, h, cKDTree(O))
            skraw.write(os.path.join(OUT, "pvp_hand_%s_%s.skraw" % (name, wort)), t)
            for x, f in zip(t, ((0.35, 0.33, 0.30), (0.62, 0.55, 0.40))):
                f = np.array(f) * (1 if n == "R" else (0.8, 1.0, 1.25))
                alle.append((np.asarray(x.pos, float), x.tris.astype(int), f))
            # Die linke Hand der Pistole liegt um die rechte
            O = np.concatenate([O, punkte(np.asarray(t[0].pos, float), t[0].tris.astype(int))])
        if blick:
            a = ("rechts", "links", punktbild.schraeg(8, 12), punktbild.schraeg(-50, 20), punktbild.schraeg(200, 10))
            punktbild.bild(alle, a, 520).save(os.path.join(ROOT, "cache", "pvp_h_%s.png" % name))


if __name__ == "__main__":
    fertig([a for a in sys.argv[1:] if a[0] != "-"] or list(HAENDE), "--blick" in sys.argv)
