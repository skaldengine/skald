"""Körper des Mönchs unter der Kutte, nur als Hindernis für den Stoff. Engine-Koordinaten in Metern, vorn ist −z.
Die Hände stecken vor dem Bauch in den Ärmeln."""

import numpy as np

# Vom Kopf in Zentimetern (kopf.py) auf den Körper
HOEHE = 1.609


def aus_kopf(p):
    p = np.asarray(p, float)
    return np.stack([-p[..., 0], p[..., 1], -p[..., 2]], -1) * 0.01 + [0, HOEHE, 0.01]


KNOCHEN = [("hips", None, (0, 0.96, 0)), ("spine", "hips", (0, 1.08, 0.01)), ("chest", "spine", (0, 1.24, 0.02))]
KNOCHEN += [("neck", "chest", (0, 1.485, 0.02)), ("head", "neck", (0, 1.59, 0.012))]
for n, m in (("l", -1), ("r", 1)):
    KNOCHEN += [
        ("clav_" + n, "chest", (0.03 * m, 1.43, 0.015)),
        ("arm_" + n, "clav_" + n, (0.178 * m, 1.425, 0.02)),
        ("fore_" + n, "arm_" + n, (0.235 * m, 1.165, 0.03)),
        ("hand_" + n, "fore_" + n, (0.075 * m, 1.085, -0.175)),
        ("fingers_" + n, "hand_" + n, (0.01 * m, 1.08, -0.20)),
        ("leg_" + n, "hips", (0.095 * m, 0.93, 0)),
        ("shin_" + n, "leg_" + n, (0.10 * m, 0.50, -0.005)),
        ("foot_" + n, "shin_" + n, (0.105 * m, 0.085, 0.02)),
        ("toe_" + n, "foot_" + n, (0.11 * m, 0.03, -0.12)),
    ]
ORT = {n: np.array(p, float) for n, _, p in KNOCHEN}


def kapsel(P, a, b, ra, rb):
    a, b = np.asarray(a, float), np.asarray(b, float)
    ab = b - a
    t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)
    return np.linalg.norm(P - a - t[..., None] * ab, axis=-1) - (ra + (rb - ra) * t)


def weich_min(a, b, k):
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b * (1 - h) + a * h - k * h * (1 - h)


def koerper(P):
    """Abstand zur Haut"""
    F = np.array([1, 1, 1.35])  # Rumpf flacher als breit
    d = kapsel(P * F, (0, 0.98, 0), (0, 1.30, 0.01), 0.155, 0.165)
    d = weich_min(d, kapsel(P * F, (0, 1.30, 0.015), (0, 1.385, 0.03), 0.16, 0.115), 0.05)
    for m in (-1, 1):
        d = weich_min(d, kapsel(P, (0, 1.44, 0.02), (0.165 * m, 1.42, 0.02), 0.058, 0.062), 0.05)
        d = weich_min(d, kapsel(P, ORT["arm_r"] * [m, 1, 1], ORT["fore_r"] * [m, 1, 1], 0.058, 0.048), 0.03)
        d = weich_min(d, kapsel(P, ORT["fore_r"] * [m, 1, 1], (0.0, 1.082, -0.195), 0.052, 0.056), 0.02)
        d = weich_min(d, kapsel(P, (0.095 * m, 0.95, 0), (0.105 * m, 0.08, 0.0), 0.085, 0.05), 0.03)
    return weich_min(d, kapsel(P, (0, 1.42, 0.025), (0, 1.60, 0.0), 0.064, 0.060), 0.035)
