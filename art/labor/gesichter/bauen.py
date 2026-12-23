"""Setzt den Mönch zusammen und schreibt games/labor/models/gesichter_moench.skraw mit Knochen und Formzielen.
Vorher: ict.py, form.py, haut.py, kutte.py. python platz.py cpu -- python art/labor/gesichter/bauen.py"""

import json, os, struct, sys
import numpy as np
from scipy.interpolate import CubicSpline

HIER = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HIER, os.path.join(HIER, "..", "..")]
import auge, haare
from blick import normals
from kopf import MITTE, weich
from leib import KNOCHEN, ORT, aus_kopf, kapsel
from skraw import Part, write

ZW, ZIEL = "cache/gesichter/", "games/labor/models/gesichter_moench.skraw"
dreh = lambda n: np.asarray(n) * [-1, 1, -1]
NAMEN = [n for n, _, _ in KNOCHEN] + ["eye_l", "eye_r"]
NR = {n: i for i, n in enumerate(NAMEN)}
FERN = 0xFFFFFFFF


def knochen():
    orte = ORT | {"eye_" + s: aus_kopf(MITTE[s]) for s in "lr"}
    eltern = {n: p for n, p, _ in KNOCHEN} | {"eye_l": "head", "eye_r": "head"}
    out = []
    for n in NAMEN:
        p = eltern[n]
        rel = orte[n] - (orte[p] if p else 0)
        out.append(dict(name=n, parent=NR[p] if p else -1, pos=[float(v) for v in rel], rot=[0.0, 0.0, 0.0, 1.0]))
    return out


def gew(**w):
    """Gewichte je Ecke: head=…, neck=… → vier Knochen"""
    n = max(np.size(v) for v in w.values())
    j = np.tile(([NR[k] for k in w] + [0] * 4)[:4], (n, 1)).astype(np.uint8)
    g = np.stack([np.broadcast_to(np.asarray(v, float), n) for v in w.values()] + [np.zeros(n)] * (4 - len(w)), 1)
    return j, g


def hals(p):
    """Kopf, Hals und Brust weich verteilt. p in Zentimetern: Die Grenze läuft schräg vom Kinn zum Nacken"""
    y = p[:, 1] - np.interp(p[:, 2], [-8, 9], [-3.0, -8.6])
    kopf, brust = weich((y + 3.5) / 5.0), weich((-10.5 - y) / 5.0)
    return gew(head=kopf, neck=(1 - kopf) * (1 - brust), chest=(1 - kopf) * brust)


def feder(p, k=0.10, ohne=()):
    """Stoff: nächste Knochen weich gemischt, p in Metern"""
    seg = {"hips": ("hips", "spine"), "spine": ("spine", "chest"), "chest": ("chest", "neck"), "neck": ("neck", "head")}
    for s in "lr":
        seg |= {
            "clav_" + s: ("clav_" + s, "arm_" + s),
            "arm_" + s: ("arm_" + s, "fore_" + s),
            "fore_" + s: ("fore_" + s, "hand_" + s),
        }
        seg |= {"leg_" + s: ("leg_" + s, "shin_" + s), "shin_" + s: ("shin_" + s, "foot_" + s)}
    seg = {a: b for a, b in seg.items() if a not in ohne}
    D = np.stack([kapsel(p, ORT[a], ORT[b], 0, 0) for a, b in seg.values()], 1)
    w = np.clip(1 - (D - D.min(1, keepdims=True)) / k, 0, 1) ** 2
    o = np.argsort(-w, 1)[:, :4]
    w = np.take_along_axis(w, o, 1)
    return np.array([NR[a] for a in seg])[o].astype(np.uint8), w / w.sum(1, keepdims=True)


class Haut:
    """Haut mit den großen Falten im Netz, je Texturkachel ein Teil"""

    def __init__(s, k):
        q = k["quads"]
        s.t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
        s.ort, uv = s.t[..., 0], k["uv"][s.t[..., 1]]
        s.kachel = np.floor(uv[..., 0].mean(1)).astype(int)
        s.uv = uv - np.stack([s.kachel, 0 * s.kachel], 1)[:, None]
        s.uv[..., 1] = 1 - s.uv[..., 1]
        p, h, n = k["p"], np.zeros(len(k["p"])), np.zeros(len(k["p"]))
        for i, name in enumerate(("gesicht", "kopf")):
            g = np.load(ZW + name + "_grob.npz")["h"]
            m = s.kachel == i
            x = (s.uv[m] * g.shape[0]).astype(int).clip(0, g.shape[0] - 1)
            np.add.at(h, s.ort[m], g[x[..., 1], x[..., 0]])
            np.add.at(n, s.ort[m], 1)
        s.p = p + normals(p, s.ort) * (h / n.clip(1))[:, None]
        s.n = normals(s.p, s.ort)

    def teil(s, kachel, mat):
        m = s.kachel == kachel
        schl = np.c_[s.ort[m].reshape(-1, 1), np.round(s.uv[m].reshape(-1, 2) * 65536).astype(np.int64)]
        u, t = np.unique(schl, axis=0, return_inverse=True)
        o = u[:, 0]
        j, w = hals(s.p[o])
        innen = (np.abs(s.p[o, 0]) < 3.2) & (s.p[o, 1] < -1) & (s.p[o, 1] > -6) & (s.p[o, 2] < 8.4) & (s.p[o, 2] > 0.6)
        col = np.tile([1.0, 0, 0.5, 0], (len(o), 1))
        col[:, 0] = np.where(innen, 0.55, 1)
        return Part(mat, aus_kopf(s.p[o]), dreh(s.n[o]), t.reshape(-1, 3), u[:, 1:] / 65536, col, j, w), o


def rest(k, kacheln, mat):
    """Zähne, Zunge, Zahnfleisch und Tränenrand"""
    kach = np.floor(k["rest_uv"][..., 0].mean(1))
    m = np.isin(kach, kacheln)
    uv = (k["rest_uv"][m] - np.floor(k["rest_uv"][m].mean(1, keepdims=True)) * [1, 0]).reshape(-1, 2)
    schl = np.c_[k["rest_t"][m].reshape(-1, 1), np.round(uv * 65536).astype(np.int64)]
    u, t = np.unique(schl, axis=0, return_inverse=True)
    n = normals(k["rest"], k["rest_t"][m])
    o, p = u[:, 0], k["rest"][u[:, 0]]
    j, w = gew(head=np.ones(len(o)))
    col = np.tile([1.0, 0, 0.5, 0], (len(o), 1))
    if mat != "gesichter_traene":
        col[:, 0] = 0.35 + 0.65 * weich((p[:, 2] - 6.5) / 3.5)
    q = u[:, 1:] / 65536
    return Part(mat, aus_kopf(p), dreh(n[o]), t.reshape(-1, 3), np.c_[q[:, 0], 1 - q[:, 1]], col, j, w), o


def richtig(p, n, t):
    """Dreiecke so drehen, dass sie zur Normale passen"""
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    return np.where(((f * n[t[:, 0]]).sum(1) < 0)[:, None], t[:, [0, 2, 1]], t)


def augen():
    for s in "lr":
        p, n, uv, t, ao = auge.netz(s)
        j, w = gew(**{"eye_" + s: np.ones(len(p))})
        col = np.tile([1.0, 0, 0.5, 0], (len(p), 1))
        yield Part("gesichter_auge", aus_kopf(p), dreh(n), richtig(p, n, t), uv, col, j, w)


def haar(e, mat):
    p, y = e["p"], e["lauf"]
    if mat == "gesichter_bart":
        tief = weich((-9.0 - p[:, 1]) / 9.0) * weich(y * 1.5) * (p[:, 2] > 0) * 0.55
        nacken = weich((-2.0 - p[:, 1]) / 6.0) * (p[:, 2] < 0) * 0.6
        j, w = gew(head=1 - tief - nacken, chest=tief, neck=nacken)
    else:
        j, w = gew(head=np.ones(len(p)))
    return Part(mat, aus_kopf(p), dreh(e["n"]), e["t"], e["uv"], e["col"], j, w)


def feiner(p, u, n, reihen):
    """Auf das Doppelte verfeinern, weich durch die gerechneten Orte, und Knitter dazu, für die das Netz zu grob war"""
    g = np.concatenate([p, u], 1).reshape(reihen, n, 5)
    g[..., 3] = np.arange(n) / n
    rund = np.concatenate([g[:, -3:], g, g[:, :4]], 1)
    rund[:, :3, 3] -= 1
    rund[:, -4:, 3] += 1
    a, b = np.arange(-3, n + 4), np.arange(reihen)
    fa, fb = np.arange(2 * n) / 2, np.arange(2 * reihen - 1) / 2
    g = CubicSpline(b, CubicSpline(a, rund, axis=1)(fa), axis=0)(fb)
    return g[..., :3].reshape(-1, 3), g[..., 3:].reshape(-1, 2), 2 * n, 2 * reihen - 1


def stoff(d, name, mat, dick=0.0035, **kw):
    """Stoffbahn mit Dicke: außen, innen und der Saum dazwischen"""
    p, uv, n, r = feiner(d[name + "_p"], d[name + "_uv"], *d[name + "_n"])
    i = np.arange(n * (r - 1)).reshape(r - 1, n)
    q = np.stack([i, np.roll(i, -1, 1), np.roll(i, -1, 1) + n, i + n], -1).reshape(-1, 4)
    t = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    m = normals(p, t)
    aus = np.sign((m * (p - p.mean(0)) * [1, 0.2, 1]).sum(1).mean()) or 1
    if aus < 0:
        t, m = t[:, [0, 2, 1]], -m
    N = len(p)
    a, b = np.arange(n), np.roll(np.arange(n), -1)
    saum = []
    for z in (0, (r - 1) * n):
        u = np.stack([a + z, b + z, b + z + N, a + z + N], 1)
        saum.append(np.concatenate([u[:, [0, 1, 2]], u[:, [0, 2, 3]]]))
    P, T = np.concatenate([p + m * dick / 2, p - m * dick / 2]), np.concatenate([t, t[:, [0, 2, 1]] + N] + saum)
    col = np.tile([1.0, 0, 0.5, 0], (2 * N, 1))
    # Tiefe Falten sind dunkler: wie weit liegt die Stelle unter dem Mittel der Nachbarn
    g = p.reshape(r, n, 3)
    glatt = sum(np.roll(g, k, 1) for k in range(-9, 10)) / 19
    tief = ((g - glatt) * m.reshape(r, n, 3)).sum(2).ravel()
    col[:, 0] = np.tile(np.clip(1 + tief / 0.02, 0.45, 1), 2) * np.r_[np.ones(N), np.full(N, 0.6)]
    col[:, 2] = np.tile(np.random.default_rng(1).random(1), 2 * N)
    j, w = feder(P, **kw)
    return Part(mat, P, np.concatenate([m, -m]), T, np.tile(uv, (2, 1)) * [2, 1], col, j, w)


def anhaengen(pfad, of, ziele):
    """Formziele hinter das Netz schreiben, Aufbau siehe crates/skald-asset/src/mesh/raw.rs"""
    b = open(pfad, "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    kopf, daten = json.loads(b[8 : 8 + n]), b[8 + n :]
    kopf["morphs"] = [dict(name=a, count=len(s)) for a, s, _, _ in ziele]
    c = json.dumps(kopf).encode()
    c += b" " * (-len(c) % 4)
    with open(pfad + ".tmp", "wb") as f:
        f.write(b"SKRW" + struct.pack("<I", len(c)) + c + daten + of.astype("<u4").tobytes())
        for _, s, p, m in ziele:
            f.write(s.astype("<u4").tobytes() + p.astype("<f4").tobytes() + m.astype("<f4").tobytes())
    os.replace(pfad + ".tmp", pfad)


def main():
    k = np.load(ZW + "kopf.npz")
    h, H = Haut(k), len(k["p"])
    teile, platz = [], []
    for i, mat in enumerate(("gesichter_haut", "gesichter_kopf")):
        t, o = h.teil(i, mat)
        teile.append(t)
        platz.append(o)
    for kach, mat in (([2], "gesichter_mund"), ([3], "gesichter_zahn"), ([4, 5], "gesichter_traene")):
        t, o = rest(k, kach, mat)
        teile.append(t)
        platz.append(o + H)
    for t in augen():
        teile.append(t)
        platz.append(np.full(len(t.pos), FERN))
    fell = haare.alle(dict(k) | dict(p=h.p))
    for name, mat, ab in (
        ("bart", "gesichter_bart", 0),
        ("brauen", "gesichter_braue", 0),
        ("wimpern", "gesichter_wimper", H),
    ):
        teile.append(haar(fell[name], mat))
        platz.append(fell[name]["wurzel"] + ab)
    if os.path.exists(ZW + "kutte.npz"):
        d = np.load(ZW + "kutte.npz")
        for name, mat, kw in (
            ("rock", "gesichter_kutte", {}),
            ("umhang", "gesichter_kutte", dict(k=0.16)),
            ("kragen", "gesichter_kragen", dict(k=0.12)),
            ("kapuze", "gesichter_kragen", dict(k=0.08)),
        ):
            if name + "_p" in d:
                t = stoff(d, name, mat, ohne=("neck", "clav_l", "clav_r") if name == "umhang" else (), **kw)
                teile.append(t)
                platz.append(np.full(len(t.pos), FERN))
    of = np.concatenate(platz).astype(np.int64)
    ziele = []
    for i, name in enumerate(k["namen"]):
        a, b = k["ziele"][i].astype(float), k["ziele_rest"][i].astype(float)
        dn = np.concatenate([normals(h.p + a, h.ort) - h.n, np.zeros((len(b), 3))])
        d = np.concatenate([a, b])
        s = np.flatnonzero(np.linalg.norm(d, axis=1) > 0.002)
        ziele.append((str(name), s, dreh(d[s]) * 0.01, dreh(dn[s])))
    benutzt = np.zeros(H + len(k["rest"]), bool)
    for _, s, _, _ in ziele:
        benutzt[s] = True
    # Nicht jeder Punkt des Kopfes kommt in einem Teil vor
    da = np.zeros_like(benutzt)
    da[of[of != FERN]] = True
    benutzt &= da
    ziele = [(n, *(a[benutzt[z[0]]] for a in z)) for n, *z in ziele]
    neu = np.where(benutzt, np.cumsum(benutzt) - 1, 0)
    fest = (of == FERN) | ~benutzt[np.where(of == FERN, 0, of)]
    of = np.where(fest, FERN, neu[np.where(fest, 0, of)])
    write(ZIEL, teile, knochen())
    anhaengen(ZIEL, of, [(n, neu[s], p, m) for n, s, p, m in ziele])
    print("%d Ziele, %d Plätze, %.1f MB" % (len(ziele), benutzt.sum(), os.path.getsize(ZIEL) / 1e6))


if __name__ == "__main__":
    main()
