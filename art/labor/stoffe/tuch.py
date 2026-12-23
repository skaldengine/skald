"""Die Laborszene `stoffe_tuch`: Tücher über runden Tischen, Stoffballen und Beete für die Ackerflächen.
python art/labor/stoffe/tuch.py schreibt nach games/labor/models/ (unversioniert), Boden und Halle: lack.py
Texturen, ebenso unversioniert:
skald --game labor material new stoffe_strick --like knit --color 0.45,0.36,0.22
skald --game labor material new stoffe_furchen --like furrows
skald --game labor material new stoffe_aehren --like grain
skald --game labor material new stoffe_saat --like sprouts
skald --game labor material new stoffe_stoppeln --like stubble"""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from abrieb import gitter, modell  # noqa: E402
from bauen import fbm, st  # noqa: E402

TISCH, HOCH, KNICK = 0.40, 0.84, 0.035


def umfang(a, tief):
    """Halbmesser des hängenden Tuchs `tief` Meter unter der Tischkante: Es wirft nach unten immer tiefere Falten"""
    welle = np.cos(9 * a + 1.3 * np.sin(2 * a) + 0.8 * np.sin(3 * a + 1))
    return TISCH + KNICK + 0.05 * tief + 0.085 * st(0, 0.65, tief) * (0.35 + welle)


def tuch_ort(s, a):
    """s: Weg von der Mitte über die Kante zum Saum in Metern"""
    bogen = np.clip((s - TISCH) / KNICK, 0, np.pi / 2)
    tief = np.maximum(s - TISCH - KNICK * np.pi / 2, 0)
    r = np.where(s < TISCH, s, np.where(tief > 0, umfang(a, tief), TISCH + KNICK * np.sin(bogen)))
    y = HOCH - KNICK * (1 - np.cos(bogen)) - tief
    return np.stack([r * np.cos(a), y, r * np.sin(a)], -1)


def flaeche(ort, u, v, e=1e-4):
    """Ecken, Normalen und Dreiecke einer Fläche aus einer Formel. Normalen zeigen nach außen"""
    uu, vv = np.meshgrid(u, v, indexing="ij")
    p = ort(uu, vv)
    n = np.cross(ort(uu, vv + e) - ort(uu, vv - e), ort(uu + e, vv) - ort(uu - e, vv)).reshape(-1, 3)
    p = p.reshape(-1, 3)
    n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
    if np.median(np.sum(n * (p - [0, 0.4, 0]), 1)) < 0:
        n = -n
    return p, n, gitter(len(u), len(v))


def tuch():
    s = np.concatenate([np.linspace(0.004, TISCH, 24), np.linspace(TISCH, 1.26, 96)[1:]])
    p, n, t = flaeche(tuch_ort, s, np.linspace(0, 2 * np.pi, 361))

    def feld(q):
        a, r = np.arctan2(q[:, 2], q[:, 0]), np.hypot(q[:, 0], q[:, 2])
        return np.maximum(0.6 * (r - umfang(a, np.maximum(HOCH - KNICK - q[:, 1], 0))), q[:, 1] - HOCH)

    return [(p, n, t, feld)]


def rolle(radius=0.15, hoch=1.25, rund=0.03):
    """Ein stehender Ballen: glatt, seine Falten kommen allein aus dem Material"""

    def ort(s, a):
        gerade = hoch - rund
        bogen = np.clip((s - gerade) / rund, 0, np.pi / 2)
        r = radius - rund * (1 - np.cos(bogen)) - np.maximum(s - gerade - rund * np.pi / 2, 0)
        return np.stack([r * np.cos(a), np.minimum(s, gerade) + rund * np.sin(bogen), r * np.sin(a)], -1)

    oben = hoch - rund + rund * np.pi / 2 + radius - rund
    p, n, t = flaeche(ort, np.linspace(0, oben - 0.002, 120), np.linspace(0, 2 * np.pi, 97))
    return [(p, n, t, lambda q: np.maximum(np.hypot(q[:, 0], q[:, 2]) - radius, q[:, 1] - hoch))]


def beet(breit=2.0, tief=1.8):
    """Ein Stück Acker, zur Mitte leicht gewölbt. Der Rand steckt im Boden, sonst sähe man unter das Relief"""

    def ort(x, z):
        rand = np.minimum(breit - np.abs(x), tief - np.abs(z))
        p = np.stack([x, 0 * x, z], -1)
        y = -0.24 + 0.26 * st(0, 0.30, rand) + 0.10 * st(0.2, 1.8, rand)
        return p + np.stack([0 * x, y + 0.03 * fbm(p.reshape(-1, 3), 0.6).reshape(x.shape), 0 * x], -1)

    u, v = np.linspace(-breit, breit, 81), np.linspace(-tief, tief, 73)
    p, n, t = flaeche(ort, u, v, 2e-3)
    n = np.where(n[:, 1:2] < 0, -n, n)
    return [(p, n, t, lambda q: np.ones(len(q)))]


if __name__ == "__main__":
    modell("stoffe_tuch", tuch(), "stoffe_wolle")
    modell("stoffe_rolle", rolle(), "stoffe_wolle")
    modell("stoffe_beet", beet(), "stoffe_furchen")
