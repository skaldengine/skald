"""Reitzeug als Abstandsfunktion: Sattel, Decke, Steigbügel, Zaum."""

import numpy as np
import sdf as S
from grund import V, spiegel
from pferd_form import KOPF, KR, koerper, kopf, kiefer


def sattel(P):
    """Leder: Sitzfläche mit Zwiesel und Efter, Blätter, Gurt"""
    p = spiegel(P)
    x, y, z = p.T
    U, haut = S.smin, koerper(P)
    sitz = S.ell(p, (0, 1.474, 0.030), (0.150, 0.052, 0.265))
    sitz = U(sitz, S.ell(p, (0, 1.535, 0.245), (0.155, 0.046, 0.042), S.rot("x", 24)), 0.05)
    sitz = U(sitz, S.ell(p, (0, 1.545, -0.185), (0.055, 0.055, 0.050), S.rot("x", -20)), 0.06)
    sitz = S.smax(sitz, 0.016 - haut, 0.006)
    # Blatt: vorne vorgezogen, wo das Knie liegt
    blatt = np.maximum(
        np.abs(z + 0.030 - 0.10 * S.st(1.42, 1.15, y)) - 0.165 - 0.03 * S.st(1.05, 1.2, y),
        np.maximum(1.045 - y, y - 1.50),
    )
    blatt = S.smax(np.abs(haut - 0.027) - 0.0055, blatt, 0.012)
    blatt = U(
        blatt, S.smax(S.ell(p, (0.285, 1.25, -0.175), (0.026, 0.12, 0.028), S.rot("x", 14)), 0.02 - haut, 0.004), 0.012
    )
    gurt = S.smax(np.abs(haut - 0.007) - 0.0045, np.maximum(np.abs(z + 0.105) - 0.042, y - 1.20), 0.004)
    b = V(0.300, 1.36, -0.060)
    e = V(0.352, 0.835, -0.075)
    q, h = S.seg(p, b, e)
    m = b + (e - b) * h[:, None]
    riemen = np.maximum(np.abs(x - m[:, 0]) - 0.0035, np.abs(z - m[:, 2]) - 0.014)
    riemen = np.maximum(riemen, np.maximum(y - 1.36, 0.83 - y))
    return np.minimum.reduce([U(sitz, blatt, 0.012), gurt, riemen])


def decke(P):
    p = spiegel(P)
    y, z = p[:, 1], p[:, 2]
    rand = S.box(np.stack([0 * y, y, z], 1), (0, 1.33, 0.045), (1, 0.300, 0.325), 0.07)
    return S.smax(np.abs(koerper(P) - 0.0115) - 0.0055, rand, 0.006)


def eisen(P):
    """Steigbügel und Gebissringe"""
    p = spiegel(P)
    c = V(0.352, 0.775, -0.075)
    q = p - c
    ring = (
        np.sqrt((np.sqrt((q[:, 0] / 0.95) ** 2 + (q[:, 1] / 1.05) ** 2) - 0.056) ** 2 + (q[:, 2] * 0.75) ** 2) - 0.0055
    )
    tritt = S.box(p, c - V(0, 0.050, 0), (0.050, 0.006, 0.020), 0.004)
    k = (p - KOPF) @ KR
    g = k - V(0.066, -0.066, 0.455)
    gebiss = np.sqrt((np.sqrt(g[:, 1] ** 2 + g[:, 2] ** 2) - 0.030) ** 2 + g[:, 0] ** 2) - 0.0038
    return np.minimum.reduce([S.smin(ring, tritt, 0.006), gebiss])


def zaum(P):
    """Riemen am Kopf: Genickstück, Backenstücke, Stirn- und Nasenriemen, Kehlriemen"""
    p = spiegel((P - KOPF) @ KR)
    x, y, z = p.T
    haut = np.minimum(kopf(P), kiefer(P))
    band = lambda d, b=0.009: np.abs(d) - b
    # Ebenen durch den Kopf, je mit Grenzen
    nase = np.maximum(band(z - 0.325 + 0.25 * (y + 0.02)), -0.5 - y)
    stirn = np.maximum(band(z - 0.085 - 0.15 * y), 0.0 - y)
    backe = np.maximum(band(y + 0.010 + 0.155 * (z - 0.05)), np.maximum(0.05 - z, z - 0.440))
    genick = np.maximum(band(z - 0.052 + 0.10 * y, 0.012), -0.02 - y)
    kehle = np.maximum(band(z - 0.060 - 0.20 * (0.03 - y)), y - 0.0)
    alle = np.minimum.reduce([nase, stirn, np.maximum(backe, 0.02 - x), genick, kehle])
    return S.smax(np.abs(haut - 0.0032) - 0.0030, alle, 0.002)
