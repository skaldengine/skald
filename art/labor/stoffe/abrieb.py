"""Die Laborszene `stoffe_abrieb`: Kisten, Fässer und Träger aus lackiertem Blech, an denen der Lack an den Kanten ab ist.
python art/labor/stoffe/abrieb.py schreibt nach games/labor/models/ (unversioniert)
Texturen, ebenso unversioniert:
skald --game labor material new stoffe_anstrich --like metal_painted --wear 0 --color 0.5,0.5,0.5
skald --game labor material new stoffe_rost --like steel_rusty --wear 0.9
skald --game labor material new stoffe_stahl --like steel_brushed --wear 0.5
skald --game labor material new stoffe_estrich --like concrete --wear 0.6"""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bauen import ZIEL, Part, fbm, write  # noqa: E402


def gitter(a, b):
    """Dreiecke eines Gitters aus a × b Ecken"""
    i = np.arange(a * b).reshape(a, b)
    q = np.stack([i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]], -1).reshape(-1, 4)
    return np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])


def balken(mitte, halb, r=0.010):
    """Quader mit runden Kanten: Ecken, Normalen, Dreiecke und sein Abstandsfeld"""
    mitte, halb = np.asarray(mitte, float), np.asarray(halb, float)
    # Dicht in der Rundung, in der Fläche alle 6 cm
    achse = []
    for h in halb:
        rand = h - r + r * np.linspace(0, 1, 4)
        achse.append(np.concatenate([-rand[::-1], np.linspace(-(h - r), h - r, max(int(h / 0.03), 2) + 1)[1:-1], rand]))
    pos, tris, ab = [], [], 0
    for k in range(3):
        u, v = achse[(k + 1) % 3], achse[(k + 2) % 3]
        for s in (-1, 1):
            p = np.empty((len(u), len(v), 3))
            p[..., k], p[..., (k + 1) % 3], p[..., (k + 2) % 3] = s * halb[k], u[:, None], v[None]
            t = gitter(len(u), len(v))
            tris.append((t if s > 0 else t[:, ::-1]) + ab)
            pos.append(p.reshape(-1, 3))
            ab += len(pos[-1])
    p = np.concatenate(pos)
    kern = np.clip(p, r - halb, halb - r)
    n = p - kern
    n /= np.linalg.norm(n, axis=1)[:, None]

    def feld(q):
        d = np.abs(q - mitte) - (halb - r)
        return np.linalg.norm(np.maximum(d, 0), axis=1) + np.minimum(d.max(1), 0) - r

    return kern + n * r + mitte, n, np.concatenate(tris), feld


def fass(mitte, radius=0.29, hoch=0.88, rund=72):
    """Blechfass: Sicken, Falz oben und unten, versenkter Deckel"""
    y = np.concatenate([np.linspace(0, 0.03, 7), np.linspace(0.04, hoch - 0.04, 90), np.linspace(hoch - 0.03, hoch, 7)])
    falz = np.exp(-(((y - 0.012) / 0.009) ** 2)) + np.exp(-(((y - hoch + 0.012) / 0.009) ** 2))
    sicke = sum(np.exp(-(((y - hoch * k) / 0.014) ** 2)) for k in (0.34, 0.67))
    r = radius + 0.010 * falz + 0.014 * sicke
    # Oben über den Falz nach innen und hinab auf den Deckel
    innen = np.array([[radius - 0.004, hoch], [radius - 0.012, hoch - 0.004], [radius - 0.016, hoch - 0.020]])
    deckel = np.stack([np.linspace(radius - 0.022, 0.001, 9), np.full(9, hoch - 0.024)], -1)
    prof = np.concatenate([np.stack([r, y], -1), innen, deckel])
    w = np.linspace(0, 2 * np.pi, rund + 1)
    p = np.stack([prof[:, :1] * np.cos(w), np.repeat(prof[:, 1:], rund + 1, 1), prof[:, :1] * np.sin(w)], -1)
    t = np.gradient(prof, axis=0)
    t /= np.linalg.norm(t, axis=1)[:, None]
    n = np.stack([t[:, 1:] * np.cos(w), np.repeat(-t[:, :1], rund + 1, 1), t[:, 1:] * np.sin(w)], -1)

    def feld(q):
        q = q - mitte
        return np.maximum(np.hypot(q[:, 0], q[:, 2]) - radius, np.abs(q[:, 1] - hoch / 2 + 0.012) - hoch / 2 + 0.012)

    return p.reshape(-1, 3) + mitte, n.reshape(-1, 3), gitter(len(prof), rund + 1), feld


def modell(name, teile, mat="stoffe_blech"):
    """Verdeckung aus den Abstandsfeldern aller Teile: Wie viel Luft ist ein Stück über der Fläche?"""
    p, n, t, ab = [], [], [], 0
    for a, b, c, _ in teile:
        f = np.cross(a[c[:, 1]] - a[c[:, 0]], a[c[:, 2]] - a[c[:, 0]])
        falsch = np.sum(f * b[c[:, 0]], -1) < 0
        c = np.where(falsch[:, None], c[:, ::-1], c)
        p.append(a), n.append(b), t.append(c + ab)
        ab += len(a)
    p, n, t = map(np.concatenate, (p, n, t))
    luft = np.ones(len(p))
    for weit in (0.015, 0.04, 0.10):
        q = p + n * weit
        d = np.min([f(q) for *_, f in teile] + [q[:, 1]], 0)
        luft *= 1 - 0.55 * (1 - np.clip(d / weit, 0, 1))
    ton = np.clip(0.5 + 0.12 * fbm(p, 1.3), 0, 1)
    col = np.stack([luft, 0 * luft, ton, 0 * luft], -1)
    print(name, len(t), "Dreiecke")
    write(os.path.join(ZIEL, "models", name + ".skraw"), [Part(mat, p, n, t, col=col)])


def kiste():
    x, y, z = 1.0, 0.56, 0.52
    teile = [balken([0, y, 0], [x, y - 0.03, z], 0.012)]
    for a in (-1, 1):
        for b in (-1, 1):
            teile.append(balken([a * x, y, b * z], [0.05, y, 0.05], 0.014))
            teile.append(balken([0, y + a * (y - 0.05), b * z], [x - 0.05, 0.05, 0.035], 0.008))
            teile.append(balken([a * x, y + b * (y - 0.05), 0], [0.035, 0.05, z - 0.05], 0.008))
        for k in range(5):
            teile.append(balken([(k - 2) * 0.33, y, a * z], [0.035, y - 0.10, 0.022], 0.006))
    return teile


def traeger():
    teile = []
    for k, (x, y) in enumerate([(0, 0.15), (0.34, 0.15), (0.16, 0.45)]):
        z = 0.05 * (k - 1)
        teile.append(balken([x, y - 0.14, z], [0.14, 0.010, 1.6], 0.004))
        teile.append(balken([x, y + 0.14, z], [0.14, 0.010, 1.6], 0.004))
        teile.append(balken([x, y, z], [0.007, 0.132, 1.6], 0.003))
    return teile


if __name__ == "__main__":
    modell("stoffe_kiste", kiste())
    modell("stoffe_fass", [fass([0, 0, 0])])
    modell("stoffe_traeger", traeger())
