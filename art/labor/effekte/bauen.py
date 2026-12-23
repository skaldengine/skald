"""Laborszene „effekte“: Ufer eines Flusses mit brennender Mühle. Nur numpy, unter einer Minute.
-> games/labor/models/effekte_{land,muehle,fackel}.skraw, effekte.hgt, scenes/effekte/pflanzen.toml
python art/labor/effekte/bauen.py"""

import json, os, shutil, struct, sys
import numpy as np

HIER = os.path.dirname(os.path.abspath(__file__))
WURZEL = os.path.dirname(os.path.dirname(os.path.dirname(HIER)))
sys.path[:0] = [os.path.join(WURZEL, "art", "labor", "einstellungen"), os.path.join(WURZEL, "art")]
import maserung, skraw
from formen import drehen, gitter, glatt

ZIEL = os.path.join(WURZEL, "games", "labor")
rng = np.random.default_rng(23)
maserung.DRAUSSEN |= {"effekte_boden", "effekte_stab"}  # nichts davon steht unter einem Dach
MUEHLE = np.array([-7.0, -13.0])


def fluss(x):
    """Mitte des Flusses in z über x"""
    return 1.5 + 4.5 * np.sin(x * 0.045 + 0.4)


def hoehe(x, z):
    h = np.zeros_like(x)
    r = np.random.default_rng(4)
    for lang, stark in ((60, 1.6), (23, 0.7), (9, 0.22), (3.7, 0.07), (1.3, 0.02)):
        for _ in range(5):
            w, ph = r.uniform(0, 2 * np.pi, 2)
            k = 2 * np.pi / lang * r.uniform(0.8, 1.2)
            h += stark / 5**0.5 * np.sin((x * np.cos(w) + z * np.sin(w)) * k + ph)
    d = np.abs(z - fluss(x))
    ufer = np.clip((d - 3.2) / 5.5, 0, 1)
    ufer = ufer * ufer * (3 - 2 * ufer)
    fern = np.clip((d - 14) / 60, 0, 1)
    h = -1.9 + ufer * 2.7 + h * (0.15 + 0.85 * np.clip((d - 8) / 20, 0, 1)) + fern**1.5 * 13
    # Platz der Mühle
    m = np.clip((np.hypot(x - MUEHLE[0], z - MUEHLE[1]) - 5) / 6, 0, 1)
    m = m * m * (3 - 2 * m)
    return h * m + 0.95 * (1 - m)


def land():
    n, schritt = 401, 0.5
    a = -(n // 2) * schritt
    x, z = np.meshgrid(a + np.arange(n) * schritt, a + np.arange(n) * schritt, indexing="ij")
    with open(os.path.join(ZIEL, "effekte.hgt.tmp"), "wb") as f:
        f.write(b"SKHF" + struct.pack("<Iff", n, a, schritt) + hoehe(x, z).astype("<f4").tobytes())
    os.replace(os.path.join(ZIEL, "effekte.hgt.tmp"), os.path.join(ZIEL, "effekte.hgt"))
    e = np.concatenate([np.arange(-98, -34, 1.0), np.arange(-34, 34, 0.25), np.arange(34, 98.1, 1.0)])
    px, pz = np.meshgrid(e, e, indexing="ij")
    pos = np.stack([px, hoehe(px, pz), pz], -1)
    t = gitter(pos)[:, ::-1]
    pos = pos.reshape(-1, 3)
    c = np.tile(np.array([1, 0, 0, 0], float), (len(pos), 1))
    d = np.abs(pos[:, 2] - fluss(pos[:, 0]))
    c[:, 1] = np.clip(1.25 - (d - 3.6) / 3.2, 0, 1)  # Kies am Wasser
    m = np.hypot(pos[:, 0] - MUEHLE[0], pos[:, 2] - MUEHLE[1])
    c[:, 2] = np.clip(1.2 - (m - 3.2) / 3.5, 0, 1) * (1 - c[:, 1])  # verbrannter Boden
    teil = skraw.Part("effekte_boden", pos, glatt(pos, t), t, col=c)
    skraw.write(os.path.join(ZIEL, "models", "effekte_land.skraw"), [teil])


def muehle():
    """Dieselbe Mühle wie in „szenen“, statt der Schneedecke angekohltes Stroh"""
    neu = {"szenen_schneedecke": "effekte_kohle", "szenen_balken": "effekte_balken"}
    ziel = os.path.join(ZIEL, "models", "effekte_muehle.skraw")
    with open(os.path.join(ZIEL, "models", "szenen_muehle.skraw"), "rb") as f:
        marke = f.read(4)
        kopf = json.loads(f.read(struct.unpack("<I", f.read(4))[0]))
        kopf["materials"] = [neu.get(m, m) for m in kopf["materials"]]
        b = json.dumps(kopf).encode()
        b += b" " * (-len(b) % 4)
        with open(ziel + ".tmp", "wb") as z:
            z.write(marke + struct.pack("<I", len(b)) + b)
            shutil.copyfileobj(f, z)
    os.replace(ziel + ".tmp", ziel)


def fackel():
    stab = drehen([(0, 0), (0.022, 0), (0.026, 0.3), (0.024, 0.9), (0.03, 1.42), (0.0, 1.43)], 14)
    kopf = drehen([(0.03, 1.36), (0.058, 1.4), (0.066, 1.47), (0.06, 1.53), (0.068, 1.6), (0.05, 1.68), (0, 1.7)], 22)
    teile = []
    for stoff, (p, n, t), rau in (("effekte_stab", stab, 0.003), ("effekte_kohle", kopf, 0.012)):
        p = p + n * rng.normal(0, rau, (len(p), 1))
        teile.append(skraw.Part(stoff, p, glatt(p, t), t, uv=p[:, [0, 1]]))
    skraw.write(os.path.join(ZIEL, "models", "effekte_fackel.skraw"), teile)


def pflanzen():
    zeilen = ["# Written by art/labor/effekte/bauen.py\n"]

    def reihe(modell, anzahl, weit, groesse, nah, mehr=""):
        out = []
        while len(out) < anzahl:
            x, z = rng.uniform(-weit, weit), rng.uniform(-weit, weit)
            d, m = abs(z - fluss(x)), np.hypot(x - MUEHLE[0], z - MUEHLE[1])
            if d < nah or m < 5.4 or (abs(x - 5) < 3 and 6 < z < 30):
                continue
            s = rng.uniform(*groesse)
            out.append(f"{x:.2f} 0 {z:.2f} {rng.uniform(0, 360):.0f} 0 0 {s:.2f}")
        zeilen.append(f'[[place]]\nmodel = "{modell}"\nground = true\n{mehr}rows = """\n' + "\n".join(out) + '\n"""\n')

    for i in range(4):
        reihe(f"vierbeiner_wiese{i}", 420, 26, (0.8, 1.5), 6.4)
    for i in range(2):
        reihe(f"story_pine{i}", 13, 70, (0.9, 1.7), 17)
    for i in range(3):
        reihe(f"story_rock{i}", 9, 34, (0.25, 0.8), 3.6)
    os.makedirs(os.path.join(ZIEL, "scenes", "effekte"), exist_ok=True)
    with open(os.path.join(ZIEL, "scenes", "effekte", "pflanzen.toml"), "w", encoding="utf8", newline="\n") as f:
        f.write("".join(zeilen))


if __name__ == "__main__":
    for tun in (land, muehle, fackel, pflanzen):
        tun()
        print(tun.__name__, flush=True)
