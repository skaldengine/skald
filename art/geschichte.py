"""Die Dinge der Geschichte in der Klamm: ein Laib Brot, der flache Stein dafür und das Bord mit den elf Laiben.
python art/geschichte.py  →  games/klamm/models/geschichte_*.skraw. Gebraucht wird nur numpy."""

import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from skraw import Part, write

ZIEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../games/klamm/models/geschichte_%s.skraw")


def rausch(p, saat, stufen=4, grob=1.0):
    """Weiches Rauschen aus Sinuswellen, etwa -1 bis 1"""
    r = np.random.default_rng(saat)
    s, k, a = np.zeros(len(p)), grob, 1.0
    for _ in range(stufen):
        for _ in range(4):
            d = r.normal(size=3)
            s += a * np.sin(p @ (d / np.linalg.norm(d)) * k * 6.28 + r.uniform(0, 6.28)) / 4
        k, a = k * 2.1, a * 0.52
    return s


def normalen(p, t):
    n = np.zeros_like(p)
    f = np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]])
    for i in range(3):
        np.add.at(n, t[:, i], f)
    return n / np.linalg.norm(n, axis=1)[:, None].clip(1e-12)


def wuerfelkugel(n):
    """Einheitskugel aus sechs Gittern, die Ränder verschweißt"""
    g = np.tan(np.linspace(-np.pi / 4, np.pi / 4, n + 1))
    u, v = [a.ravel() for a in np.meshgrid(g, g, indexing="ij")]
    e = np.ones_like(u)
    seiten = [(e, u, v), (-e, v, u), (v, e, u), (u, -e, v), (u, v, e), (v, u, -e)]
    i = np.arange(n * (n + 1)).reshape(n, n + 1)[:, :n].ravel()
    vier = np.stack([i, i + n + 1, i + n + 2, i, i + n + 2, i + 1], 1).reshape(-1, 3)
    p = np.concatenate([np.stack(s, 1) for s in seiten])
    t = np.concatenate([vier + k * (n + 1) ** 2 for k in range(6)])
    _, erste, neu = np.unique(np.round(p, 5), axis=0, return_index=True, return_inverse=True)
    p, t = p[erste], neu.ravel()[t]
    p = p / np.linalg.norm(p, axis=1)[:, None]
    # Dreiecke nach außen drehen
    m = np.einsum("ij,ij->i", np.cross(p[t[:, 1]] - p[t[:, 0]], p[t[:, 2]] - p[t[:, 0]]), p[t].mean(1)) < 0
    t[m] = t[m][:, ::-1]
    return p, t


def laib(saat, alt):
    """Runder Roggenlaib mit eingeritzter Welle. alt = 0 frisch … 1 eingesunken und rissig"""
    k, t = wuerfelkugel(72)
    p = np.sign(k) * np.abs(k) ** 0.94 * [0.142, 0.082, 0.108]
    # Flach auf dem Stein, die Schulter etwas voller
    p[:, 1] = np.where(p[:, 1] < 0, p[:, 1] * 0.52, p[:, 1] * (1 - 0.16 * alt))
    b = 1 + 0.035 * rausch(k, saat, 3, 0.45) + 0.010 * rausch(k, saat + 9, 3, 1.9)
    p = p * b[:, None]
    # Die Welle: eine Rinne quer über die Kruste, an ihren Rändern aufgegangen
    oben = np.clip(k[:, 1] * 3 - 0.6, 0, 1)
    d = np.abs(p[:, 2] - 0.024 * np.sin(p[:, 0] * 44))
    kerbe = np.exp(-((d / 0.0062) ** 2)) * oben * (np.abs(p[:, 0]) < 0.098)
    rand = np.exp(-(((d - 0.012) / 0.005) ** 2)) * oben * (np.abs(p[:, 0]) < 0.098)
    n = normalen(p, t)
    riss = np.clip(rausch(k, saat + 30, 2, 1.3) - 0.72 + 0.2 * alt, 0, 1) * alt
    p = p - n * (0.0075 * kerbe - 0.002 * rand + 0.012 * riss)[:, None]
    p[:, 1] -= p[:, 1].min()
    n = normalen(p, t)
    # Verschattung in Rinne und Fuge, Maske = Mehl auf den Höhen
    ao = np.clip(1 - 0.55 * kerbe - 0.6 * riss - 0.5 * np.exp(-p[:, 1] / 0.012), 0.2, 1)
    mehl = np.clip(oben * (0.55 + 0.5 * rausch(k, saat + 50, 3, 1.4)) - kerbe, 0, 1) * (1 - 0.4 * alt)
    farbe = np.stack([ao, np.zeros_like(ao), 0.5 + 0.4 * rausch(k, saat + 70, 2, 0.8), mehl], 1)
    return p, n, t, farbe


def platte(b, h, t, saat, n=56):
    """Flacher Stein, die Kanten von Händen und Wasser rund"""
    k, tri = wuerfelkugel(n)
    q = np.sign(k) * np.abs(k / np.abs(k).max(1)[:, None]) ** 1.0
    # Quader mit runden Kanten: innerer Quader plus Kugel
    r = min(h * 0.42, 0.05)
    p = q * [b / 2 - r, h / 2 - r, t / 2 - r] + k * r
    s = p / max(b, t)
    p = p * (1 + 0.05 * rausch(s * [1, 0, 1], saat, 2, 1.1))[:, None]
    n0 = normalen(p, tri)
    p = p + n0 * (0.007 * rausch(s, saat + 3, 4, 3.0))[:, None]
    # Mitte oben glatt und eine Spur hohl, da lag schon viel
    mulde = np.exp(-((p[:, 0] / (b * 0.33)) ** 2 + (p[:, 2] / (t * 0.33)) ** 2)) * (k[:, 1] > 0.3)
    p[:, 1] -= 0.008 * mulde
    p[:, 1] -= p[:, 1].min()
    n1 = normalen(p, tri)
    ao = np.clip(0.45 + p[:, 1] / h * 0.7, 0, 1)
    farbe = np.stack([ao, np.zeros_like(ao), 0.5 + 0.3 * rausch(s, saat + 5, 2, 2.0), np.zeros_like(ao)], 1)
    return p, n1, tri, farbe


def teil(stoff, m): return Part(stoff, m[0], m[1], m[2], None, m[3])


def main():
    write(ZIEL % "laib", [teil("geschichte_brot", laib(1, 0.0))])
    for i in range(3):
        write(ZIEL % f"laib_alt{i}", [teil("geschichte_brot_alt", laib(11 + i * 7, 1.0))])
    write(ZIEL % "stein", [teil("stele", platte(0.74, 0.20, 0.56, 4))])
    write(ZIEL % "bord", [teil("stele", platte(2.75, 0.26, 0.42, 8, 110))])


if __name__ == "__main__":
    main()
