"""Skelett wie in anim.rs: Gelenke aus dem Modell, Arme und Beine aus zwei Knochen, Rumpf und Schultern"""

import json
import math
import os
import struct

import numpy as np

from orte import ROOT
from .drehung import eu, nz

FIG = {
    "held": dict(modell="wanderer", waffe=(-0.18, 1.03), lag=1.0, griff=0.115, schritt=0.25),
    "orun": dict(modell="waechter", waffe=(-0.43, 1.32), lag=1.7, griff=0.45, schritt=0.3225),
}


class Rig:
    def __init__(s, modell):
        p = os.path.join(ROOT, "cache", "art", "models", modell + ".skraw")
        with open(p, "rb") as f:
            f.read(4)
            n = struct.unpack("<I", f.read(4))[0]
            h = json.loads(f.read(n))
        s.b = {}
        L = []
        for b in h["bones"]:
            q = np.array(b["pos"]) + (L[b["parent"]] if b["parent"] >= 0 else 0)
            L.append(q)
            s.b[b["name"]] = q
        B = s.b
        s.la, s.lb = np.linalg.norm(B["arm_r"] - B["fore_r"]), np.linalg.norm(B["fore_r"] - B["hand_r"])
        s.ba, s.bb = np.linalg.norm(B["leg_r"] - B["shin_r"]), np.linalg.norm(B["shin_r"] - B["foot_r"])
        s.ank = B["foot_l"][1]
        s.mid = (B["arm_l"] + B["arm_r"]) / 2


def two_bone(a, t, la, lb, pole):
    d = t - a
    full = la + lb
    raw = max(np.linalg.norm(d), 1e-4)
    soft = full * 0.96
    l = soft + (full - soft) * (1 - math.exp(-(raw - soft) / (full - soft))) if raw > soft else raw
    l = max(l, abs(la - lb) + 1e-3)
    d = d / raw
    x = (la * la - lb * lb + l * l) / (2 * l)
    h = math.sqrt(max(la * la - x * x, 0))
    p = nz(pole - d * (pole @ d))
    return a + d * x + p * h, a + d * l


class Lage:
    """Rumpf und Schultern zu einer Pose"""

    def __init__(s, R, P):
        B = R.b
        s.rh = eu(P["hips_rot"])
        s.hip = B["hips"] + P["hips"]
        rs = s.rh @ eu(P["spine"])
        sp = s.hip + s.rh @ (B["spine"] - B["hips"])
        s.rc = rs @ eu(P["chest"])
        s.sp = sp
        s.ch = sp + rs @ (B["chest"] - B["spine"])
        s.neck = s.ch + s.rc @ (B["neck"] - B["chest"])
        s.head = s.neck + s.rc @ (B["head"] - B["neck"])
        s.rk = s.rc @ eu(np.array(P["head"]))
        s.top = s.head + s.rk @ np.array([0, 0.16, -0.02])
        s.mid = s.ch + s.rc @ (R.mid - B["chest"])
        s.sh = [s.ch + s.rc @ (B[k] - B["chest"]) for k in ("arm_l", "arm_r")]
        s.hp = [s.hip + s.rh @ (B[k] - B["hips"]) for k in ("leg_l", "leg_r")]
