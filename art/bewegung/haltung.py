"""Macht aus den Kurven haltbare Posen: Hüfte tief genug, Arme lang genug, Klinge über dem Boden, zweite Hand am
Schaft"""

import math

import numpy as np

from .drehung import nz, ry, slerp
from .felder import V4
from .gestell import Lage


def koerper_drehen(l):
    """yaw und hoch auf Hüfte, Hände und Klingen übertragen"""
    out = l.out
    for i in range(l.N):
        a = out["yaw"][i, 0]
        if a:
            r = ry(a)
            for f in ("hips", "hand_l", "hand_r", "blade", "blade_l"):
                out[f][i] = r @ out[f][i]
            out["hips_rot"][i, 0] += a
        out["hips"][i, 1] += out["hoch"][i, 0]


def huefte_senken(R, P, g):
    """bis beide Beine reichen"""
    tief = 0
    for k, f in enumerate(V4):
        F = P["zeig"][f]
        an = np.array([F[0], F[1] + R.ank, F[2]])
        d = g.hp[k] - an
        hz = math.hypot(d[0], d[2])
        mx = (R.ba + R.bb) * 0.985
        hm = math.sqrt(max(mx * mx - min(hz, mx * 0.9) ** 2, 0))
        tief = max(tief, d[1] - hm)
    if tief > 0:
        P["hips"][1] -= min(tief, 0.16)
        return Lage(R, P)
    return g


def haende_begrenzen(R, P, g):
    """Hände höchstens so weit, wie der Arm reicht"""
    for k, f in enumerate(("hand_l", "hand_r")):
        v = g.mid + P[f] - g.sh[k]
        l = np.linalg.norm(v)
        mx = (R.la + R.lb) * 0.985
        so = mx * 0.93
        if l > so:
            P[f] = g.sh[k] + v / l * (so + (mx - so) * (1 - math.exp(-(l - so) / (mx - so)))) - g.mid


def klinge_heben(bl, hand, waffe):
    """Klinge nicht in den Boden, Spitze wie Fuß des Schafts"""
    w0, w1 = waffe
    for ende in (w1, w0):
        y = hand[1] + bl[1] * ende
        if y < 0.012 and abs(ende) > 0.2:
            s = np.clip((0.012 - hand[1]) / ende, -1, 1)
            q = np.array([bl[0], 0, bl[2]])
            q = nz(q) if np.linalg.norm(q) > 1e-3 else np.array([0, 0, -1.0])
            bl = q * math.sqrt(1 - s * s) + np.array([0, s, 0])
    return bl


class ZweiteHand:
    """Die linke Hand gleitet am Schaft dorthin, wo der Arm hinreicht, und löst sich, wenn sie nicht mehr hinkommt"""

    def __init__(s, griff):
        s.griff = griff
        s.los = None  # wie fest sie im Bild davor lag
        s.rutsch = None  # Abstand von der rechten Hand

    def stelle(s, R, g, hand, bl):
        """bester Abstand am Schaft und wie weit der Arm dafür gestreckt ist"""
        best = None
        for a in np.linspace(0.16, 0.62, 24):
            q = np.linalg.norm(hand - bl * a - g.sh[0]) / (R.la + R.lb)
            ko = (
                (max(q - 0.93, 0) * 30) ** 2
                + (max(0.35 - q, 0) * 12) ** 2
                + ((a - s.griff) * 3) ** 2
                + (0 if s.rutsch is None else ((a - s.rutsch) * 14) ** 2)
            )
            if best is None or ko < best[0]:
                best = (ko, a, q)
        return best[1:]

    def fasse(s, R, P, g, hand, bl):
        z = P["zwei"][0]
        vorher = s.los
        if vorher is None:
            s.los = 1.0
        if z <= 0.001:
            return
        a, q = s.stelle(R, g, hand, bl)
        los = float(np.clip((1.12 - q) / 0.14, 0, 1))
        s.los = los if vorher is None else vorher + np.clip(los - vorher, -0.12, 0.12)
        z = z * s.los
        s.rutsch = a if s.rutsch is None else s.rutsch + (a - s.rutsch) * 0.35
        h = hand - bl * s.rutsch
        P["hand_l"] = P["hand_l"] + (h - g.mid - P["hand_l"]) * z
        P["blade_l"] = slerp(P["blade_l"], bl, z)
        P["grip"][0] += (1 - P["grip"][0]) * z
