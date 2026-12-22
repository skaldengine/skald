"""Nachfedern nach Einschlägen und das langsame Zittern eines lebenden Körpers"""

import numpy as np


def nachfedern(l):
    out = l.out
    for ts, k in l.stoss:
        q = np.maximum(l.t - ts, 0)
        w = k * np.exp(-q * 8.5) * np.sin(q * 2 * np.pi * 3.4) * (l.t > ts)
        out["hips"][:, 1] -= 0.035 * w
        out["spine"][:, 1] -= 4.5 * w
        out["head"][:, 1] += 5 * w
        out["hand_r"][:, 1] += 0.030 * w
        out["hand_l"][:, 1] += 0.030 * w


def zittern(l):
    """am Anfang und Ende null"""
    t = l.t
    rand = np.clip(t / 0.15, 0, 1) * np.clip((l.L - t) / 0.15, 0, 1) if l.L > 0 and not l.loop else np.zeros(l.N)
    le = l.c.get("leben", 1.0) * rand
    sd = sum(map(ord, l.name))
    staerke = (
        ("hips", 0.0035),
        ("hips_rot", 0.55),
        ("spine", 0.5),
        ("chest", 0.6),
        ("head", 0.9),
        ("hand_r", 0.004),
        ("hand_l", 0.005),
    )
    for i, (f, a) in enumerate(staerke):
        for j in range(3):
            schnell = np.sin(t * (7.3 + 1.1 * j + 0.6 * i) + sd * 2 + i + j) * 0.4
            langsam = np.sin(t * (3.1 + 0.9 * j + 0.37 * i) + sd + i * 1.7 + j * 2.3) * 0.6
            l.out[f][:, j] += a * le * (langsam + schnell)
