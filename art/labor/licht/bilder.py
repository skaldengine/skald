"""Projektorbilder und ein Lichtprofil für die Lichtszene, alles gerechnet.
python art/labor/licht/bilder.py"""

import os
import numpy as np
from PIL import Image, ImageFilter

ZIEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "games", "labor", "lights")
N = 1024


def rose():
    """Fensterrose aus farbigem Glas: Kränze aus Blättern, dazwischen Blei"""
    s = 2
    y, x = np.mgrid[0 : N * s, 0 : N * s] / (N * s / 2) - 1
    r, w = np.hypot(x, y), np.arctan2(y, x)
    glas = np.zeros((N * s, N * s, 3))
    blei = np.zeros_like(r)
    farben = np.array(
        [
            [0.95, 0.10, 0.05],
            [0.06, 0.16, 0.95],
            [1.0, 0.55, 0.06],
            [0.05, 0.62, 0.35],
            [0.55, 0.08, 0.75],
            [1, 0.86, 0.55],
        ]
    )
    zufall = np.random.default_rng(2)

    def kranz(r0, r1, n, versatz, wahl):
        nonlocal glas, blei
        k = (w / (2 * np.pi) * n + versatz) % n
        i, f = np.floor(k).astype(int), k % 1 - 0.5
        m = (r > r0) & (r < r1)
        t = (r - r0) / (r1 - r0)
        breite = np.sqrt(np.clip(1 - (2 * t - 1) ** 2, 0, 1)) * 0.46  # ein Blatt je Feld
        innen = np.abs(f) < breite
        hell = zufall.uniform(0.75, 1.0, n)[i][..., None]
        a, b = farben[wahl[0]], farben[wahl[1]]
        c = np.where(innen[..., None], np.where((i % 2 == 0)[..., None], a, b), farben[wahl[2]]) * hell
        glas = np.where(m[..., None], c, glas)
        rand = np.abs(np.abs(f) - breite) * 2 * np.pi * r / n
        blei = np.maximum(blei, m * (rand < 0.007))
        blei = np.maximum(blei, m * (np.abs(np.abs(f) - 0.5) * 2 * np.pi * r / n < 0.006))
        for q in (r0, r1):
            blei = np.maximum(blei, np.abs(r - q) < 0.009)

    kranz(0.0, 0.16, 6, 0, (2, 5, 0))
    kranz(0.16, 0.44, 12, 0.5, (1, 0, 2))
    kranz(0.44, 0.60, 24, 0, (3, 2, 1))
    kranz(0.60, 0.93, 12, 0, (0, 1, 4))
    glas[r > 0.93] = 0
    korn = np.array(
        Image.fromarray((zufall.uniform(0, 1, (N // 8, N // 8)) * 255).astype(np.uint8)).resize((N * s, N * s), 3)
    )
    glas *= 0.78 + 0.22 * (korn / 255)[..., None]
    glas[blei > 0] = 0
    b = (np.clip(glas, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8)
    Image.fromarray(b).resize((N, N), 3).filter(ImageFilter.GaussianBlur(0.8)).save(
        os.path.join(ZIEL, "licht_rose.png")
    )


def laub():
    """Schatten von Zweigen: helle Flecken mit weichem Rand"""
    r = np.random.default_rng(7)
    b = Image.new("L", (N, N), 255)
    from PIL import ImageDraw

    d = ImageDraw.Draw(b)
    for _ in range(26):
        x, y, w = r.uniform(0, N), r.uniform(0, N), r.uniform(0, 2 * np.pi)
        for _ in range(40):
            x, y, w = x + np.cos(w) * 13, y + np.sin(w) * 13, w + r.normal(0, 0.16)
            a, l = w + r.choice([-1, 1]) * r.uniform(0.5, 1.2), r.uniform(26, 58)
            p = [
                (x + np.cos(a) * l * t + np.cos(a + 1.57) * l * q, y + np.sin(a) * l * t + np.sin(a + 1.57) * l * q)
                for t, q in ((0, 0), (0.3, 0.2), (0.7, 0.16), (1, 0), (0.7, -0.16), (0.3, -0.2))
            ]
            d.polygon(p, fill=0)
            d.line([(x, y), (x + np.cos(w) * 14, y + np.sin(w) * 14)], fill=0, width=5)
    b.filter(ImageFilter.GaussianBlur(3)).convert("RGB").save(os.path.join(ZIEL, "licht_laub.png"))


def fluter():
    """Profil eines Wandfluters: enger heller Kern, zwei breite Flügel. Format LM-63"""
    v, h = np.arange(0, 181, 5), np.arange(0, 91, 15)
    z = []
    for a in h:
        q = np.cos(np.radians(a)) ** 2
        kern = np.exp(-((v / 9.0) ** 2)) * 2600
        flug = np.exp(-(((v - 42) / 15.0) ** 2)) * (400 + 1400 * q) + 260 * np.exp(-((v / 34.0) ** 2))
        ring = 420 * np.exp(-(((v - 21) / 3.2) ** 2))
        z.append(np.where(v < 90, kern + flug + ring, 0))
    t = "IESNA:LM-63-2002\n[TEST] calculated, no real luminaire\n[MANUFAC] Skald\nTILT=NONE\n"
    t += f"1 -1 1 {len(v)} {len(h)} 1 2 0.1 0.1 0\n1 1 60\n"
    zeile = lambda r: "\n".join(" ".join(f"{x:g}" for x in r[i : i + 10]) for i in range(0, len(r), 10)) + "\n"
    t += zeile(v) + zeile(h) + "".join(zeile(np.round(r, 1)) for r in z)
    open(os.path.join(ZIEL, "licht_fluter.ies"), "w").write(t)


if __name__ == "__main__":
    os.makedirs(ZIEL, exist_ok=True)
    rose()
    laub()
    fluter()
