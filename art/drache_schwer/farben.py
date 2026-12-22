"""Texturen für Schuppen, Bauch, Auge und Schmutz"""

import os

import numpy as np

from .masse import ROH


def texturen():
    """Schuppen und Bauch auf 2048 verkleinern und altern: Elfenbein, Rauchgrau, Schiefer statt Weiß und Hellblau. Dazu
    Schmutz."""
    from PIL import Image
    import textures as X

    lade = lambda n: Image.open(os.path.join(ROH, n + ".png")).convert("RGB").resize((2048, 2048), Image.LANCZOS)
    lin = lambda a: np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
    for n in ("d_schuppe", "d_bauch"):
        for k in ("norm", "orm", "height"):
            b = Image.open(os.path.join(ROH, f"{n}_{k}.png"))
            b.resize((2048, 2048), Image.LANCZOS).save(os.path.join(X.OUT, f"{n}_{k}.png"), compress_level=1)
        a = lin(np.asarray(lade(n + "_base")).astype("f4") / 255)
        g = a.mean(-1, keepdims=True)
        v = np.linspace(0, 1, 2048)[:, None, None]
        T = X.Tile(2048, 5)
        f = T.fbm(9, 6, 0.6, 3)[..., None]
        if n == "d_schuppe":
            zeile = np.clip((v * 4).astype(int), 0, 3)
            farbe = np.array(
                [[0.43, 0.355, 0.245], [0.44, 0.415, 0.36], [0.135, 0.155, 0.17], [0.050, 0.058, 0.066]], "f4"
            )[zeile[:, 0, 0]][:, None]
            a = farbe * (g / 0.62) ** 1.35 * (1 + 0.10 * (a / g.clip(1e-3) - 1)) * (1 + 0.35 * f)
        else:
            a = np.array([0.40, 0.33, 0.235], "f4") * (g / 0.55) ** 1.45 * (1 + 0.3 * f)
        Image.fromarray((np.clip(X.srgb(a), 0, 1) * 255 + 0.5).astype("u1")).save(
            os.path.join(X.OUT, n + "_base.png"), compress_level=1
        )
    # Auge: v = 1 ist die Blickrichtung, u = 0.25 oben. Schlitzpupille, Fasern, dunkler Rand, Äderchen
    T = X.Tile(1024, 4)
    th = (1 - T.v) * np.pi
    al = 2 * np.pi * T.u
    x, y = th * np.cos(al), th * np.sin(al)
    fas = T.fbm((46, 2), 4, 0.6, 2, "ridge")
    q = th / 0.74
    pup = X.st(0.03, -0.02, np.abs(x) - 0.105 * np.sqrt(np.clip(1 - (y / 0.60) ** 2, 0, 1)))
    pup = np.where(np.abs(y) > 0.60, 0, pup)
    iris = X.st(1.02, 0.93, q)
    ader = X.st(0.62, 0.85, T.fbm((14, 5), 6, 0.6, 7, "ridge"))
    c = X.lerp((0.42, 0.36, 0.29), (0.30, 0.05, 0.03), ader * 0.7 * X.st(0.8, 1.6, th))
    ic = X.lerp((0.75, 0.82, 0.62), (0.03, 0.20, 0.30), np.clip(q * 1.05 + 0.35 * fas, 0, 1))
    ic = X.lerp(ic, (0.005, 0.01, 0.012), X.st(0.78, 0.97, q))
    c = X.lerp(c, ic, iris)
    c = X.lerp(c, (0.002, 0.002, 0.003), pup)
    X.save(
        "d_auge",
        T,
        c,
        np.clip(0.5 + 0.1 * fas * iris, 0, 1),
        0.10 + 0.1 * (1 - iris),
        size=0.4,
        depth=0.003,
        ao=0,
        mask=iris * (1 - pup) * X.st(1.0, 0.3, q) * (0.45 + 0.55 * X.rng01(fas)),
    )
    T = X.Tile(1024, 9)
    a = T.fbm(7, 7, 0.62, 1)
    b = T.fbm(40, 4, 0.6, 2, "billow")
    h = X.rng01(a + 0.5 * b)
    col = X.lerp((0.040, 0.033, 0.025), (0.150, 0.122, 0.088), h)
    nass = X.st(0.55, 0.3, h)
    X.save("d_schmutz", T, col, h, 0.80 - 0.38 * nass, size=0.8, depth=0.02)
