"""Die Laborszene `stoffe`: eine verfallene Mauer im Wald. Boden, Höhenkarte und Mauerwerk aus einzelnen Steinen.
python art/labor/stoffe/bauen.py schreibt nach games/labor/ (Modelle unversioniert)"""

import os
import struct
import sys

import numpy as np

WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
sys.path[:0] = [os.path.join(WURZEL, "art", "lib"), os.path.join(WURZEL, "art")]
from rauschen import perlin  # noqa: E402
from skraw import Part, write  # noqa: E402

ZIEL = os.path.join(WURZEL, "games", "labor")
HALB, RASTER = 48.0, 0.25
RNG = np.random.default_rng(23)


def st(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def fbm(p, f, n=3):
    return sum(perlin(np.asarray(p, np.float32) * f * 2**k + k * 7.3) * 0.5**k for k in range(n))


def hoehe(x, z):
    p = np.stack([x, np.zeros_like(x), z], -1)
    y = 0.22 * fbm(p, 0.13) + 0.05 * fbm(p, 0.8)
    y = y + st(13, 44, np.hypot(x, z)) * (3.2 + 2.4 * fbm(p, 0.05))
    # Vor der Mauer liegt eine flache Mulde, darin steht bei Regen das Wasser
    y = y - 0.30 * np.exp(-(((x + 0.6) / 2.6) ** 2 + ((z - 3.4) / 1.5) ** 2))
    # Schutt und Erde haben sich an die Mauer gelegt
    return y + 0.26 * np.exp(-((z / 0.8) ** 2)) * st(6.5, 4.5, np.abs(x))


def boden():
    a = np.arange(-HALB, HALB + 1e-3, RASTER, np.float32)
    n = len(a)
    x, z = np.meshgrid(a, a, indexing="ij")
    y = hoehe(x, z).astype(np.float32)
    with open(os.path.join(ZIEL, "stoffe.hgt"), "wb") as f:
        f.write(struct.pack("<4sIff", b"SKHF", n, -HALB, RASTER) + y.astype("<f4").tobytes())
    gx, gz = np.gradient(y, RASTER)
    nrm = np.stack([-gx, np.ones_like(y), -gz], -1).reshape(-1, 3)
    p = np.stack([x, y, z], -1).reshape(-1, 3)
    i = np.arange(n * n).reshape(n, n)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    tris = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    r = np.stack([p[:, 0], 0 * p[:, 0], p[:, 2]], -1)
    # Kahle Erde auf dem Pfad durch die Lücke, Moos im Schatten der Mauer
    pfad = st(1.5, 0.5, np.abs(p[:, 0] - 1.9 - 0.5 * np.sin(p[:, 2] * 0.35)) + 0.5 * fbm(r, 0.9))
    moos = np.clip(0.55 * st(7, 1, np.abs(p[:, 2] + 1.5)) + 0.7 * fbm(r, 0.35), 0, 1)
    col = np.stack([np.ones(len(p)), pfad, moos * (1 - pfad), np.zeros(len(p))], -1)
    write(os.path.join(ZIEL, "models", "stoffe_boden.skraw"), [Part("stoffe_boden", p, nrm, tris, col=col)])


def quader(m=7):
    """Gitter auf einem Würfel -1..1, je Seite eigene Ecken"""
    a = np.linspace(-1, 1, m)
    u, v = [k.ravel() for k in np.meshgrid(a, a, indexing="ij")]
    i = np.arange(m * m).reshape(m, m)
    f = np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 4)
    f = np.concatenate([f[:, [0, 1, 2]], f[:, [0, 2, 3]]])
    pos, tris = [], []
    for k in range(3):
        for s in (-1, 1):
            p = np.empty((m * m, 3))
            p[:, k], p[:, (k + 1) % 3], p[:, (k + 2) % 3] = s, u, v
            tris.append((f if s > 0 else f[:, ::-1]) + len(pos) * m * m)
            pos.append(p)
    return np.concatenate(pos), np.concatenate(tris)


WUERFEL = quader()


def stein(mitte, halb, dreh, nr, rund=0.2):
    """Behauener Stein: Kanten gebrochen, Flächen uneben. Farbe: R Verdeckung, B Kante"""
    w, tris = WUERFEL
    halb = np.asarray(halb, float)
    r = min(halb) * rund
    p = w * halb
    kern = np.clip(p, -(halb - r), halb - r)
    d = p - kern
    n = d / np.linalg.norm(d, axis=1)[:, None].clip(1e-9)
    kante = np.clip((np.abs(d) > r * 0.25).sum(1) - 1, 0, 2) / 2
    p = kern + n * r
    ort = p + nr * 3.7
    p = p + n * (0.020 * fbm(ort, 2.2)[:, None] + 0.008 * fbm(ort, 8)[:, None])
    p = p - n * (kante * 0.03 * np.clip(fbm(ort, 3.1) + 0.2, 0, 1))[:, None]
    c, s = np.cos(dreh), np.sin(dreh)
    rx = np.array([[1, 0, 0], [0, c[0], -s[0]], [0, s[0], c[0]]])
    ry = np.array([[c[1], 0, s[1]], [0, 1, 0], [-s[1], 0, c[1]]])
    rz = np.array([[c[2], -s[2], 0], [s[2], c[2], 0], [0, 0, 1]])
    m = ry @ rx @ rz
    p, n = p @ m.T, n @ m.T
    ton = RNG.uniform(0.35, 0.65)
    col = np.stack([0 * kante + 1, 0 * kante, np.clip(ton + 0.4 * kante, 0, 1), 0 * kante], -1)
    return p + mitte, n, tris, col


def krone(s):
    """Höhe der verfallenen Mauer an der Stelle s in Metern vom linken Ende"""
    p = np.array([[s * 1.0, 0.0, 3.3]])
    h = 2.5 + 0.9 * float(fbm(p, 0.35)[0]) - 0.085 * abs(s - 3.4) ** 1.35
    luecke = float(st(0.55, 1.25, np.float64(abs(s - 7.9))))
    return max(h, 0.4) * (0.10 + 0.90 * luecke)


def reihe(teile, ab, richtung, laenge, dicke=0.56, hoch=krone):
    """Mauer aus Lagen, Fugen versetzt. `richtung`: Winkel um die Hochachse"""
    c, s = np.cos(richtung), np.sin(richtung)
    y, lage = -0.35, 0
    while y < 3.4:
        h = RNG.uniform(0.20, 0.31)
        x = -RNG.uniform(0, 0.4)
        while x < laenge:
            b = RNG.uniform(0.32, 0.72)
            m = x + b / 2
            oben = hoch(m)
            if y + h * 0.6 < oben and m < laenge + 0.1:
                rand = oben - y - h < 0.35
                w = RNG.normal(0, 0.05 if rand else 0.013, 3)
                q = np.array([m, y + h / 2, RNG.normal(0, 0.015)])
                ort = np.array([ab[0] + q[0] * c + q[2] * s, q[1], ab[1] - q[0] * s + q[2] * c])
                w[1] += richtung
                teile.append(stein(ort, (b / 2 - 0.007, h / 2 - 0.006, dicke / 2), w, len(teile)))
            x += b
        y += h
        lage += 1


def netz(teile, name, mat):
    ab, p, n, t, c = 0, [], [], [], []
    for a, b, d, e in teile:
        p.append(a), n.append(b), t.append(d + ab), c.append(e)
        ab += len(a)
    p, c = np.concatenate(p), np.concatenate(c)
    # Verdeckung: in den Fugen und unten dunkler
    c[:, 0] = np.clip(1 - 0.55 * (c[:, 2] > 0.80) * 0.7, 0, 1)
    write(os.path.join(ZIEL, "models", name + ".skraw"), [Part(mat, p, np.concatenate(n), np.concatenate(t), col=c)])


def mauer():
    vorn = []
    reihe(vorn, (-6.0, 0.0), 0.0, 11.5)
    reihe(vorn, (-6.0, 0.3), np.pi / 2, 5.0, hoch=lambda s: 2.6 - 0.42 * s + 0.4 * float(fbm([[s, 5, 1]], 0.6)[0]))
    netz(vorn, "stoffe_mauer", "stoffe_mauer")
    netz(vorn, "stoffe_mauer_alt", "stoffe_mauer_alt")
    for k in range(4):
        h = RNG.uniform([0.16, 0.10, 0.14], [0.34, 0.17, 0.26])
        netz([stein(np.zeros(3), h, np.zeros(3), 900 + k, 0.35)], f"stoffe_stein{k}", "stoffe_mauer")


if __name__ == "__main__":
    os.makedirs(os.path.join(ZIEL, "models"), exist_ok=True)
    boden()
    mauer()
