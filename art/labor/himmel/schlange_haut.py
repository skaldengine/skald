"""Haut, Flossen und Auge der Himmelsschlange, alles gerechnet.
python art/labor/himmel/schlange_haut.py -> games/labor/textures/himmel_{schlange,flosse,auge}_*.png"""

import os

import numpy as np
from schlange_form import AUGE_S, AUGE_W, KIEFER, ROOT, flaeche, glocke, lage, maul, rau, ss
from textures import speichern
from textures.speichern import bild, srgb

PI = np.pi
B, H = 1024, 4096  # um den Leib, vom Maul zum Schwanz


def mische(a, b, k):
    return np.asarray(a) + (np.asarray(b) - np.asarray(a)) * k[..., None]


def ablegen(name, farbe, hoch, du, dv, rauheit, dunkel):
    """hoch in Metern; du, dv: Meter je Pixel nach rechts und nach unten"""
    os.makedirs(speichern.OUT, exist_ok=True)
    gx = np.gradient(hoch, axis=1) / du
    gy = np.gradient(hoch, axis=0) / dv
    n = np.stack([-gx, -gy, np.ones_like(gx)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    b8 = lambda a: (np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)
    voll = lambda a: np.broadcast_to(np.asarray(a, np.float32), hoch.shape)
    p = lambda s: os.path.join(speichern.OUT, f"{name}_{s}.png")
    korn = np.random.RandomState(1).uniform(-0.5, 0.5, hoch.shape + (1,)) / 255
    bild(b8(srgb(farbe) + korn), p("base"))
    bild(b8(n * 0.5 + 0.5), p("norm"))
    bild(b8(np.stack([voll(dunkel), voll(rauheit), voll(0)], -1)), p("orm"))
    bild(b8((hoch - hoch.min()) / max(np.ptp(hoch), 1e-6)), p("height"))


def schuppen(u, v):
    """Überlappende Schuppen auf versetztem Gitter: Höhe 0..1, Zufall je Schuppe"""
    best = np.full(u.shape, -1.0, np.float32)
    wer = np.zeros(u.shape, np.float32)
    for k in (0, 1):  # die eigene Reihe und die davor, die darüberliegt
        r = np.floor(v) - k
        c = np.floor(u - 0.5 * (r % 2))
        x = u - 0.5 * (r % 2) - c - 0.5
        y = v - r  # 0 am Ansatz, wächst nach hinten
        innen = (x / 0.56) ** 2 + (np.maximum(y - 0.7, 0) / 0.95) ** 2
        z = np.where(innen < 1, 0.25 + 0.5 * y * (1 - 0.45 * innen), -1)
        neu = z > best
        best = np.where(neu, z, best)
        wer = np.where(neu, np.sin(c * 12.9898 + r * 78.233) * 43758.5453 % 1.0, wer)
    return best.clip(0, 1), wer


def haut():
    t = (np.arange(H) + 0.5) / H
    w = ((np.arange(B) + 0.5) / B - 0.5) * 2 * PI
    s = lage(t)
    S, W = np.meshgrid(s, w, indexing="ij")
    P = flaeche(S, W)
    a = np.abs(W)
    um = np.linalg.norm(np.roll(P, -1, 1) - P, axis=-1).sum(1)  # Umfang je Zeile
    du, dv = np.broadcast_to((um / B)[:, None], S.shape).clip(2e-4), np.gradient(s)[:, None]
    n1 = rau(P * 0.55, 5, 3)
    n2 = rau(P * 3.2, 4, 5)
    # Bauch hell, Rücken dunkel, die Grenze wandert
    bauch = ss(-0.20, 0.26, a - np.radians(106) + 0.22 * n1 + 0.10 * np.sin(S * 1.7 + 2 * n1))
    # Schuppen: gleich viele rundum, darum am Schwanz kleiner. Am Kopf laufen sie in Haut aus
    rad = um / (2 * PI)
    reihe = np.cumsum(np.gradient(s) / (0.105 * rad + 0.004))[:, None]
    sch, zufall = schuppen(np.broadcast_to((W / (2 * PI) + 0.5) * 60, S.shape), np.broadcast_to(reihe, S.shape))
    stark = ss(0.8, 3.4, S) * (1 - 0.92 * bauch) + 0.12
    # Bauchschilde: breite Querbänder
    band = np.cumsum(np.gradient(s) / (0.22 * rad + 0.02))[:, None]
    band = np.abs((band + 0.12 * (a - PI) ** 2) % 1 - 0.5) * 2
    schild = bauch * ss(2.6, 4.2, S)
    offen = ss(KIEFER + 0.1, KIEFER - 0.4, S) * ss(0, 0.12, S)
    spalt = offen * glocke(a, maul(S), 0.035)
    h = 0.030 * stark * sch * np.minimum(1, rad[:, None]) - 0.018 * schild * ss(0.80, 1.0, band) + 0.004 * n2
    # Farben
    c = mische((0.018, 0.045, 0.070), (0.050, 0.120, 0.150), ss(-0.5, 0.6, n1 + 0.5 * n2))
    c = mische(c, (0.010, 0.022, 0.040), 0.7 * glocke(a, 0, 0.42))
    c = c * (0.72 + 0.5 * zufall * ss(1, 4, S) + 0.25 * ss(0.2, 0.9, sch) * stark)[..., None]
    seite = ss(0.5, 1.0, a) * (1 - bauch)
    quer = ss(0.30, 0.75, np.sin(S * 3.1 + 1.6 * n1 + 0.5 * np.sin(a * 5))) * ss(3.5, 6, S)
    c = mische(c, (0.085, 0.215, 0.235), 0.55 * seite * quer)
    hell = mische((0.46, 0.43, 0.36), (0.66, 0.62, 0.54), ss(-0.4, 0.5, n2 + n1))
    hell = hell * (1 - 0.38 * schild * ss(0.72, 1.0, band))[..., None]
    c = mische(c, hell, bauch)
    # Sterne: helle Flecken in Reihen wie beim Walhai, am Kopf dicht und klein
    fleck = np.zeros(S.shape, np.float32)
    r = np.random.RandomState(12)
    for i, z in enumerate(np.arange(0.9, 41.5, 0.62)):
        for k in range(-4, 5):
            wo = k * 0.36 + (0.18 if i % 2 else 0) + r.normal(0, 0.05)
            z1 = z + r.normal(0, 0.10)
            gr = 0.085 * r.uniform(0.55, 1.35) * (0.45 + 0.55 * ss(1, 8, z)) * (0.4 + 0.6 * ss(42, 25, z))
            if abs(wo) > 1.65 or abs(abs(wo) - AUGE_W) < 0.2 and abs(z1 - AUGE_S) < 0.5:
                continue
            q = slice(*np.searchsorted(s, [z1 - 4 * gr, z1 + 4 * gr]))
            d = np.hypot((W[q] - wo) * rad[q, None], (S[q] - z1) * (1 + 0.5 * ss(3, 0.5, z)))
            fleck[q] = np.maximum(fleck[q], ss(1.25, 0.75, d / gr))
    fleck = fleck * (1 - bauch)
    c = mische(c, (0.62, 0.60, 0.44), 0.88 * fleck)
    # Lippe, Maulspalte, Augenring, Kiemen
    c = mische(c, (0.30, 0.24, 0.20), 0.6 * offen * glocke(a, maul(S) - 0.09, 0.05))
    c = mische(c, (0.030, 0.008, 0.010), np.clip(1.3 * spalt, 0, 1))
    ring = np.hypot((a - AUGE_W) * rad[:, None], S - AUGE_S)
    c = mische(c, (0.012, 0.014, 0.018), ss(0.30, 0.20, ring))
    c = mische(c, (0.60, 0.42, 0.15), 0.7 * glocke(ring, 0.33, 0.035))
    kieme = np.zeros_like(h)
    for k in range(4):
        kieme += glocke(S, 3.55 + 0.34 * k + 0.25 * (a - 1.5) ** 2, 0.045) * ss(0.95, 1.15, a) * ss(2.15, 1.9, a)
    c = mische(c, (0.16, 0.035, 0.030), 0.8 * kieme.clip(0, 1))
    dunkel = 1 - 0.45 * stark * (1 - ss(0.1, 0.45, sch)) - 0.35 * schild * ss(0.8, 1, band) - 0.7 * spalt
    glatt = 0.34 + 0.16 * bauch + 0.10 * n2 + 0.10 * (1 - sch) * stark
    ablegen("himmel_schlange", c, h, du, dv, glatt.clip(0.2, 0.8), np.clip(dunkel - 0.5 * kieme, 0.15, 1))


def flosse():
    """u: von der Wurzel zum Rand, v: quer zu den Strahlen, acht Strahlen je Bild, kachelt in v"""
    n, je = 2048, 8
    u, v = np.meshgrid((np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n)
    kreis = lambda f, g: np.stack([np.cos(2 * PI * v) * f, np.sin(2 * PI * v) * f, u * g], -1)
    n1, n2 = rau(kreis(1.2, 6), 5, 9), rau(kreis(9, 5), 4, 4)
    # Jeder Strahl gabelt sich nach außen
    q = (v * je + 0.05 * n1) % 1
    gabel = 0.20 * ss(0.35, 1.0, u)
    ab = np.minimum(q, 1 - q)
    strahl = np.maximum(glocke(ab, gabel, 0.050), glocke(ab, 0, 0.055) * ss(0.5, 0.3, u))
    glied = 0.5 + 0.5 * np.sin(u * 190 + 3 * n1)
    ader = ss(0.55, 0.95, 1 - np.abs(n2) * 3.2) * (1 - strahl)
    c = mische((0.020, 0.060, 0.085), (0.46, 0.125, 0.045), ss(0.05, 0.62, u + 0.10 * n1))
    c = mische(c, (0.78, 0.42, 0.14), 0.85 * ss(0.62, 0.98, u + 0.06 * n1))
    c = mische(c, (0.90, 0.80, 0.58), 0.8 * ss(0.965, 0.99, u))
    c = mische(c, c * 0.35 + np.array([0.01, 0.012, 0.016]), strahl * (0.75 + 0.25 * glied))
    c = mische(c, c * 0.62, 0.6 * ader)
    h = 0.020 * strahl * (1 - 0.6 * u) * (0.8 + 0.2 * glied) + 0.003 * ader + 0.002 * n2
    ablegen("himmel_flosse", c, h, 5.0 / n, 2.4 / n, 0.40 + 0.12 * (1 - strahl) + 0.05 * n2, 1 - 0.25 * strahl)


def auge():
    """Scheibe: Mitte = Pupille, ein Spalt wie bei Reptilien"""
    n = 512
    x, y = np.meshgrid((np.arange(n) + 0.5) / n * 2 - 1, (np.arange(n) + 0.5) / n * 2 - 1)
    r, w = np.hypot(x, y), np.arctan2(y, x)
    faser = rau(np.stack([np.cos(w) * 7, np.sin(w) * 7, r * 2.5], -1), 5, 2)
    c = mische((0.95, 0.60, 0.10), (0.42, 0.13, 0.02), ss(0.12, 0.46, r + 0.16 * faser))
    c = mische(c, (0.02, 0.02, 0.025), ss(0.42, 0.47, r))
    c = mische(c, (0.004, 0.004, 0.005), ss(0.085, 0.060, np.abs(x) + 0.35 * y * y))
    ablegen("himmel_auge", c, 0.002 * faser, 0.3 / n, 0.3 / n, np.full_like(r, 0.06), np.ones_like(r))


if __name__ == "__main__":
    speichern.OUT = f"{ROOT}/games/labor/textures"
    for f in (haut, flosse, auge):
        f()
        print(f.__name__, flush=True)
