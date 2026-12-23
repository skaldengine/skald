"""Pferd: Skelett und Körper als Abstandsfunktion. Widerrist 1,58 m, Blick nach −z."""

import numpy as np
import sdf as S
from grund import F, Skelett, V, leib, spiegel

# Kopf: eigene Achsen (x, Stirnseite, zum Maul) um das Genick
KOPF = V(0, 1.905, -0.985)
VOR = V(0, -0.80, -0.60) / np.linalg.norm(V(0, -0.80, -0.60))
HOCH = np.cross(VOR, V(-1, 0, 0))
KR = np.stack([V(1, 0, 0), HOCH, VOR], 1)
AUGE, AUGE_R = V(0.0755, 0.022, 0.190), 0.0235
SCHWEIF = [(0, 1.44, 0.845), (0, 1.36, 0.945), (0, 1.22, 0.995), (0, 1.06, 1.01), (0, 0.88, 1.01), (0, 0.70, 1.0), (0, 0.52, 0.99)]
# Kamm: dort wächst die Mähne, vom Widerrist zum Genick
KAMM = [(0, 1.545, -0.36), (0, 1.60, -0.50), (0, 1.695, -0.64), (0, 1.80, -0.775), (0, 1.895, -0.89), (0, 1.955, -0.97)]


def am_kopf(q):
    return tuple(float(x) for x in KOPF + KR @ np.array(q, F))


def skelett():
    s = Skelett()
    n, p = s.neu, s.paar
    n("root", None, (0, 0, 0))
    n("pelvis", "root", (0, 1.38, 0.56))
    n("loin", "pelvis", (0, 1.38, 0.30))
    n("back", "loin", (0, 1.36, 0.08))
    n("ribs", "back", (0, 1.34, -0.12))
    n("withers", "ribs", (0, 1.34, -0.30))
    n("neck_0", "withers", (0, 1.32, -0.50))
    n("neck_1", "neck_0", (0, 1.47, -0.65))
    n("neck_2", "neck_1", (0, 1.63, -0.78))
    n("neck_3", "neck_2", (0, 1.79, -0.90))
    n("head", "neck_3", am_kopf((0, -0.01, 0.0)))
    n("jaw", "head", am_kopf((0, -0.055, 0.12)))
    p("ear", "head", am_kopf((0.045, 0.055, 0.015)))
    p("scapula", "withers", (0.11, 1.46, -0.26))
    p("humerus", "scapula*", (0.165, 1.06, -0.585))
    p("radius", "humerus*", (0.168, 0.905, -0.335))
    p("cannon", "radius*", (0.150, 0.475, -0.360))
    p("hoof", "cannon*", (0.150, 0.150, -0.368))
    p("femur", "pelvis", (0.130, 1.22, 0.53))
    p("tibia", "femur*", (0.185, 0.93, 0.37))
    p("cannonh", "tibia*", (0.150, 0.575, 0.705))
    p("hoofh", "cannonh*", (0.150, 0.158, 0.650))
    for k, o in enumerate(SCHWEIF):
        n(f"tail_{k}", f"tail_{k-1}" if k else "pelvis", o)
    # Mähne: fünf Ketten auf der rechten Seite, dazu der Schopf
    for i, hals in enumerate(("neck_0", "neck_1", "neck_1", "neck_2", "neck_3")):
        a, b = V(*KAMM[i]), V(*KAMM[i + 1])
        for k, (x, y, z) in enumerate(((0.035, -0.015, 0.0), (0.105, -0.11, 0.015), (0.135, -0.24, 0.03))):
            n(f"mane{i}_{k}", f"mane{i}_{k-1}" if k else hals, (a + b) / 2 + V(x, y, z))
    for k, q in enumerate(((0.0, 0.085, 0.045), (0.004, 0.080, 0.120), (0.006, 0.070, 0.200))):
        n(f"forelock_{k}", f"forelock_{k-1}" if k else "head", am_kopf(q))
    p("rein", "withers", (0.085, 1.66, -0.38))
    hinten = (0, -0.18, 1)
    g, g2, w = s.glied, s.glied2, s.wo
    g("pelvis", (0, 1.24, 0.76), (0, 1.24, 0.48), 0.20, 0.23, (0, -0.55, 1), 1.3)
    g("loin", (0, 1.22, 0.42), (0, 1.20, 0.20), 0.24, 0.26, hinten, 1.3)
    g("back", (0, 1.16, 0.17), (0, 1.14, -0.02), 0.27, 0.28, hinten, 1.3)
    g("ribs", (0, 1.13, -0.06), (0, 1.13, -0.20), 0.28, 0.27, hinten, 1.3)
    g("withers", (0, 1.16, -0.26), (0, 1.18, -0.46), 0.26, 0.22, (0, -0.5, 1), 1.3)
    g("neck_0", (0, 1.30, -0.50), (0, 1.40, -0.62), 0.20, 0.17, (0, -0.9, 0.6), 1.2)
    g("neck_1", (0, 1.44, -0.65), (0, 1.56, -0.76), 0.155, 0.135, (0, -0.9, 0.7), 1.2)
    g("neck_2", (0, 1.60, -0.78), (0, 1.72, -0.87), 0.125, 0.11, (0, -0.9, 0.7), 1.2)
    g("neck_3", (0, 1.76, -0.90), (0, 1.86, -0.96), 0.10, 0.09, (0, -0.9, 0.7), 1.1)
    g("head", am_kopf((0, 0.0, 0.03)), am_kopf((0, -0.01, 0.56)), 0.10, 0.05, VOR)
    g("jaw", am_kopf((0, -0.12, 0.16)), am_kopf((0, -0.085, 0.55)), 0.04, 0.025, VOR)
    g2("ear", am_kopf((0.048, 0.080, 0.000)), am_kopf((0.066, 0.170, -0.080)), 0.030, 0.012)
    g2("scapula", (0.13, 1.42, -0.30), (0.175, 1.14, -0.50), 0.05, 0.10, (0, -0.9, 0.35))
    g2("humerus", (0.17, 1.05, -0.56), (0.185, 0.94, -0.38), 0.10, 0.09, (0, -1, 0.3))
    g2("radius", w("radius_r"), w("cannon_r"), 0.075, 0.042)
    g2("cannon", w("cannon_r"), w("hoof_r"), 0.034, 0.032)
    g2("hoof", (0.150, 0.125, -0.38), (0.150, 0.02, -0.44), 0.034, 0.055, None, 0.9)
    g2("femur", (0.14, 1.20, 0.56), (0.185, 0.97, 0.42), 0.17, 0.12, (0, -1, 0.35))
    g2("tibia", w("tibia_r"), w("cannonh_r"), 0.095, 0.045)
    g2("cannonh", w("cannonh_r"), w("hoofh_r"), 0.038, 0.034)
    g2("hoofh", (0.150, 0.135, 0.635), (0.150, 0.02, 0.575), 0.034, 0.055, None, 0.9)
    for k in range(6):
        g(f"tail_{k}", SCHWEIF[k], SCHWEIF[k + 1], 0.03 - 0.004 * k, 0.026 - 0.004 * k)
    return s


LEIB = [
    (0.900, 1.300, 1.130, 0.070),
    (0.830, 1.425, 1.020, 0.165),
    (0.680, 1.510, 0.985, 0.240),
    (0.520, 1.548, 0.955, 0.262),
    (0.360, 1.530, 0.930, 0.262),
    (0.200, 1.482, 0.875, 0.282),
    (0.030, 1.454, 0.815, 0.296),
    (-0.130, 1.470, 0.785, 0.284),
    (-0.280, 1.540, 0.800, 0.236),
    (-0.420, 1.520, 0.830, 0.226),
    (-0.550, 1.420, 0.890, 0.212),
    (-0.660, 1.290, 0.970, 0.172),
    (-0.730, 1.170, 1.040, 0.080),
]


def fessel(p, x, z, vorn):
    """Fesselkopf, Fessel, Huf. z = Mitte des Röhrbeins unten"""
    U = S.smin
    d = S.ell(p, (x, 0.150, z - 0.002), (0.039, 0.044, 0.044))
    d = U(d, S.ell(p, (x, 0.140, z + 0.030), (0.020, 0.028, 0.020)), 0.018)
    return U(d, S.limb(p, (x, 0.140, z - 0.006), (x, 0.074, z - 0.052), [(0, 0.035), (0.6, 0.032), (1, 0.040)]), 0.020)


def huf(p, x, z):
    """Hornschuh: vorne schräg, unten breiter, Strahl angedeutet"""
    y = p[:, 1]
    t = (y / 0.088).clip(-0.2, 1.1)
    c = V(x, 0, z - 0.066) + np.stack([0 * t, 0 * t, t * 0.030], 1)
    q = p - c
    bx, bz = 0.064 - 0.017 * t, 0.071 - 0.021 * t
    hinten = np.maximum(q[:, 2] / 0.071, 0)
    d = (np.sqrt((q[:, 0] / bx) ** 2 + (q[:, 2] / bz) ** 2) - 1) * 0.050 + 0.010 * hinten**2
    kranz = 0.0035 * np.exp(-(((y - 0.083) / 0.006) ** 2))
    ringe = 0.0006 * np.sin(y * 900) * (y < 0.076)
    d = S.smax(d - kranz + ringe, np.maximum(-y, y - 0.092), 0.005)
    return d


def beine(p):
    U = S.smin
    # Vorne: Oberarm, Ellbogen, Unterarm mit Strecker und Beuger, Karpus, Röhre mit Sehnen
    d = S.limb(p, (0.160, 1.05, -0.565), (0.178, 0.93, -0.36), [(0, 0.098), (0.5, 0.100), (1, 0.080)])
    d = U(d, S.ell(p, (0.160, 0.985, -0.295), (0.055, 0.105, 0.075), S.rot("x", 18)), 0.06)
    v = S.limb(p, (0.172, 0.90, -0.350), (0.151, 0.49, -0.362), [(0, 0.088), (0.25, 0.084), (0.65, 0.054), (1, 0.042)])
    v = U(v, S.ell(p, (0.180, 0.80, -0.385), (0.040, 0.13, 0.040), S.rot("x", 4)), 0.03)
    v = U(v, S.ell(p, (0.150, 0.915, -0.285), (0.024, 0.045, 0.028)), 0.03)
    v = U(v, S.ell(p, (0.150, 0.478, -0.366), (0.045, 0.060, 0.046)), 0.03)
    v = U(v, S.ell(p, (0.150, 0.490, -0.325), (0.022, 0.032, 0.020)), 0.015)
    r = S.limb(p, (0.150, 0.47, -0.362), (0.150, 0.150, -0.368), [(0, 0.033), (0.2, 0.0275), (0.8, 0.027), (1, 0.032)])
    r = U(r, S.limb(p, (0.150, 0.45, -0.330), (0.150, 0.165, -0.336), [(0, 0.016), (0.5, 0.014), (1, 0.017)]), 0.012)
    v = U(v, r, 0.022)
    v = U(v, fessel(p, 0.150, -0.368, True), 0.014)
    d = U(d, v, 0.055)
    # Hinten: Oberschenkel, Knie, Hose, Unterschenkel, Achillessehne, Sprunggelenk, Röhre
    k = S.limb(p, (0.120, 1.24, 0.55), (0.178, 0.95, 0.42), [(0, 0.165), (0.5, 0.145), (1, 0.105)], ((1, 0, 0), 0.85))
    k = U(k, S.limb(p, (0.110, 1.26, 0.76), (0.150, 0.88, 0.60), [(0, 0.105), (0.5, 0.092), (1, 0.052)], ((1, 0, 0), 0.9)), 0.08)
    k = U(k, S.ell(p, (0.182, 0.945, 0.345), (0.050, 0.070, 0.055)), 0.06)
    w = S.limb(p, (0.178, 0.94, 0.40), (0.150, 0.60, 0.690), [(0, 0.104), (0.3, 0.094), (0.7, 0.056), (1, 0.042)])
    w = U(w, S.limb(p, (0.152, 0.80, 0.59), (0.150, 0.60, 0.735), [(0, 0.042), (0.6, 0.026), (1, 0.024)], ((1, 0, 0), 0.5)), 0.03)
    w = U(w, S.limb(p, (0.150, 0.84, 0.62), (0.150, 0.655, 0.760), [(0, 0.030), (1, 0.016)]), 0.035)
    w = U(w, S.ell(p, (0.150, 0.575, 0.705), (0.042, 0.068, 0.056), S.rot("x", 18)), 0.03)
    w = U(w, S.ell(p, (0.150, 0.640, 0.762), (0.019, 0.034, 0.022)), 0.022)
    r = S.limb(p, (0.150, 0.55, 0.705), (0.150, 0.158, 0.650), [(0, 0.036), (0.2, 0.030), (0.8, 0.029), (1, 0.034)])
    r = U(r, S.limb(p, (0.150, 0.54, 0.742), (0.150, 0.175, 0.682), [(0, 0.017), (0.5, 0.015), (1, 0.017)]), 0.013)
    w = U(w, r, 0.022)
    w = U(w, fessel(p, 0.150, 0.650, False), 0.014)
    return d, U(k, w, 0.05)


def koerper(P):
    p = spiegel(P)
    U = S.smin
    d = leib(p, LEIB, 2.1)
    # Hals: Kamm, Mitte, Luftröhre
    h = S.limb(p, (0, 1.42, -0.40), (0, 1.862, -0.925), [(0, 0.112), (0.5, 0.084), (1, 0.074)], ((1, 0, 0), 0.8))
    h = U(h, S.limb(p, (0, 1.26, -0.50), (0, 1.775, -0.945), [(0, 0.165), (0.5, 0.122), (1, 0.090)], ((1, 0, 0), 0.86)), 0.09)
    h = U(h, S.limb(p, (0, 1.13, -0.605), (0, 1.680, -0.965), [(0, 0.132), (0.45, 0.092), (1, 0.072)], ((1, 0, 0), 0.9)), 0.07)
    # Kopf-Arm-Muskel über der Drosselrinne
    h = U(h, S.limb(p, (0.110, 1.16, -0.60), (0.058, 1.74, -0.945), [(0, 0.058), (0.5, 0.043), (1, 0.036)]), 0.045)
    d = U(d, h, 0.10)
    d = U(d, S.ell(p, (0.150, 1.27, -0.415), (0.070, 0.245, 0.110), S.rot("x", 38)), 0.07)
    d = U(d, S.ell(p, (0.178, 1.045, -0.40), (0.065, 0.135, 0.150), S.rot("x", -30)), 0.07)
    d = U(d, S.ell(p, (0.078, 1.055, -0.640), (0.080, 0.125, 0.080)), 0.06)
    d = U(d, S.ell(p, (0.125, 1.385, 0.545), (0.135, 0.140, 0.230), S.rot("x", 8)), 0.09)
    v, hi = beine(p)
    d = U(U(d, v, 0.07), hi, 0.085)
    # Furchen: hinter der Schulter, zwischen den Hosen, Flanke
    d = d + 0.010 * np.exp(-((S.seg(p, (0.24, 1.36, -0.22), (0.25, 1.00, -0.27))[0] / 0.05) ** 2))
    d = d + 0.014 * np.exp(-((S.seg(p, (0.26, 1.36, 0.33), (0.25, 1.16, 0.29))[0] / 0.07) ** 2))
    d = d + 0.007 * np.exp(-((S.seg(p, (0.21, 1.22, 0.70), (0.19, 0.96, 0.60))[0] / 0.022) ** 2))
    d = d + 0.006 * np.exp(-((S.seg(p, (0.225, 1.00, -0.24), (0.21, 0.98, -0.42))[0] / 0.022) ** 2))
    for i in range(6):
        z = -0.10 + 0.062 * i
        d = d + 0.0016 * np.exp(-((S.seg(p, (0.29, 1.25, z), (0.26, 0.98, z + 0.06))[0] / 0.018) ** 2))
    d = U(d, S.poly(p, [V(*o) for o in SCHWEIF[:4]], [0.040, 0.032, 0.022, 0.010]), 0.05)
    return U(d, S.ell((p - KOPF) @ KR, (0, -0.02, 0.02), (0.072, 0.075, 0.09)), 0.06)


def kopf(P):
    p = spiegel((P - KOPF) @ KR)
    U = S.smin
    x, y, z = p.T
    d = S.ell(p, (0, 0.010, 0.050), (0.074, 0.074, 0.105))
    d = U(d, S.ell(p, (0, 0.022, 0.175), (0.082, 0.052, 0.120)), 0.05)
    # Ganasche: flache große Scheibe
    d = U(d, S.ell(p, (0.040, -0.075, 0.135), (0.034, 0.098, 0.115)), 0.045)
    d = U(d, S.ell(p, (0.052, -0.055, 0.150), (0.026, 0.070, 0.085)), 0.03)
    # Nasenrücken und Oberkiefer
    d = U(d, S.limb(p, (0, 0.018, 0.23), (0, -0.012, 0.525), [(0, 0.054), (0.5, 0.042), (1, 0.040)]), 0.05)
    d = U(d, S.limb(p, (0.026, -0.022, 0.26), (0.022, -0.036, 0.50), [(0, 0.052), (0.5, 0.041), (1, 0.041)]), 0.04)
    # Laden: zwischen Backe und Maulspalte ist alles geschlossen
    d = U(d, S.limb(p, (0.026, -0.080, 0.20), (0.016, -0.068, 0.41), [(0, 0.052), (1, 0.034)]), 0.03)
    # Jochleiste
    d = U(d, S.limb(p, (0.066, 0.002, 0.185), (0.050, -0.018, 0.335), [(0, 0.014), (1, 0.008)]), 0.022)
    d = d + 0.005 * np.exp(-((S.seg(p, (0.062, -0.045, 0.27), (0.045, -0.05, 0.40))[0] / 0.02) ** 2))
    # Maul, Oberlippe, Nüstern
    d = U(d, S.ell(p, (0, -0.028, 0.540), (0.057, 0.050, 0.060)), 0.03)
    d = U(d, S.ell(p, (0.016, -0.050, 0.580), (0.033, 0.029, 0.031)), 0.02)
    d = U(d, S.ell(p, (0.041, -0.008, 0.560), (0.023, 0.031, 0.037), S.rot("y", 18)), 0.018)
    n = (p - V(0.057, -0.004, 0.571)) @ S.rot("y", 32) @ S.rot("x", 24)
    d = S.smax(d, -(S.ln(n / V(0.010, 0.0215, 0.0135)) - 1) * 0.010, 0.006)
    # Maulspalte, dahinter frei für den Unterkiefer
    gaumen = y - (-0.074 + 0.03 * np.maximum(0.50 - z, 0) * (z > 0.40))
    d = np.where(z > 0.42, S.smax(d, -gaumen, 0.008), d)
    # Augenhöhle, Lider, Wulst darüber
    d = U(d, S.ell(p, (0.070, 0.036, 0.185), (0.020, 0.018, 0.034)), 0.025)
    d = U(d, S.ell(p, (0.070, 0.010, 0.195), (0.017, 0.015, 0.032)), 0.02)
    d = S.smax(d, -S.ball(p, AUGE, AUGE_R + 0.0016), 0.006)
    q = (p - AUGE) @ S.rot("y", 72)
    q = q @ S.rot("z", -10)
    ring = np.sqrt((np.sqrt((q[:, 0] / 1.30) ** 2 + (q[:, 1] / 0.88) ** 2) - 0.0165) ** 2 + (q[:, 2] - 0.0165) ** 2) - 0.0056
    d = U(d, ring, 0.006)
    d = d + 0.006 * np.exp(-((S.ln((p - V(0.055, 0.052, 0.120)) / V(1, 1, 1.5)) / 0.020) ** 2))
    # Ohren: hohe Tüten, Öffnung nach vorne außen
    o = (p - V(0.044, 0.060, 0.012)) @ S.rot("z", -9) @ S.rot("y", -30) @ S.rot("x", -36)
    t = (o[:, 1] / 0.155).clip(0, 1)
    b = np.interp(t, [0, 0.2, 0.45, 0.8, 1], [0.024, 0.031, 0.032, 0.017, 0.003]).astype(F)
    bieg = 0.010 * t * t
    schale = np.sqrt(o[:, 0] ** 2 + ((o[:, 2] - bieg) / 0.72) ** 2) - b
    schale = np.maximum(schale * 0.7, np.maximum(-o[:, 1] - 0.02, o[:, 1] - 0.157))
    hohl = np.sqrt((o[:, 0] / 0.86) ** 2 + ((o[:, 2] - bieg - 0.013) / 0.72) ** 2) - b
    schale = S.smax(schale, -np.maximum(hohl * 0.7, 0.020 - o[:, 1]), 0.005)
    d = U(d, schale, 0.016)
    hals = V(0, 1.70, -0.90) - KOPF
    hals = (hals @ KR) / np.linalg.norm(hals)
    a = V(0, -0.02, 0.0)
    return U(d, S.limb(p, a, a + 0.14 * hals, [(0, 0.070), (1, 0.074)]), 0.05)


def kiefer(P):
    p = spiegel((P - KOPF) @ KR)
    U = S.smin
    d = S.limb(p, (0.030, -0.110, 0.20), (0.017, -0.087, 0.50), [(0, 0.042), (0.5, 0.032), (1, 0.027)])
    d = U(d, S.ell(p, (0, -0.090, 0.537), (0.041, 0.028, 0.041)), 0.02)
    d = U(d, S.ell(p, (0, -0.114, 0.505), (0.030, 0.021, 0.032)), 0.016)
    oben = p[:, 1] - (-0.0705 + 0.03 * np.maximum(0.50 - p[:, 2], 0))
    d = np.where(p[:, 2] > 0.40, S.smax(d, oben, 0.006), d)
    return d


def hufe(P):
    p = spiegel(P)
    return np.minimum(huf(p, 0.150, -0.368), huf(p, 0.150, 0.650))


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
    blatt = np.maximum(np.abs(z + 0.030 - 0.10 * S.st(1.42, 1.15, y)) - 0.165 - 0.03 * S.st(1.05, 1.2, y), np.maximum(1.045 - y, y - 1.50))
    blatt = S.smax(np.abs(haut - 0.027) - 0.0055, blatt, 0.012)
    blatt = U(blatt, S.smax(S.ell(p, (0.285, 1.25, -0.175), (0.026, 0.12, 0.028), S.rot("x", 14)), 0.02 - haut, 0.004), 0.012)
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
    ring = np.sqrt((np.sqrt((q[:, 0] / 0.95) ** 2 + (q[:, 1] / 1.05) ** 2) - 0.056) ** 2 + (q[:, 2] * 0.75) ** 2) - 0.0055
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
