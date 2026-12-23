"""Aufkleber: Blut, Moos, Risse, Pfützen, ein Bannkreis. Je Satz ein Blatt mit 2 × 2 Formen (der Bannkreis hat eine).
alpha: Form, norm: Relief, orm: Verdeckung, Rauheit, Metall, mask: wo es glüht."""

import os

import numpy as np
from formen import ZIEL
from PIL import Image
from scipy import ndimage as nd

N = 512


class Form:
    def __init__(s, seed, n=N):
        s.n, s.rng = n, np.random.RandomState(seed)
        y, x = np.mgrid[0:n, 0:n]
        s.x, s.y = (x + 0.5) / n * 2 - 1, 1 - (y + 0.5) / n * 2
        s.r, s.a = np.hypot(s.x, s.y), np.arctan2(s.y, s.x)

    def rau(s, g):
        """Weiches Rauschen, g: Größe der Flecken als Anteil des Bildes, Streuung 1"""
        a = nd.gaussian_filter(s.rng.standard_normal((s.n, s.n)), g * s.n, mode="wrap")
        return a / a.std()

    def fbm(s, g, stufen=4):
        return sum(s.rau(g / 2**k) * 0.55**k for k in range(stufen)) / 1.4

    def ab(s, d, breite=0.01):
        """Weiche Kante: 1 wo d < 0"""
        return np.clip(0.5 - d / breite, 0, 1)

    def rand(s):
        """Zum Bildrand hin immer leer"""
        return np.clip((1 - np.maximum(abs(s.x), abs(s.y))) / 0.06, 0, 1)


def tropfen(s, dicke):
    """Metabälle: Flecken, die ineinanderlaufen. dicke: Liste aus x, y, Radius"""
    return sum(np.exp(-((s.x - x) ** 2 + (s.y - y) ** 2) / (2 * (r * 0.62) ** 2)) for x, y, r in dicke)


def blut(k):
    s = Form(100 + k)
    u = s.rng.uniform
    d = [(u(-0.12, 0.12), u(-0.12, 0.12), u(0.14, 0.26)) for _ in range(5)]
    # Spritzer fliegen nach außen: weit draußen klein und länglich
    haupt = u(-np.pi, np.pi)
    f = tropfen(s, d)
    for _ in range(170):
        w = haupt + s.rng.normal(0, 0.55 if k % 2 else 2.0)
        l = abs(s.rng.normal(0.18, 0.30)) + 0.2
        if l > 0.92:
            continue
        g = u(0.008, 0.05) * (1.15 - l)
        x, y = l * np.cos(w), l * np.sin(w)
        lang = 1 + 3.5 * l * u(0.2, 1)
        q, p = (s.x - x) * np.cos(w) + (s.y - y) * np.sin(w), -(s.x - x) * np.sin(w) + (s.y - y) * np.cos(w)
        f += np.exp(-((q / lang) ** 2 + p**2) / (2 * g**2)) * 1.1
    f += 0.05 * s.fbm(0.05)
    a = np.clip((f - 0.42) / 0.05, 0, 1) * s.rand()
    tief = np.clip((f - 0.42) / 0.9, 0, 1)
    hoch = np.sqrt(np.clip((f - 0.40) * 1.6, 0, 1)) * 0.02
    trocken = np.clip(0.5 + 0.5 * s.fbm(0.06), 0, 1)
    c = np.array([0.17, 0.006, 0.004]) * (1 - 0.72 * tief[..., None]) * (0.75 + 0.5 * trocken[..., None])
    rau = 0.16 + 0.22 * (1 - tief) + 0.12 * trocken
    return c, a, hoch, rau, 0 * a, np.ones_like(a)


def moos(k):
    s = Form(200 + k)
    f = 0.66 - s.r ** 1.5 + 0.27 * s.fbm(0.10) + 0.10 * s.rau(0.012)
    a = np.clip(f / 0.16, 0, 1) * s.rand()
    polster = np.clip(0.5 + 0.4 * s.fbm(0.035), 0, 1)
    halm = s.rau(0.0032)
    hoch = np.clip(f, 0, 0.5) ** 0.5 * 0.035 + polster * 0.02 + halm * 0.0035
    t = np.clip(0.45 + 0.35 * s.fbm(0.07) + 0.16 * halm, 0, 1)[..., None]
    c = np.array([0.018, 0.032, 0.006]) * (1 - t) + np.array([0.115, 0.155, 0.022]) * t
    c *= (0.45 + 0.75 * polster)[..., None]
    a *= np.clip(0.62 + 0.75 * polster + 0.10 * halm, 0, 1)
    return c, a, hoch, 0.88 + 0 * a, 0 * a, 0.45 + 0.55 * polster


def risse(k):
    """Sprünge vom Einschlag nach außen, jeder verästelt sich"""
    s = Form(300 + k)
    bild = np.zeros((s.n, s.n), np.float32)
    aeste = [(0.0, 0.0, s.rng.uniform(-0.2, 0.2) + i * 2 * np.pi / 7, 1.0) for i in range(7)]
    while aeste:
        x, y, w, b = aeste.pop()
        while b > 0.12 and max(abs(x), abs(y)) < 0.94:
            w += s.rng.normal(0, 0.13) + (s.rng.uniform(-0.7, 0.7) if s.rng.uniform() < 0.05 else 0)
            x, y, b = x + 0.008 * np.cos(w), y + 0.008 * np.sin(w), b * 0.9905
            i, j = int((1 - y) / 2 * s.n), int((x + 1) / 2 * s.n)
            bild[i, j] = max(bild[i, j], b)
            if s.rng.uniform() < 0.017:
                aeste.append((x, y, w + s.rng.choice([-1, 1]) * s.rng.uniform(0.4, 1.1), b * 0.72))
    # Breite nach Stärke: Abstand zum nächsten Punkt der Linie
    d, (iy, ix) = nd.distance_transform_edt(bild == 0, return_indices=True)
    breit = bild[iy, ix] * 5.5 * (1 + 0.35 * s.rau(0.01))
    kern = np.clip(breit * 0.5 - d + 0.5, 0, 1)
    brocken = np.clip(1 - s.r / 0.22 + 0.35 * s.fbm(0.05), 0, 1)
    hof = np.exp(-d / (3 + 9 * bild[iy, ix]))
    a = np.clip(kern + brocken * 1.6 + 0.35 * hof, 0, 1) * s.rand()
    hoch = -kern * 0.02 - np.clip(brocken, 0, 1) * 0.03 * (1 + 0.4 * s.rau(0.012))
    c = np.array([0.030, 0.027, 0.024]) * (1 - 0.7 * kern[..., None]) + 0.05 * brocken[..., None] * (
        1 - kern[..., None]
    )
    return c, a, hoch, 0.9 + 0 * a, np.clip(kern * 1.5, 0, 1), 1 - 0.8 * kern - 0.3 * brocken


def lache(k):
    s = Form(400 + k)
    f = 0.66 - s.r + 0.26 * s.fbm(0.16, 3)
    a = np.clip(f / 0.10, 0, 1) * s.rand()
    return np.zeros((s.n, s.n, 3)) + 0.03, a, 0 * a, 0.05 + 0 * a, 0 * a, 1 + 0 * a


def bann(_):
    """Bannkreis: Ringe, Zacken und erfundene Zeichen, in den Stein gebrannt"""
    s = Form(500, 1024)
    e = 0.004
    linie = lambda d, b: s.ab(abs(d) - b, 2 * e)
    f = linie(s.r - 0.93, 0.008) + linie(s.r - 0.74, 0.006) + linie(s.r - 0.70, 0.003) + linie(s.r - 0.30, 0.006)

    # Zwei Dreiecke und ein Siebeneck als Stern
    def eck(n, sprung, r, dreh, b):
        p = [(r * np.cos(dreh + 2 * np.pi * i / n), r * np.sin(dreh + 2 * np.pi * i / n)) for i in range(n)]
        return sum(strecke(p[i], p[(i + sprung) % n], b) for i in range(n))

    def strecke(p, q, b):
        px, py = s.x - p[0], s.y - p[1]
        dx, dy = q[0] - p[0], q[1] - p[1]
        t = np.clip((px * dx + py * dy) / (dx * dx + dy * dy), 0, 1)
        return linie(np.hypot(px - t * dx, py - t * dy), b)

    f = f + eck(7, 3, 0.70, np.pi / 2, 0.0035) + eck(7, 1, 0.30, -np.pi / 2, 0.003)
    # 21 Zeichen aus Stäben zwischen den Ringen
    for i in range(21):
        w = 2 * np.pi * (i + 0.5) / 21
        o, v = np.array([np.cos(w), np.sin(w)]), np.array([-np.sin(w), np.cos(w)])
        pt = lambda u, h: tuple(o * (0.835 + 0.062 * h) + v * 0.045 * u)
        gitter = [pt(u, h) for u in (-1, 0, 1) for h in (-1, 0, 1)]
        f = f + strecke(pt(0, -1), pt(0, 1), 0.0045)
        for _ in range(3):
            p, q = s.rng.choice(9, 2, replace=False)
            f = f + strecke(gitter[p], gitter[q], 0.004)
    f = np.clip(f, 0, 1)
    # Vom Alter angefressen, ringsum verrußt
    frass = np.clip(1.5 + 0.7 * s.fbm(0.03) + 0.35 * s.rau(0.004), 0, 1)
    f *= frass
    russ = np.clip(nd.gaussian_filter(f, 9) * 1.4, 0, 1) * np.clip(0.8 + 0.3 * s.fbm(0.05), 0, 1)
    a = np.clip(f + 0.55 * russ, 0, 1) * s.rand()
    c = np.zeros((s.n, s.n, 3)) + np.array([0.012, 0.010, 0.010])
    return c, a, -f * 0.006, 0.85 - 0.3 * f, f, 1 - 0.5 * f


def blatt(name, form, zahl=2):
    teile = [form(k) for k in range(zahl * zahl)]
    n = len(teile[0][1])
    leg = lambda i: np.vstack([np.hstack([teile[z * zahl + k][i] for k in range(zahl)]) for z in range(zahl)])
    c, a, hoch, rau, glut, ao = (leg(i) for i in range(6))
    gy, gx = np.gradient(hoch * n / 2)
    m = np.stack([-gx, gy, np.ones_like(gx)], -1)
    m /= np.linalg.norm(m, axis=-1, keepdims=True)
    c = np.clip(c, 0, 1)
    c = np.where(c < 0.0031308, c * 12.92, 1.055 * c.clip(1e-6) ** (1 / 2.4) - 0.055)
    b8 = lambda v: (np.clip(v, 0, 1) * 255 + 0.5).astype(np.uint8)
    grau = lambda v: np.repeat(b8(v)[..., None], 3, -1)
    bilder = dict(
        base=b8(c), norm=b8(m * 0.5 + 0.5), orm=b8(np.stack([ao, rau, 0 * a], -1)), alpha=grau(a), mask=grau(glut)
    )
    bilder["height"] = bilder["alpha"]
    for k, v in bilder.items():
        Image.fromarray(v).save(os.path.join(ZIEL, "textures", f"glas_{name}_{k}.png"))
    print("glas_" + name, v.shape, flush=True)


def alle():
    blatt("blut", blut)
    blatt("moos", moos)
    blatt("risse", risse)
    blatt("lache", lache)
    blatt("bann", bann, 1)
