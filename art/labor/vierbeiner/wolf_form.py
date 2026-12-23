"""Wolf: Skelett und Körper als Abstandsfunktion. Schulterhöhe 0,80 m, Blick nach −z."""

import numpy as np
import sdf as S
from grund import F, Skelett, V, leib, spiegel

# Kopf: eigene Achsen (x, hoch, nach vorne) um den Hinterkopf
KOPF = V(0, 0.912, -0.715)
VOR = V(0, -0.24, -1) / np.linalg.norm(V(0, -0.24, -1))
HOCH = np.cross(VOR, V(-1, 0, 0))
KR = np.stack([V(1, 0, 0), HOCH, VOR], 1)
AUGE, AUGE_R = V(0.0335, 0.0165, 0.108), 0.0140
# Alle Maße des Kopfs mal so viel
GROSS = F(1.13)
# Der Fang ist ab dieser Stelle gestaucht
FANG, KURZ = 0.105, 0.80


def im_kopf(P):
    """Welt → Kopfachsen, der Fang in voller Länge"""
    q = (P - KOPF) @ KR / GROSS
    z = q[:, 2]
    q[:, 2] = np.where(z > FANG, FANG + (z - FANG) / KURZ, z)
    return q


def am_kopf(q):
    q = (q[0], q[1], FANG + (q[2] - FANG) * KURZ if q[2] > FANG else q[2])
    return tuple(float(x) for x in KOPF + KR @ (np.array(q, F) * GROSS))


SCHWANZ = [(0, 0.725, 0.505), (0, 0.69, 0.575), (0, 0.62, 0.635), (0, 0.53, 0.67), (0, 0.44, 0.685), (0, 0.36, 0.69)]


def skelett():
    s = Skelett()
    n, p = s.neu, s.paar
    n("root", None, (0, 0, 0))
    n("pelvis", "root", (0, 0.715, 0.40))
    n("loin", "pelvis", (0, 0.735, 0.22))
    n("back", "loin", (0, 0.735, 0.04))
    n("ribs", "back", (0, 0.72, -0.14))
    n("withers", "ribs", (0, 0.72, -0.30))
    n("neck_0", "withers", (0, 0.74, -0.42))
    n("neck_1", "neck_0", (0, 0.80, -0.53))
    n("neck_2", "neck_1", (0, 0.86, -0.63))
    n("head", "neck_2", am_kopf((0, 0, 0)))
    n("jaw", "head", am_kopf((0, -0.032, 0.045)))
    p("ear", "head", am_kopf((0.040, 0.048, 0.022)))
    p("scapula", "withers", (0.070, 0.755, -0.285))
    p("humerus", "scapula*", (0.092, 0.565, -0.425))
    p("radius", "humerus*", (0.100, 0.455, -0.290))
    p("carpus", "radius*", (0.098, 0.185, -0.315))
    p("paw", "carpus*", (0.098, 0.045, -0.345))
    p("femur", "pelvis", (0.075, 0.655, 0.420))
    p("tibia", "femur*", (0.098, 0.445, 0.300))
    p("tarsus", "tibia*", (0.088, 0.225, 0.520))
    p("hind", "tarsus*", (0.088, 0.045, 0.490))
    for k, o in enumerate(SCHWANZ):
        n(f"tail_{k}", f"tail_{k-1}" if k else "pelvis", o)
    hinten = (0, -0.22, 1)
    g, g2, w = s.glied, s.glied2, s.wo
    g("pelvis", (0, 0.66, 0.50), (0, 0.66, 0.33), 0.09, 0.10, (0, -0.35, 1), 1.3)
    g("loin", (0, 0.665, 0.31), (0, 0.665, 0.15), 0.10, 0.10, hinten, 1.3)
    g("back", (0, 0.65, 0.13), (0, 0.64, -0.03), 0.11, 0.12, hinten, 1.3)
    g("ribs", (0, 0.63, -0.05), (0, 0.63, -0.21), 0.13, 0.13, hinten, 1.3)
    g("withers", (0, 0.64, -0.23), (0, 0.65, -0.37), 0.13, 0.115, (0, -0.35, 1), 1.3)
    g("neck_0", (0, 0.70, -0.42), (0, 0.76, -0.51), 0.10, 0.09, (0, -0.75, 0.8), 1.2)
    g("neck_1", (0, 0.77, -0.53), (0, 0.82, -0.61), 0.088, 0.08, (0, -0.6, 0.9), 1.2)
    g("neck_2", (0, 0.83, -0.63), (0, 0.88, -0.69), 0.078, 0.07, (0, -0.4, 1), 1.1)
    rueck = -VOR + V(0, 0.05, 0)
    g("head", am_kopf((0, 0.005, 0.02)), am_kopf((0, -0.004, 0.25)), 0.062, 0.026, rueck)
    g("jaw", am_kopf((0, -0.055, 0.06)), am_kopf((0, -0.048, 0.23)), 0.022, 0.012, rueck)
    g2("ear", am_kopf((0.046, 0.066, 0.022)), am_kopf((0.060, 0.124, 0.017)), 0.022, 0.008)
    g2("scapula", (0.085, 0.75, -0.28), (0.098, 0.60, -0.40), 0.025, 0.05, (0, -0.8, 0.5))
    g2("humerus", (0.095, 0.56, -0.415), (0.103, 0.47, -0.30), 0.05, 0.04, (0, -1, 0.35))
    g2("radius", w("radius_r"), w("carpus_r"), 0.038, 0.02)
    g2("carpus", w("carpus_r"), w("paw_r"), 0.02, 0.02)
    g2("paw", (0.098, 0.035, -0.355), (0.098, 0.022, -0.42), 0.026, 0.018, (0, -0.3, -1))
    g2("femur", (0.078, 0.64, 0.43), (0.098, 0.47, 0.32), 0.085, 0.055, (0, -1, 0.35))
    g2("tibia", w("tibia_r"), w("tarsus_r"), 0.048, 0.02)
    g2("tarsus", w("tarsus_r"), w("hind_r"), 0.02, 0.018)
    g2("hind", (0.088, 0.035, 0.48), (0.088, 0.022, 0.415), 0.026, 0.018, (0, -0.3, -1))
    for k in range(6):
        a, b = SCHWANZ[k], SCHWANZ[k + 1] if k < 5 else (0, 0.31, 0.69)
        g(f"tail_{k}", a, b, 0.024 - 0.003 * k, 0.021 - 0.003 * k)
    return s


LEIB = [
    (0.555, 0.690, 0.630, 0.030),
    (0.500, 0.742, 0.565, 0.078),
    (0.420, 0.768, 0.545, 0.098),
    (0.300, 0.782, 0.545, 0.094),
    (0.180, 0.786, 0.535, 0.090),
    (0.050, 0.782, 0.500, 0.106),
    (-0.100, 0.784, 0.455, 0.122),
    (-0.220, 0.800, 0.435, 0.121),
    (-0.320, 0.804, 0.440, 0.110),
    (-0.420, 0.775, 0.480, 0.094),
    (-0.490, 0.700, 0.560, 0.055),
]


def pfote(p, c, z0):
    """Vier Zehen mit Knöcheln, Boden bei y = 0"""
    d = S.ell(p, (c, 0.032, z0 - 0.020), (0.033, 0.026, 0.040))
    for dx, l, r in (
        (-0.0245, 0.052, 0.0135),
        (-0.009, 0.068, 0.0145),
        (0.009, 0.068, 0.0145),
        (0.0245, 0.052, 0.0135),
    ):
        a, m, e = (c + dx * 0.8, 0.034, z0 - 0.02), (c + dx, 0.033, z0 - l + 0.014), (c + dx * 1.05, 0.016, z0 - l)
        d = S.smin(d, S.smin(S.cone(p, a, m, r, r), S.cone(p, m, e, r, r * 0.9), 0.006), 0.007)
    return S.smax(d, -p[:, 1], 0.006)


def beine(p):
    U = S.smin
    # Vorne: Oberarm, Ellbogen, Unterarm mit Muskelbauch, Handwurzel, Mittelhand
    d = S.limb(p, (0.092, 0.575, -0.425), (0.103, 0.455, -0.290), [(0, 0.052), (0.5, 0.050), (1, 0.038)])
    v = S.limb(p, (0.101, 0.462, -0.292), (0.098, 0.185, -0.315), [(0, 0.039), (0.2, 0.041), (0.6, 0.030), (1, 0.0245)])
    v = U(v, S.ball(p, (0.105, 0.478, -0.262), 0.017), 0.03)
    v = U(v, S.ell(p, (0.098, 0.182, -0.316), (0.0200, 0.026, 0.0205)), 0.010)
    v = U(v, S.limb(p, (0.098, 0.180, -0.312), (0.098, 0.050, -0.342), [(0, 0.0225), (1, 0.0230)]), 0.008)
    v = U(v, pfote(p, 0.098, -0.350), 0.022)
    d = U(d, v, 0.035)
    # Hinten: Keule, Knie, Wade, Achillessehne, Sprunggelenk, Mittelfuß
    k = S.limb(
        p, (0.072, 0.655, 0.425), (0.098, 0.455, 0.312), [(0, 0.092), (0.5, 0.078), (1, 0.052)], ((1, 0, 0.1), 0.72)
    )
    k = U(k, S.limb(p, (0.070, 0.645, 0.500), (0.092, 0.420, 0.390), [(0, 0.052), (0.6, 0.042), (1, 0.022)]), 0.05)
    k = U(k, S.ball(p, (0.100, 0.452, 0.292), 0.036), 0.04)
    w = S.limb(p, (0.098, 0.450, 0.305), (0.088, 0.235, 0.515), [(0, 0.049), (0.3, 0.046), (0.75, 0.026), (1, 0.0225)])
    w = U(w, S.limb(p, (0.090, 0.370, 0.440), (0.088, 0.245, 0.545), [(0, 0.012), (1, 0.009)]), 0.022)
    w = U(w, S.ell(p, (0.088, 0.238, 0.534), (0.015, 0.024, 0.018)), 0.018)
    w = U(w, S.limb(p, (0.088, 0.225, 0.520), (0.088, 0.050, 0.490), [(0, 0.0215), (1, 0.0215)]), 0.008)
    w = U(w, pfote(p, 0.088, 0.485), 0.022)
    return d, U(k, w, 0.035)


def koerper(P):
    p = spiegel(P)
    U = S.smin
    d = leib(p, LEIB)
    d = U(
        d,
        S.limb(p, (0, 0.655, -0.35), (0, 0.880, -0.685), [(0, 0.128), (0.45, 0.108), (1, 0.080)], ((1, 0, 0), 0.86)),
        0.07,
    )
    d = U(d, S.ell(p, (0.086, 0.690, -0.325), (0.034, 0.115, 0.070), S.rot("x", -32)), 0.05)
    d = U(d, S.ell(p, (0.098, 0.545, -0.320), (0.036, 0.085, 0.072), S.rot("x", 20)), 0.045)
    d = U(d, S.ell(p, (0.045, 0.545, -0.445), (0.052, 0.075, 0.050)), 0.05)
    d = U(d, S.ell(p, (0.062, 0.690, 0.400), (0.052, 0.078, 0.105)), 0.05)
    v, h = beine(p)
    d = U(U(d, v, 0.045), h, 0.055)
    r = [0.030, 0.026, 0.020, 0.016, 0.012, 0.007]
    d = U(d, S.poly(p, [V(*o) for o in SCHWANZ], r), 0.03)
    # Im Kopf endet der Hals unsichtbar
    return U(d, S.ell((p - KOPF) @ KR, (0, -0.006, 0.01), (0.052, 0.050, 0.05)), 0.05)


def kopf(P):
    """Schädel mit Oberkiefer, Augenhöhlen, Ohren. Der Unterkiefer ist ein eigenes Netz, damit das Maul aufgeht"""
    p = spiegel(im_kopf(P))
    U = S.smin
    d = S.ell(p, (0, 0.008, 0.030), (0.057, 0.050, 0.080))
    d = U(d, S.ell(p, (0.034, 0.018, 0.035), (0.030, 0.036, 0.058)), 0.03)
    d = U(d, S.ell(p, (0.017, 0.030, 0.088), (0.027, 0.025, 0.034)), 0.025)
    d = U(d, S.ell(p, (0.047, -0.018, 0.072), (0.021, 0.022, 0.052)), 0.025)
    d = U(d, S.ell(p, (0.040, -0.040, 0.030), (0.030, 0.040, 0.048)), 0.03)
    # Fang: oben schmaler Rücken, seitlich volle Lefzen
    d = U(d, S.limb(p, (0, 0.002, 0.105), (0, -0.009, 0.236), [(0, 0.032), (0.5, 0.0265), (1, 0.0220)]), 0.026)
    d = U(
        d, S.limb(p, (0.013, -0.022, 0.100), (0.0085, -0.0235, 0.234), [(0, 0.029), (0.5, 0.0235), (1, 0.0185)]), 0.016
    )
    d = U(d, S.ell(p, (0.034, 0.030, 0.104), (0.017, 0.0085, 0.022), S.rot("y", 25)), 0.012)
    # Unterseite: Gaumen, dahinter frei für den Kiefer
    gaumen = p[:, 1] - (-0.0365 + 0.10 * np.maximum(0.105 - p[:, 2], 0))
    d = np.where(p[:, 2] > 0.055, S.smax(d, -gaumen, 0.006), d)
    d = S.smax(d, -(S.ball(p, AUGE, AUGE_R + 0.0012)), 0.004)
    # Lider: schmaler Wulst um das Auge, innen tiefer als außen
    q = (p - AUGE) @ S.rot("y", 38) @ S.rot("z", 24)
    ring = (
        np.sqrt((np.sqrt((q[:, 0] / 1.25) ** 2 + (q[:, 1] / 0.85) ** 2) - 0.0103) ** 2 + (q[:, 2] - 0.0099) ** 2)
        - 0.0027
    )
    d = U(d, ring, 0.004)
    # Ohren: spitze Schalen, Öffnung nach vorne außen
    o = (p - V(0.0445, 0.045, 0.020)) @ S.rot("z", -14) @ S.rot("y", -24)
    t = (o[:, 1] / 0.086).clip(0, 1)
    b = np.interp(t, [0, 0.25, 0.6, 0.9, 1], [0.031, 0.035, 0.028, 0.013, 0.004]).astype(F)
    schale = np.sqrt((o[:, 0] / 1.0) ** 2 + ((o[:, 2] - 0.0) / 0.55) ** 2) - b
    schale = np.maximum(schale * 0.7, np.maximum(-o[:, 1] - 0.012, o[:, 1] - 0.087))
    hohl = np.sqrt((o[:, 0] / 0.88) ** 2 + ((o[:, 2] - 0.011) / 0.62) ** 2) - b
    schale = S.smax(schale, -np.maximum(hohl * 0.7, 0.012 - o[:, 1]), 0.004)
    d = U(d, schale, 0.010)
    # Übergang in den Hals
    hals = am_kopf((0, 0, 0)) - V(0, 0.80, -0.60)
    hals = -(hals @ KR) / np.linalg.norm(hals)
    return GROSS * U(
        d, S.limb(p, (0, -0.012, -0.015), V(0, -0.012, -0.015) + 0.10 * hals, [(0, 0.058), (1, 0.062)]), 0.03
    )


def nase(P):
    p = spiegel(im_kopf(P))
    d = S.ell(p, (0, -0.0085, 0.2475), (0.0165, 0.0125, 0.0135))
    d = S.smin(d, S.ell(p, (0.0085, -0.0105, 0.250), (0.0085, 0.0095, 0.0105)), 0.006)
    d = S.smax(d, -S.ell(p, (0.0082, -0.0095, 0.2605), (0.0036, 0.0045, 0.006)), 0.003)
    return GROSS * S.smax(
        d, 0.0009 - np.abs(p[:, 0]) - np.maximum(-0.012 - p[:, 1], 0) * 0 - (p[:, 1] > -0.010) * 0.01, 0.002
    )


def kiefer(P):
    p = spiegel(im_kopf(P))
    U = S.smin
    d = S.limb(p, (0.012, -0.050, 0.085), (0.0075, -0.0470, 0.216), [(0, 0.0225), (0.5, 0.0175), (1, 0.0135)])
    d = U(d, S.limb(p, (0.037, -0.034, 0.035), (0.015, -0.050, 0.115), [(0, 0.020), (1, 0.018)]), 0.022)
    d = U(d, S.ell(p, (0, -0.058, 0.06), (0.028, 0.016, 0.05)), 0.02)
    oben = p[:, 1] - (-0.0372 + 0.10 * np.maximum(0.105 - p[:, 2], 0))
    return GROSS * S.smax(d, oben, 0.004)


def zunge(P):
    p = spiegel(im_kopf(P))
    d = S.limb(p, (0, -0.041, 0.075), (0, -0.0395, 0.212), [(0, 0.017), (0.7, 0.0145), (1, 0.010)], ((0, 1, 0), 0.32))
    return GROSS * S.groove(d, p[:, 0], 0.002, 0.0015)
