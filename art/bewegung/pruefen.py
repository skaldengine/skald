"""Auffälligkeiten beim Backen: zu kurze Glieder und Klinge im eigenen Körper"""

import numpy as np

from .felder import V4


def pose_pruefen(l, P, g, hand):
    """Meldungen zu einer Pose"""
    R, bl = l.R, P["blade"]
    out = []
    r = np.linalg.norm(hand - g.sh[1]) / (R.la + R.lb)
    li = np.linalg.norm(g.mid + P["hand_l"] - g.sh[0]) / (R.la + R.lb)
    if r > 1.03:
        out.append("Arm rechts zu kurz %.2f" % r)
    if li > 1.04 and P["two"][0] < 0.5:
        out.append("Arm links zu kurz %.2f" % li)
    for k, f in enumerate(V4):
        q = np.linalg.norm(g.hp[k] - P["zeig"][f][:3] - [0, R.ank, 0]) / (R.ba + R.bb)
        if q > 1.10 and not l.frei:
            out.append("Bein %s zu kurz %.2f" % ("lr"[k], q))
    a0, a1 = hand + bl * 0.12, hand + bl * l.o["waffe"][1]
    for nam, p0, p1, rr in (("Rumpf", g.hip, g.ch, 0.13), ("Kopf", g.head, g.top, 0.09)):
        s = np.linspace(0, 1, 9)[:, None]
        X = a0 + (a1 - a0) * s
        Y = p0 + (p1 - p0) * s
        dd = np.linalg.norm(X[:, None] - Y[None], axis=2).min()
        if dd < rr:
            out.append("Klinge im %s %.2f" % (nam, dd))
    return out


def zusammenfassen(name, funde):
    """funde (Zeit, Meldung): je Art eine Zeile mit Zeitraum und mittlerem Wert"""
    grp = {}
    for a, m in funde:
        grp.setdefault(m.rsplit(" ", 1)[0], []).append((a, m))
    return [
        f"{name}: {v[0][0]:.2f}–{v[-1][0]:.2f} s {k} (bis {v[len(v) // 2][1].rsplit(' ', 1)[1]})"
        for k, v in grp.items()
    ]
