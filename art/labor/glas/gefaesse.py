"""Flaschen, Kolben, Linsen. Die Flüssigkeit reicht ein Stück in die Wand hinein: So liegt zwischen Wein und Glas keine
Luft, und der Strahl nimmt dort das Glas."""

import numpy as np
from formen import bogen, drehen, huelle, schreiben, sparsam
from formen import drehung, bewegt


def _innen(aussen, wand, boden):
    """Innenkurve zur Außenkurve, von oben nach unten"""
    a = np.asarray(aussen)
    d = np.gradient(a, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None].clip(1e-9)
    i = a - np.stack([d[:, 1], -d[:, 0]], 1) * wand
    i[:, 0] = np.maximum(i[:, 0], 0)
    i = i[i[:, 1] > a[:, 1].min() + boden]
    return np.r_[i[::-1], [[0, i[0, 1]]]]


def gefaess(
    name, aussen, wand=0.0028, boden=0.006, fuellung=None, kork=None, stoff="glas_klar", saft="glas_wein", n=64
):
    """aussen: Kurve vom Boden zur Mündung. fuellung: Höhe des Spiegels. kork: (Halbmesser, unten, oben)"""
    a = bogen(aussen)
    innen = _innen(a, wand, boden)
    rand = [(a[-1] + innen[0]) / 2 + [0, wand * 0.45]]
    teile = [drehen(stoff, np.r_[sparsam(a), rand, sparsam(innen)], n)]
    if fuellung:
        k = innen[::-1]
        k = k[(k[:, 1] <= fuellung) | (np.arange(len(k)) < 2)]
        r = np.interp(fuellung, innen[::-1][1:, 1], innen[::-1][1:, 0])
        w = wand * 0.35
        s = k.copy()
        s[:, 1] -= w * (s[:, 1] < k[:, 1].min() + 1e-5)
        s[1:, 0] += w
        # Am Glas zieht sich die Flüssigkeit ein wenig hoch
        s = np.r_[
            s, [[r + w, fuellung + 0.0012], [r - 0.0015, fuellung + 0.0004], [r - 0.005, fuellung], [0, fuellung]]
        ]
        teile.append(drehen(saft, sparsam(s), n))
    if kork:
        r, u, o = kork
        teile.append(drehen("glas_kork", bogen([(0, u, 1), (r * 0.9, u, 1), (r * 1.04, o, 1), (0, o, 1)], 3), 32))
    schreiben(name, teile)


def alle():
    # Weinflasche mit gewölbtem Boden
    gefaess(
        "flasche",
        [(0, 0.012), (0.018, 0.009), (0.031, 0.0015), (0.0365, 0.004), (0.038, 0.012), (0.038, 0.10), (0.0375, 0.175)]
        + [(0.030, 0.205), (0.0165, 0.232), (0.0145, 0.255), (0.0142, 0.292), (0.0172, 0.294), (0.0172, 0.303)]
        + [(0.0150, 0.306)],
        fuellung=0.168,
        kork=(0.0118, 0.285, 0.318),
    )
    # Rundkolben: Kugel mit langem Hals
    k = [(0, 0.0)] + [(0.062 * np.sin(t), 0.062 - 0.062 * np.cos(t)) for t in np.linspace(0.25, 2.72, 12)]
    gefaess("kolben", k + [(0.0185, 0.135), (0.0165, 0.170), (0.0165, 0.198), (0.0205, 0.203)], 0.0018, 0.0025, 0.064)
    # Kegelflasche
    gefaess(
        "kegel",
        [
            (0, 0.0015),
            (0.036, 0.0005),
            (0.0445, 0.004),
            (0.0455, 0.010),
            (0.034, 0.055),
            (0.0205, 0.098),
            (0.0165, 0.112),
        ]
        + [(0.0165, 0.138), (0.0200, 0.142)],
        0.0018,
        0.0025,
        0.050,
    )
    # Kleines Fläschchen, dick und schief geblasen, mit Korken
    gefaess(
        "phiole",
        [
            (0, 0.003),
            (0.016, 0.0005),
            (0.021, 0.004),
            (0.0225, 0.014),
            (0.0215, 0.040),
            (0.0150, 0.054),
            (0.0098, 0.060),
        ]
        + [(0.0095, 0.071), (0.0128, 0.0735), (0.0125, 0.079)],
        0.0026,
        0.005,
        0.036,
        (0.0066, 0.068, 0.089),
        n=48,
    )
    # Kelch
    gefaess(
        "kelch",
        [(0, 0.0), (0.034, 0.0, 1), (0.0345, 0.002), (0.020, 0.006), (0.0058, 0.016), (0.0044, 0.045), (0.0075, 0.058)]
        + [(0.0046, 0.070), (0.012, 0.081), (0.033, 0.101), (0.0405, 0.130), (0.0385, 0.168)],
        0.0016,
        0.083,
        0.132,
    )
    # Einmachglas mit dicker Wand
    gefaess(
        "krug",
        [(0, 0.004), (0.045, 0.001), (0.054, 0.006), (0.056, 0.018), (0.056, 0.115), (0.050, 0.132), (0.046, 0.140)]
        + [(0.046, 0.152), (0.049, 0.156)],
        0.0042,
        0.008,
        0.105,
        (0.0405, 0.146, 0.168),
    )
    # Glaskugel, Linse, Brennglas mit Fassung
    t = np.linspace(-np.pi / 2, np.pi / 2, 49)
    schreiben("kugel", [drehen("glas_kristallglas", np.stack([0.06 * np.cos(t), 0.06 + 0.06 * np.sin(t)], 1), 96)])
    r, R = 0.05, 0.085
    h = np.sqrt(R * R - r * r)
    w = np.linspace(0, np.arcsin(r / R), 15)
    u = np.stack([R * np.sin(w), h - R * np.cos(w)], 1)
    o = np.stack([u[::-1, 0], -u[::-1, 1]], 1)
    linse = drehen("glas_kristallglas", np.r_[u, [[r + 0.0004, 0]], o], 96)
    q = np.linspace(0, 2 * np.pi, 17)
    ring = drehen("glas_messing", np.stack([r + 0.0022 - 0.0032 * np.cos(q), -0.0038 * np.sin(q)], 1)[::-1], 96)
    griff = bogen(
        [(0, 0), (0.0045, 0.001), (0.0052, 0.02), (0.0036, 0.04), (0.0062, 0.075), (0.0055, 0.105), (0, 0.112)]
    )
    stiel = bewegt(drehen("glas_messing", griff, 24), (0, 0, r + 0.003), drehung(x=90))
    schreiben("lupe", [linse, ring, stiel])


def steine():
    """Brillant, Smaragdschliff und Tropfen. Alle flach geschliffen"""

    # Brillant: Tafel, Krone, Rundiste, Pavillon
    def ring(r, y, n, a0=0.0):
        a = a0 + np.arange(n) * 2 * np.pi / n
        return np.stack([r * np.cos(a), np.full(n, y), r * np.sin(a)], 1)

    p = np.pi
    brillant = np.r_[
        ring(0.53, 0.60, 8),
        ring(0.77, 0.535, 8, p / 8),
        ring(1.0, 0.435, 16),
        ring(1.0, 0.405, 16),
        ring(0.50, 0.185, 8, p / 8),
        [[0, 0.0, 0]],
    ]
    schreiben("brillant", [huelle("glas_diamant", brillant * 0.03)])
    s = []
    for x, z, y in (
        (0.62, 0.40, 0.42),
        (0.82, 0.58, 0.34),
        (0.95, 0.70, 0.22),
        (0.95, 0.70, 0.18),
        (0.7, 0.46, 0.08),
        (0.42, 0.18, 0),
    ):
        c = 0.26 * z
        s += [(a * (x - c * (1 - k)), y, b * (z - c * k)) for a in (-1, 1) for b in (-1, 1) for k in (0, 1)]
    schreiben("smaragd", [huelle("glas_smaragd", np.array(s) * 0.034)])
    s = [(0, 1.45, 0), (0, -0.42, 0)]
    for y, r in ((0.98, 0.34), (0.45, 0.74), (0.05, 0.92), (-0.12, 0.90), (-0.30, 0.55)):
        s += [tuple(q) for q in ring(r, y, 12, y * 3.1)]
    schreiben("tropfen", [huelle("glas_rubin", np.array(s) * 0.026)])
