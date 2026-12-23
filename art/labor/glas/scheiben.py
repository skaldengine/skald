"""Kirchenfenster als Textur: Jeder Punkt gehört zu einem Stück Glas, wo zwei Stücke sich treffen, liegt Blei.
base: Farbe des Lichts dahinter, norm: gewelltes Glas und runde Bleiruten, orm: Metall = Blei."""

import os

import numpy as np
from formen import ZIEL
from PIL import Image
from scipy import ndimage as nd

# Mittelalterliche Farben, so wie Licht durch sie fällt (linear)
RUBIN, KOBALT, SMARAGD, GOLD = (0.62, 0.012, 0.010), (0.015, 0.060, 0.60), (0.02, 0.36, 0.09), (0.86, 0.43, 0.035)
PURPUR, HELL, HIMMEL, ROSE = (0.26, 0.015, 0.23), (0.80, 0.76, 0.60), (0.12, 0.38, 0.72), (0.74, 0.27, 0.20)


class Bild:
    def __init__(s, w, h, breite, hoehe, seed):
        """w, h: Bildpunkte, breite, hoehe: Meter"""
        s.w, s.h, s.m, s.my = w, h, breite / w, hoehe / h
        y, x = np.mgrid[0:h, 0:w]
        s.x, s.y = (x + 0.5) * s.m - breite / 2, (h - y - 0.5) * s.my
        s.id = np.zeros((h, w), np.int64)
        s.farbe = np.zeros((h, w, 3), np.float32)
        s.rng = np.random.RandomState(seed)
        s.strich = np.zeros((h, w), np.float32)

    def stueck(s, maske, nummer, farbe):
        """maske einfärben. nummer: je Punkt eine Nummer, damit benachbarte Stücke Blei bekommen"""
        nummer = np.broadcast_to(np.asarray(nummer), maske.shape)
        s.id[maske] = (nummer[maske].astype(np.int64) * 7919 + s.rng.randint(1, 1 << 40, dtype=np.int64)) & (
            (1 << 50) - 1
        )
        f = farbe(nummer) if callable(farbe) else np.broadcast_to(np.array(farbe, np.float32), maske.shape + (3,))
        s.farbe[maske] = f[maske]

    def palette(s, farben):
        t = np.array([farben[k] for k in s.rng.randint(0, len(farben), 4096)], np.float32)
        return lambda n: t[(n.astype(np.int64) * 2654435761 >> 7) & 4095]

    def fertig(s, name, blei=0.0045):
        """Blei ziehen, Glas ungleich machen, schreiben"""
        k = np.zeros((s.h, s.w), bool)
        k[:, 1:] |= s.id[:, 1:] != s.id[:, :-1]
        k[1:] |= s.id[1:] != s.id[:-1]
        d = nd.distance_transform_edt(~k, sampling=(s.my, s.m))
        _, dicht = np.unique(s.id, return_inverse=True)
        je = s.rng.uniform(0.55, 1.25, dicht.max() + 1)[dicht].reshape(s.id.shape)
        r = lambda g, a: nd.gaussian_filter(s.rng.standard_normal((s.h, s.w)), g, mode="wrap") * g * a
        wolke = r(24, 0.55) + r(7, 0.18)
        zug = nd.gaussian_filter1d(nd.gaussian_filter1d(s.rng.standard_normal((s.h, s.w)), 34, 0), 2.2, 1) * 6
        hell = je * np.clip(1 + 0.30 * wolke + 0.10 * zug, 0.3, 1.7)
        # Am Blei sammelt sich Schmutz, dort ist es dunkler
        rand = np.clip((d - blei) / 0.012, 0, 1)
        c = s.farbe * (hell * (0.45 + 0.55 * rand))[..., None]
        c = c * (1 - 0.92 * np.clip(s.strich, 0, 1))[..., None]
        metall = np.clip((blei - d) / (s.m * 1.2) + 0.5, 0, 1)
        blasen = (s.rng.uniform(size=(s.h, s.w)) > 0.99985).astype(np.float32)
        blasen = nd.gaussian_filter(blasen, 1.3) * 9
        hoch = np.where(d < blei, np.sqrt(np.clip(1 - (d / blei) ** 2, 0, 1)) * 0.0035, 0)
        hoch = hoch + (1 - metall) * (0.0016 * wolke + 0.00035 * zug + 0.0006 * blasen)
        gy, gx = np.gradient(hoch, s.my, s.m)
        n = np.stack([-gx, gy, np.ones_like(gx)], -1)
        n /= np.linalg.norm(n, axis=-1, keepdims=True)
        c = np.where(metall[..., None] > 0.5, 0.06, c).clip(0, 1)
        c = np.where(c < 0.0031308, c * 12.92, 1.055 * c.clip(1e-6) ** (1 / 2.4) - 0.055)
        orm = np.stack([np.ones_like(d), 0.05 + 0.5 * metall + 0.10 * (1 - rand), metall], -1)
        z = os.path.join(ZIEL, "textures")
        b8 = lambda a: (a.clip(0, 1) * 255 + 0.5).astype(np.uint8)
        for k2, a in (
            ("base", c),
            ("norm", n * 0.5 + 0.5),
            ("orm", orm),
            ("height", np.repeat(metall[..., None], 3, -1)),
        ):
            Image.fromarray(b8(a)).save(os.path.join(z, f"glas_{name}_{k2}.png"))
        print(name, len(np.unique(dicht)), "Stücke", flush=True)


def ring(b, cx, cy, radien, teile, farben, dreh=0.0):
    """Konzentrische Ringe aus Keilen. radien von innen nach außen"""
    x, y = b.x - cx, b.y - cy
    r, a = np.hypot(x, y), np.arctan2(y, x) / (2 * np.pi)
    for k in range(len(radien) - 1):
        m = (r >= radien[k]) & (r < radien[k + 1])
        n = np.floor((a + dreh / max(teile[k], 1) + 1) * teile[k]).astype(np.int64) % max(teile[k], 1)
        f = farben[k]
        b.stueck(m, n, (lambda n, f=f: np.array(f, np.float32)[n % len(f)]) if isinstance(f[0], tuple) else f)


def bluete(b, cx, cy, r, blaetter, innen, aussen, kern=GOLD):
    """Vielpass: Blütenblätter in einem Kreis"""
    x, y = b.x - cx, b.y - cy
    q, a = np.hypot(x, y), np.arctan2(y, x)
    b.stueck(q < r, np.floor((a / (2 * np.pi) + 1) * blaetter + 0.5).astype(np.int64) % blaetter, aussen)
    w = np.abs(np.cos(a * blaetter / 2))
    m = q < r * (0.34 + 0.58 * w**0.7)
    b.stueck(m, np.floor((a / (2 * np.pi) + 1) * blaetter + 0.5).astype(np.int64) % blaetter, innen)
    b.stueck(q < r * 0.30, 0, kern)
    # Aufgemalte Adern
    ader = np.abs(((a * blaetter / (2 * np.pi)) % 1) - 0.0)
    ader = np.minimum(ader, 1 - ader) * q * 2 * np.pi / blaetter
    b.strich = np.maximum(b.strich, m * (q > r * 0.36) * np.clip(1.6 - ader / 0.0016, 0, 1) * 0.8)


def lanzette(name, seed, grund, akzent):
    """Spitzbogenfenster 1,4 m × 4,2 m: Rand aus Rechtecken, Rautengrund, fünf Medaillons"""
    W, H = 1.4, 4.2
    b = Bild(1024, 2048, W, H, seed)
    # Rautengrund
    u, v = b.x / 0.115 + b.y / 0.17, -b.x / 0.115 + b.y / 0.17
    i, j = np.floor(u).astype(np.int64), np.floor(v).astype(np.int64)
    b.stueck(np.ones_like(b.x, bool), i * 131 + j, b.palette(grund))
    m = np.hypot(((u % 1) - 0.5) * 0.115, ((v % 1) - 0.5) * 0.115) < 0.019
    b.stueck(m, i * 131 + j + 77777, akzent[0])
    # Rand folgt dem Bogen
    oben = H - 1.094
    R = W / 2 * 1.72
    k = np.where(b.y > oben, R - np.hypot(np.abs(b.x) + R - W / 2, b.y - oben), W / 2 - np.abs(b.x))
    k = np.minimum(k, b.y)
    lauf = np.where(b.y > oben, oben + np.arctan2(b.y - oben, np.abs(b.x) + R - W / 2) * R, b.y)
    lauf = np.where((b.y < 0.105) & (np.abs(b.x) < W / 2 - 0.105), b.x + 40, lauf) + (b.x > 0) * 20
    s = np.floor(lauf / 0.092).astype(np.int64)
    b.stueck(k < 0.105, 5, HELL)
    b.stueck((k < 0.092) & (k > 0.030), s, lambda n: np.array([akzent[1], akzent[2]], np.float32)[n % 2])
    b.stueck(k < 0.030, 6 + s // 3, akzent[3])
    # Medaillons
    for n, y in enumerate((0.62, 1.36, 2.10, 2.84)):
        ring(
            b,
            0,
            y,
            (0, 0.205, 0.232, 0.292, 0.312),
            (1, 40, 16, 1),
            (grund[0], HELL, (akzent[1], akzent[2], akzent[0], akzent[2]), HELL),
        )
        bluete(b, 0, y, 0.205, (8, 6, 12, 5)[n], akzent[n % 2 + 1], grund[(n + 1) % len(grund)])
        for x in (-1, 1):
            ring(b, x * 0.47, y + 0.37, (0, 0.030, 0.072, 0.086), (1, 6, 1), (akzent[0], (akzent[2], HELL), akzent[3]))
    ring(b, 0, 3.46, (0, 0.05, 0.13, 0.15, 0.20), (1, 8, 24, 1), (GOLD, (akzent[1], HELL), HELL, akzent[2]))
    # Windeisen tragen die Scheiben
    for y in np.arange(0.99, H, 0.74):
        b.stueck(np.abs(b.y - y) < 0.007, 1, (0.02, 0.02, 0.02))
    b.fertig(name)


def rose():
    """Rosenfenster, 3,4 m"""
    b = Bild(2048, 2048, 3.4, 3.4, 11)
    b.y = b.y - 1.7
    x, y = b.x, b.y
    r, a = np.hypot(x, y), np.arctan2(y, x) / (2 * np.pi) + 1
    b.stueck(
        np.ones_like(x, bool),
        np.floor(a * 48).astype(np.int64) + 100 * np.floor(r / 0.13).astype(np.int64),
        b.palette([KOBALT, KOBALT, HIMMEL, PURPUR]),
    )
    ring(
        b,
        0,
        0,
        (1.36, 1.42, 1.56, 1.60, 1.72),
        (96, 48, 1, 36),
        ((GOLD, HELL), (RUBIN, KOBALT, SMARAGD), HELL, (KOBALT, RUBIN)),
    )
    for k in range(12):
        w = 2 * np.pi * (k + 0.5) / 12
        c, s = np.cos(w), np.sin(w)
        l, q = x * c + y * s, -x * s + y * c
        # Blatt: Tropfen vom Kern nach außen
        t = np.clip((l - 0.36) / 0.72, 0, 1)
        breit = 0.175 * np.sin(np.pi * t**0.8) ** 0.75
        m = (l > 0.36) & (l < 1.08) & (np.abs(q) < breit)
        b.stueck(m, np.floor(l / 0.12).astype(np.int64) * 2 + (q > 0), (RUBIN if k % 2 else SMARAGD))
        b.stueck(m & (np.abs(q) < breit * 0.55), np.floor(l / 0.12).astype(np.int64), GOLD if k % 2 else ROSE)
        ring(b, 1.20 * c, 1.20 * s, (0, 0.045, 0.10, 0.125), (1, 6, 1), (HELL, (KOBALT, GOLD), RUBIN), k * 0.5)
        w = 2 * np.pi * k / 12
        ring(b, 0.98 * np.cos(w), 0.98 * np.sin(w), (0, 0.03, 0.075, 0.09), (1, 5, 1), (GOLD, (PURPUR, HIMMEL), HELL))
    ring(b, 0, 0, (0, 0.24, 0.265, 0.34, 0.365), (1, 24, 24, 1), (KOBALT, HELL, (RUBIN, GOLD), HELL))
    bluete(b, 0, 0, 0.24, 12, HELL, KOBALT, GOLD)
    b.fertig("rose", 0.0052)


def alle():
    lanzette("fenster0", 3, (KOBALT, KOBALT, HIMMEL), (GOLD, RUBIN, SMARAGD, RUBIN))
    lanzette("fenster1", 4, (RUBIN, RUBIN, ROSE, PURPUR), (HELL, KOBALT, GOLD, KOBALT))
    lanzette("fenster2", 5, (SMARAGD, HIMMEL, SMARAGD), (GOLD, PURPUR, RUBIN, KOBALT))
    rose()
