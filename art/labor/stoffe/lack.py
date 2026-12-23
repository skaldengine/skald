"""Die Laborszene `stoffe_lack`: glatte Formen wie die Musterkörper, an denen Autohersteller Lacke beurteilen, vor einer
Halle mit geraden Kanten und Lichtbändern, die sich darin spiegeln.
python art/labor/stoffe/lack.py schreibt nach games/labor/models/ (unversioniert)
Texturen, ebenso unversioniert:
skald --game labor material new stoffe_platten --like concrete_panels --wear 0.55
skald --game labor material new stoffe_putz --like plaster --wear 0.6"""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bauen import ZIEL, Part, quader, st, write  # noqa: E402


def ort(t, a):
    """Punkt der Form: t von vorn nach hinten 0..1, a rundum 0..2π, 0 = rechts, π/2 = oben"""
    lang = 4.3 * (t - 0.5)
    # Grundriss und Höhe: vorn stumpf, hinten abgeschnitten, dazwischen das Dach
    breit = 0.93 * np.sqrt(np.clip(1 - np.abs(2 * t - 1) ** 5, 0, 1)) * (1 + 0.05 * np.sin(t * 9.5 - 0.6))
    haube = (0.50 + 0.16 * st(0.0, 0.7, t)) * np.sqrt(np.clip(1 - np.abs(2 * t - 1) ** 7, 0, 1))
    dach = 0.50 * st(0.26, 0.52, t) * st(0.99, 0.62, t)
    c, s = np.cos(a), np.sin(a)
    x = breit * np.sign(c) * np.abs(c) ** 0.72
    kuppel = np.exp(-((np.abs(x) / 0.66) ** 5))
    oben = (haube + dach * kuppel) * np.abs(s) ** 0.62
    unten = 0.20 * np.abs(s) ** 0.62
    y = np.where(s >= 0, 0.38 + oben, 0.38 - unten)
    # Sicke entlang der Flanke: eine Falte im Blech, an der das Spiegelbild springt
    falte = np.exp(-(((y - 0.66) / 0.085) ** 2)) * st(0.35, 0.8, np.abs(x)) * st(0.08, 0.2, t) * st(0.94, 0.8, t)
    x = x * (1 - 0.034 * falte)
    return np.stack([x, y, lang], -1)


def form():
    n, m = 260, 360
    t = 0.5 - 0.5 * np.cos(np.linspace(0.012, np.pi - 0.012, n))
    a = np.linspace(0, 2 * np.pi, m)
    tt, aa = np.meshgrid(t, a, indexing="ij")
    p = ort(tt, aa)
    e = 2e-4
    nrm = np.cross(ort(tt, aa + e) - ort(tt, aa - e), ort(tt + e, aa) - ort(tt - e, aa))
    lang = np.linalg.norm(nrm, axis=-1, keepdims=True)
    nrm = np.where(lang > 1e-12, nrm / np.maximum(lang, 1e-12), [0, 1, 0])
    # Nach außen
    aussen = np.sum(nrm * (p - [0, 0.45, 0]), -1, keepdims=True)
    nrm = np.where(np.median(aussen) < 0, -nrm, nrm)
    i = np.arange(n * m).reshape(n, m)
    q = np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 4)
    tris = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    p, nrm = p.reshape(-1, 3), nrm.reshape(-1, 3)
    # Reihenfolge der Ecken passend zur Normale
    f = np.cross(p[tris[:, 1]] - p[tris[:, 0]], p[tris[:, 2]] - p[tris[:, 0]])
    if np.median(np.sum(f * nrm[tris[:, 0]], -1)) < 0:
        tris = tris[:, ::-1]
    col = np.tile([1.0, 0.0, 0.5, 0.0], (len(p), 1))
    uv = np.stack([p[:, 2] / 4.3 + 0.5, p[:, 1] / 1.3], -1)
    # Dunkler Sockel statt Rädern
    s, st_ = quader(3)
    s = s * [0.62, 0.11, 1.5] + [0, 0.11, 0]
    sn = np.repeat(np.repeat(np.eye(3), 2, 0) * np.tile([[-1], [1]], (3, 1)), 9, 0)
    sc = np.tile([1.0, 0.0, 0.5, 0.0], (len(s), 1))
    write(
        os.path.join(ZIEL, "models", "stoffe_form.skraw"),
        [Part("stoffe_lack_rot", p, nrm, tris, uv=uv, col=col), Part("stoffe_sockel", s, sn, st_, col=sc)],
    )


def kasten(mitte, halb):
    p, t = quader(2)
    n = np.repeat(np.repeat(np.eye(3), 2, 0) * np.tile([[-1], [1]], (3, 1)), 4, 0)
    return p * halb + mitte, n, t


def netz(kaesten, mat):
    ab, p, n, t = 0, [], [], []
    for a, b, c in kaesten:
        p.append(a), n.append(b), t.append(c + ab)
        ab += len(a)
    p = np.concatenate(p)
    return Part(mat, p, np.concatenate(n), np.concatenate(t), col=np.tile([1.0, 0.0, 0.5, 0.0], (len(p), 1)))


def halle():
    beton = [kasten([0, 2.1, -7.2], [13, 2.3, 0.2]), kasten([0, 4.5, -4.6], [13, 0.14, 2.8])]
    beton += [kasten([x, 2.1, -2.1], [0.16, 2.3, 0.16]) for x in np.arange(-12, 12.1, 4)]
    licht = [kasten([x, 4.33, z], [1.5, 0.02, 0.07]) for x in np.arange(-10, 10.1, 4) for z in (-3.2, -5.4)]
    write(os.path.join(ZIEL, "models", "stoffe_halle.skraw"), [netz(beton, "stoffe_beton")])
    write(os.path.join(ZIEL, "models", "stoffe_licht.skraw"), [netz(licht, "stoffe_licht")])
    a = np.linspace(-60, 60, 61)
    x, z = np.meshgrid(a, a, indexing="ij")
    p = np.stack([x, 0 * x, z], -1).reshape(-1, 3)
    i = np.arange(61 * 61).reshape(61, 61)
    q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
    boden = Part(
        "stoffe_platz",
        p,
        np.tile([0.0, 1.0, 0.0], (len(p), 1)),
        np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]]),
        col=np.tile([1.0, 0.0, 0.5, 0.0], (len(p), 1)),
    )
    write(os.path.join(ZIEL, "models", "stoffe_platz.skraw"), [boden])


if __name__ == "__main__":
    form()
    halle()
