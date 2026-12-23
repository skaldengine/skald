"""Felder rings um die Stadt: Streifen zwischen den Feldwegen, dazu Bäume an den Rainen.
python art/labor/simulation/felder.py  →  models/simulation_felder.skraw, scenes/simulation/felder.toml"""

import os
import numpy as np
from form import P, ZIEL, rausche
from land import hoehe
from skraw import Part, write
from stadt import LAND, MAUER, MITTE, dist, neu, plan, strassen

# Zwischen Mauer und Weg, zwischen den Wegen, dahinter. Am Weg bleibt Platz für Höfe
RINGE = [(MAUER + 24, LAND[0] - 27), (LAND[0] + 27, LAND[1] - 27), (LAND[1] + 27, LAND[1] + 135)]
# Material, Höhe der Pflanzen, wie oft
ARTEN = [("korn", 0.7, 5), ("saat", 0.30, 4), ("acker", 0.28, 3), ("kohl", 0.30, 1), ("lavendel", 0.45, 1)]
NETZ = 5.0
# Wölbäcker: So breit ist ein Beet, dazwischen liegt eine Furche
BEET, TIEF = 5.0, 0.16


def orte(R, w):
    """Wie `ort` in stadt.py, für viele Punkte"""
    a = np.radians(w)
    k = 1 + 0.055 * np.sin(2 * a + 0.6) + 0.03 * np.sin(3 * a + 2.1)
    x, y = np.cos(a), np.sin(a)
    r = R * k + 5.5 * rausche(x * 2.3 + R / 90, y * 2.3 - R / 70, 11)
    return MITTE + np.stack([r * x, r * y], 1)


def felder(rng):
    """Je Feld: Ring innen und außen, Winkel von und bis, Art"""
    weg = np.concatenate([np.array(p)[:, 0] + 1j * np.array(p)[:, 1] for a, p in strassen if a == "street"])
    alle = []
    for a, b in RINGE:
        w = rng.uniform(0, 5)
        while w < 360:
            # Fluren: ein paar Streifen nebeneinander, dann ein Rain mit Büschen oder eine Wiese
            for _ in range(rng.integers(4, 10)):
                breit = np.degrees(rng.uniform(11, 30) / ((a + b) / 2))
                feld = (a + rng.uniform(0, 5), b - rng.uniform(0, 12), w, w + breit)
                w += breit + np.degrees(1.6 / a)
                r, q = np.meshgrid(np.linspace(*feld[:2], 5), np.linspace(*feld[2:], 4))
                probe = orte(r.ravel(), q.ravel())
                fern = np.abs(weg[None] - (probe[:, 0] + 1j * probe[:, 1])[:, None]).min()
                if w < 358 and fern > 9 and min(abs(dist(p)) for p in probe) > 62:
                    alle.append((*feld, rng.choice(len(ARTEN), p=np.array([k[2] for k in ARTEN]) / 14)))
            w += np.degrees(rng.uniform(4, 16) / a)
    return alle


def netz(feld, rng):
    """Ein Feld als Platte auf dem Gelände, mit Rand bis in den Boden"""
    a, b, v, w, art = feld
    hoch = ARTEN[art][1]
    n = max(int((b - a) / NETZ), 2)
    breit = np.radians(w - v) * (a + b) / 2
    beete = max(round(breit / BEET), 1)
    m = beete * 4
    s, t = np.meshgrid(np.linspace(0, 1, n + 1), np.linspace(0, 1, m + 1), indexing="ij")
    xz = orte((a + (b - a) * s).ravel(), (v + (w - v) * t).ravel())
    furche = 0.5 + 0.5 * np.cos(t.ravel() * beete * 2 * np.pi)
    # Kein Rand ist mit dem Lineal gezogen
    aussen = ((s == 0) | (s == 1) | (t == 0) | (t == 1)).ravel()
    xz += rng.normal(0, 0.2, xz.shape) * aussen[:, None]
    y = hoehe(xz[:, 0], xz[:, 1]) + hoch * (1 + 0.08 * rng.uniform(-1, 1, len(xz))) - TIEF * furche
    pos = np.stack([xz[:, 0], y, xz[:, 1]], 1)
    e = 3.0
    dx = (hoehe(xz[:, 0] + e, xz[:, 1]) - hoehe(xz[:, 0] - e, xz[:, 1])) / (2 * e)
    dz = (hoehe(xz[:, 0], xz[:, 1] + e) - hoehe(xz[:, 0], xz[:, 1] - e)) / (2 * e)
    nrm = np.stack([-dx, np.ones_like(dx), -dz], 1)
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
    i = np.arange((n + 1) * (m + 1)).reshape(n + 1, m + 1)
    p, q, r, u = i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]
    tri = np.stack([p, u, r, p, r, q], -1).reshape(-1, 3)
    # Oben ist es richtig herum, wenn die Fläche nach oben zeigt
    f = np.cross(pos[tri[0, 1]] - pos[tri[0, 0]], pos[tri[0, 2]] - pos[tri[0, 0]])
    if f[1] < 0:
        tri = tri[:, ::-1]
    rand = np.concatenate([i[0, :], i[1:, -1], i[-1, -2::-1], i[-2::-1, 0]])
    mitte = pos.mean(0)
    aus = pos[rand] - mitte
    aus[:, 1] = 0
    aus /= np.linalg.norm(aus, axis=1, keepdims=True)
    # Außen stehen die Halme lichter: Der Rand fällt schräg ab
    unten = pos[rand] - [0, hoch + 0.3, 0] + aus * (0.25 + hoch * 0.5)
    k, o = len(rand), len(pos)
    j = np.arange(k - 1)
    seite = [np.stack([o + j, o + j + 1, o + k + j + 1], 1), np.stack([o + j, o + k + j + 1, o + k + j], 1)]
    seite = np.concatenate(seite)
    alles = np.concatenate([pos, pos[rand], unten])
    f = np.cross(alles[seite[0, 1]] - alles[seite[0, 0]], alles[seite[0, 2]] - alles[seite[0, 0]])
    if f @ aus[0] < 0:
        seite = seite[:, ::-1]
    c = np.zeros((len(alles), 4))
    c[:, 0], c[:, 2] = 1.0, rng.random()
    c[:o, 0] = 1 - 0.4 * furche
    c[o + k :, 0] = 0.6
    schraeg = aus + [0, 0.8, 0]
    schraeg /= np.linalg.norm(schraeg, axis=1, keepdims=True)
    return alles, np.concatenate([nrm, schraeg, schraeg]), np.concatenate([tri, seite]), c


def main():
    rng = np.random.default_rng(12)
    plan()
    alle = felder(rng)
    teile = []
    for k, (name, _, _) in enumerate(ARTEN):
        l = [netz(f, rng) for f in alle if f[4] == k]
        o = np.cumsum([0] + [len(x[0]) for x in l[:-1]])
        teile.append(
            Part(
                P + name,
                np.concatenate([x[0] for x in l]),
                np.concatenate([x[1] for x in l]),
                np.concatenate([x[2] + a for x, a in zip(l, o)]),
                col=np.concatenate([x[3] for x in l]),
            )
        )
    write(os.path.join(ZIEL, "models", P + "felder.skraw"), teile)
    frei = []
    for a, b, v, w, _ in alle:
        r = np.radians(w - v) * (a + b) / 4 + 1.5
        for q in np.arange(a + r * 0.5, b, r * 1.1):
            p = orte(np.array([q]), np.array([(v + w) / 2]))[0]
            frei.append(f"[{p[0]:.0f}, {p[1]:.0f}, {r:.0f}]")
    zeilen = [
        "# Fields around the town and the trees between them. Written by art/labor/simulation/felder.py",
        "[[entity]]",
        'name = "fields"',
        f'model = "{P}felder"',
        "rt = false",
        "[[scatter]]",
        f'models = ["{P}linde_0", "{P}linde_1", "{P}busch", "{P}obst_0", "{P}busch"]',
        "count = 2400",
        "seed = 4",
        "center = [0, -20]",
        "radius = [425, 830]",
        "spacing = 5",
        "clump = 0.5",
        "height = [1.6, 60]",
        "wind = true",
        "avoid = [",
        *("    " + ", ".join(frei[i : i + 6]) + "," for i in range(0, len(frei), 6)),
        "]",
    ]
    neu(os.path.join(ZIEL, "scenes", "simulation", "felder.toml"), zeilen)
    print(len(alle), "Felder,", sum(len(t.tris) if hasattr(t, "tris") else 0 for t in teile), "Dreiecke")


if __name__ == "__main__":
    main()
