"""Eine Bewegung in Arbeit: liest die Schlüssel und legt glatte Kurven hindurch"""

import numpy as np

from .felder import LAG, NEUTRAL, V4
from .gestell import FIG, Rig
from .kurven import kugel, pchip
from .posen import erste, posen_von

HZ = 60


class Lauf:
    """K Schlüssel (Zeit, Pose), T ihre Zeiten, vv ihr Tempo, t alle Bilder, out Werte je Bild"""

    def __init__(s, fig, name, c, posen, clips):
        s.o = FIG[fig]
        s.R = s.o.setdefault("rig", Rig(s.o["modell"]))
        s.c = c
        s.name = name
        s.schluessel(f"{fig}/{name}", posen, clips)
        s.L = s.T[-1]
        if (np.diff(s.T) <= 0).any():
            raise SystemExit(f"{fig}/{name}: Zeiten steigen nicht")
        n = max(int(round(s.L * HZ)), 1)
        s.t = np.linspace(0, s.L, n + 1) if s.L > 0 and len(s.K) > 1 else np.zeros(1)
        s.N = len(s.t)
        s.lag = c.get("lag", s.o["lag"])
        s.loop = c.get("loop", False)
        s.frei = c.get("frei")
        if s.loop:  # Schleife: Schlüssel davor und danach anhängen
            s.TT = np.concatenate([s.T[:-1] - s.L, s.T, s.T[1:] + s.L])
            s.VV = np.concatenate([s.vv[:-1], s.vv, s.vv[1:]])
        s.out = {f: s.kurve(f) for f in NEUTRAL if f not in V4}

    def schluessel(s, wo, posen, clips):
        """jeder Schlüssel als ganze Pose; gegeben: welche Werte er selbst nennt"""
        b = s.c.get("base")
        if b is None:
            cur = dict(NEUTRAL)
        else:
            cur = posen_von(posen, b) if b in posen else erste(b, posen, clips)
        s.K, vv, s.stoss, s.gegeben = [], [], [], []
        for k in s.c["key"]:
            k = dict(k)
            voll = "p" in k
            bad = set(k) - set(NEUTRAL) - {"t", "p", "v", "stoss"}
            if bad:
                raise SystemExit(f"{wo}: unbekannt {bad}")
            if voll:
                ort = {f: cur[f] for f in ("move", "yaw", "hoch")}
                cur = {**posen_von(posen, k.pop("p")), **ort}
            vv.append(k.pop("v", 1.0))
            st = k.pop("stoss", 0)
            t = k.pop("t")
            if st:
                s.stoss.append((t, st))
            s.gegeben.append(set(NEUTRAL) if voll else set(k))
            cur = {**cur, **k}
            s.K.append((t, cur))
        s.T = np.array([t for t, _ in s.K], float)
        s.vv = np.array(vv, float)

    def ex(s, f):
        """ein Wert an allen Schlüsseln"""
        return np.array([np.atleast_1d(np.asarray(q[f], float)) for _, q in s.K])

    def zeit(s, f):
        """Ablesezeit samt Vorlauf oder Nachlauf; an den Enden einer einmaligen Bewegung ohne"""
        d = LAG.get(f, 0) * s.lag
        if s.loop:
            return s.t - d
        e = np.clip((s.L - s.t) / 0.12, 0, 1) * np.clip(s.t / 0.08, 0, 1)
        return np.clip(s.t - d * e, 0, s.L)

    def kurve(s, f):
        """glatter Verlauf eines Werts über alle Bilder"""
        T, Y, vv = s.T, s.ex(f), s.vv
        if s.loop:
            T, vv = s.TT, s.VV
            vor, nach = Y[:-1], Y[1:]
            if f in ("move", "yaw"):  # Weg und Drehung laufen weiter
                vor, nach = vor - Y[-1] + Y[0], nach + Y[-1] - Y[0]
            Y = np.concatenate([vor, Y, nach])
        z = s.zeit(f)
        if f in ("hand_l", "hand_r"):
            r = np.linalg.norm(Y, axis=1)
            return kugel(T, Y, vv, z) * pchip(T, r[:, None], vv, z)
        if f in ("blade", "blade_l"):
            return kugel(T, Y, vv, z)
        return pchip(T, Y, vv, z, 0 if f in ("move", "hoch", "two", "zwei") else 0.18)
