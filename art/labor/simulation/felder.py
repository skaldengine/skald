"""Felder rings um die Stadt: Streifen zwischen den Feldwegen, dazu Bäume an den Rainen. Eine Platte je Feld trägt den
Bestand, darüber hinaus ragen einzelne Pflanzen aus pflanzen.py: am Rand, in Reihen, in Lücken.
python art/labor/simulation/felder.py  →  models/simulation_felder.skraw, scenes/simulation/felder.toml"""

import os
import numpy as np
from form import P, ZIEL, fbm, rausche
from land import hoehe
from skraw import Part, write
from stadt import LAND, MAUER, MITTE, dist, neu, plan, strassen

# Zwischen Mauer und Weg, zwischen den Wegen, dahinter. Am Weg bleibt Platz für Höfe
RINGE = [(MAUER + 24, LAND[0] - 27), (LAND[0] + 27, LAND[1] - 27), (LAND[1] + 27, LAND[1] + 135)]
# Material der Platte, ihre Höhe, wie oft, Breite eines Beets (von, bis), Tiefe der Furche, wie viel sich legt
ARTEN = dict(
    korn=("korn", 0.72, 5, (4.5, 9), 0.2, 0.65),
    saat=("saat", 0.26, 4, (4.5, 9), 0.12, 0.3),
    stoppel=("stoppel", 0.12, 3, (6, 10), 0.05, 0),
    acker=("scholle", 0.26, 3, (2.2, 3.4), 0.17, 0),
    kohl=("scholle", 0.16, 1, (1.6, 1.8), 0.07, 0),
    lavendel=("scholle", 0.18, 1, (1.6, 1.8), 0.09, 0),
    brache=("brache", 0.18, 2, (5, 9), 0.08, 0.5),
)
NETZ = 3.5
# Einzelne Pflanzen: Modelle, Arten, je Quadratmeter oder je Meter Rand, Reihe, Rand, Abstand, Größe, sichtbar bis
PFLANZEN = [
    (["halme_0", "halme_1", "halme_2"], ["korn"], 3.2, 0, 1.1, 0.3, (0.85, 1.12), 190),
    (["halme_0", "halme_1", "halme_2"], ["korn"], 0.35, 0, 0, 0.5, (0.95, 1.2), 150),
    (["saat_0", "saat_1", "saat_2"], ["saat"], 2.6, 0, 0.8, 0.25, (0.7, 1.05), 120),
    (["saat_0", "saat_1", "stoppeln_0"], ["brache"], 0.7, 0, 0, 0.3, (0.7, 1.7), 120),
    (["stoppeln_0", "stoppeln_1"], ["stoppel"], 0.9, 0.75, 0, 0.6, (0.85, 1.15), 90),
    (["kohlkopf_0", "kohlkopf_1"], ["kohl"], 1.5, 0.85, 0, 0.62, (0.8, 1.3), 170),
    (["lavendel_0", "lavendel_1"], ["lavendel"], 0.8, 1.7, 0, 0.7, (0.95, 1.35), 260),
    (["garbe_0", "garbe_1"], ["stoppel"], 0.012, 9, 0, 5, (0.9, 1.15), 0),
]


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
                    oft = np.array([k[2] for k in ARTEN.values()], float)
                    alle.append((*feld, str(rng.choice(list(ARTEN), p=oft / oft.sum()))))
            w += np.degrees(rng.uniform(4, 16) / a)
    return alle


def netz(feld, rng):
    """Ein Feld als Platte auf dem Gelände, mit Rand bis in den Boden"""
    a, b, v, w, art = feld
    _, hoch, _, beet, tief, legt = ARTEN[art]
    n = max(int((b - a) / NETZ), 2)
    breit = np.radians(w - v) * (a + b) / 2
    beete = max(round(breit / rng.uniform(*beet)), 1)
    m = beete * 4
    s, t = np.meshgrid(np.linspace(0, 1, n + 1), np.linspace(0, 1, m + 1), indexing="ij")
    xz = orte((a + (b - a) * s).ravel(), (v + (w - v) * t).ravel())
    s, t = s.ravel(), t.ravel()
    x, z = xz.T
    # Der Pflug wankt: Die Furchen laufen nicht gerade, sind verschieden tief und hören vor dem Ende auf
    wank = 0.16 * rausche(x / 17, z / 17, 21) * np.minimum(np.minimum(t, 1 - t) * beete, 1)
    furche = (0.5 + 0.5 * np.cos((t * beete + wank) * 2 * np.pi)) ** 1.6
    ende = np.clip(np.minimum(s, 1 - s) * (b - a) / 5, 0, 1)
    furche *= ende * np.clip(0.8 + 0.5 * rausche(x / 9, z / 9, 22), 0.2, 1.2)
    # Bilder in Metern, quer und längs zu den Reihen: Sie folgen den Beeten samt dem Wanken des Pflugs. Jedes Feld fängt
    # woanders an, und längs ist es mal gestreckt, mal gestaucht, damit sich das Muster nicht abzählen lässt
    quer = (t * beete + wank) / beete * breit
    lang = s * (b - a) + 2.4 * rausche(x / 19, z / 19, 25)
    uv = np.stack([quer, lang], 1) * rng.choice([-1, 1]) + rng.uniform(0, 50, 2)
    # Kein Rand ist mit dem Lineal gezogen
    aussen = (s == 0) | (s == 1) | (t == 0) | (t == 1)
    xz += rng.normal(0, 0.2, xz.shape) * aussen[:, None]
    # Guter und schlechter Boden, und Flecken, die Wind und Regen umgelegt haben
    wuchs = 1 + 0.2 * fbm(x / 28, z / 28, 3, 23) + 0.05 * rng.uniform(-1, 1, len(xz))
    lage = np.clip((fbm(x / 13, z / 13, 3, 24) - 0.42) * 6, 0, 1) * legt
    y = hoehe(xz[:, 0], xz[:, 1]) + hoch * wuchs * (1 - lage) - tief * furche
    pos = np.stack([xz[:, 0], y, xz[:, 1]], 1)
    # Aus der Platte selbst, sonst sieht man von Furchen und umgelegten Halmen nichts
    gitter = pos.reshape(n + 1, m + 1, 3)
    nrm = np.cross(np.gradient(gitter, axis=0), np.gradient(gitter, axis=1)).reshape(-1, 3)
    nrm *= np.where(nrm[:, 1:2] < 0, -1, 1)
    nrm /= np.linalg.norm(nrm, axis=1, keepdims=True).clip(1e-9)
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
    c[:o, 0] = 1 - 0.45 * np.minimum(furche, 1)
    # Wie viel Boden durchscheint: in den Furchen und wo wenig wächst
    c[:o, 3] = np.clip(0.55 * furche + 2.2 * (0.86 - wuchs), 0, 0.9)
    c[o + k :, 0] = 0.6
    schraeg = aus + [0, 0.8, 0]
    schraeg /= np.linalg.norm(schraeg, axis=1, keepdims=True)
    # Am Rand hängt das Bild nach außen hinunter
    innen = np.array([0.5 * breit, 0.5 * (b - a)])
    weg = np.stack([t[rand] * breit, s[rand] * (b - a)], 1) - innen
    weg *= np.sign(uv[m, 0] - uv[0, 0]) / np.linalg.norm(weg, axis=1, keepdims=True)
    uv = np.concatenate([uv, uv[rand], uv[rand] + weg * np.linalg.norm(unten - pos[rand], axis=1, keepdims=True)])
    return alles, np.concatenate([nrm, schraeg, schraeg]), np.concatenate([tri, seite]), c, uv


def zahlen(p):
    return "[" + ", ".join(f"[{x:.1f}, {z:.1f}]" for x, z in p) + "]"


def bestand(alle):
    """Die einzelnen Pflanzen als [[scatter]] in den Umrissen ihrer Felder"""
    z = []
    for i, (modelle, arten, dicht, reihe, rand, abstand, gross, fern) in enumerate(PFLANZEN):
        umrisse, menge = [], 0
        for a, b, v, w, art in alle:
            if art in arten:
                umrisse.append(orte(np.array([a, b, b, a]), np.array([v, v, w, w])))
                breit = np.radians(w - v) * (a + b) / 2
                menge += dicht * (2 * (b - a + breit) if rand else (b - a) * breit)
        if not umrisse:
            continue
        z += ["[[scatter]]", "models = [" + ", ".join(f'"{P}{m}"' for m in modelle) + "]"]
        z += [f"count = {menge:.0f}", f"seed = {40 + i}", f"scale = [{gross[0]}, {gross[1]}]", f"spacing = {abstand}"]
        z += [f"row = {reihe}"] * (reihe > 0) + [f"margin = {rand}"] * (rand > 0) + [f"far = {fern}"] * (fern > 0)
        z += ["wind = true", "align = 0.2"] + ["rt = false"] * (fern > 0)
        z += ["areas = [", *(f"    {zahlen(u)}," for u in umrisse), "]"]
    return z


def main():
    rng = np.random.default_rng(12)
    plan()
    alle = felder(rng)
    teile = []
    for name in dict.fromkeys(k[0] for k in ARTEN.values()):
        l = [netz(f, rng) for f in alle if ARTEN[f[4]][0] == name]
        if not l:
            continue
        o = np.cumsum([0] + [len(x[0]) for x in l[:-1]])
        teile.append(
            Part(
                P + name,
                np.concatenate([x[0] for x in l]),
                np.concatenate([x[1] for x in l]),
                np.concatenate([x[2] + a for x, a in zip(l, o)]),
                uv=np.concatenate([x[4] for x in l]),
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
        *bestand(alle),
    ]
    neu(os.path.join(ZIEL, "scenes", "simulation", "felder.toml"), zeilen)
    print(len(alle), "Felder,", sum(len(t.tris) if hasattr(t, "tris") else 0 for t in teile), "Dreiecke")


if __name__ == "__main__":
    main()
