"""Kapelle mit Fensteröffnungen, Grotte dahinter, Tisch und Scheiben."""

import numpy as np
import sdf
from formen import bewegt, drehen, drehung, kanten, quader, schreiben
from rauschen import noise
from skraw import Part

X, Z, TIEF = 5.0, 9.0, 0.7
FENSTER = (-5.2, 0.0, 5.2)
W, H = 1.4, 4.2
BANK = 1.35
F = np.float32


def spitz(x, y, breit, hoch):
    """Abstand zum Spitzbogen, unten bei y = 0. Innen unter 0"""
    R = breit / 2 * 1.72
    oben = hoch - np.sqrt(R * R - (R - breit / 2) ** 2)
    q = np.abs(x)
    d = np.where(y > oben, np.hypot(q + R - breit / 2, y - oben) - R, q - breit / 2)
    return np.maximum(d, -y)


def steine(u, v, w, h):
    """Fugen eines Mauerverbands: 0 in der Fuge, 1 im Stein, dazu eine Nummer je Stein"""
    r = np.floor(v / h)
    s = u / w + (r % 2) * 0.5 + np.sin(r * 12.9) * 0.18
    f = np.minimum(np.abs(((s + 0.5) % 1) - 0.5) * w, np.abs(((v / h + 0.5) % 1) - 0.5) * h)
    return f, np.sin((np.floor(s) * 127.1 + r * 311.7)) * 43758.5 % 1


def kapelle():
    def f(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        ax = np.abs(x)
        # Raum: Wände, darüber ein spitzes Tonnengewölbe mit Rippen
        R = 6.9
        dach = np.where(y > 4.6, np.hypot(ax + R - X, y - 4.6) - R, ax - X)
        raum = np.maximum(np.maximum(dach, -y), np.abs(z) - Z)
        rippe = np.abs(((z + 2.6) / 5.2 + 0.5) % 1 - 0.5) * 5.2
        saeule = sdf.smax(-dach - 0.34, rippe - 0.24, 0.06)
        raum = np.maximum(raum, -saeule)
        sockel = np.maximum(-dach - 0.16, y - 0.62)
        raum = np.maximum(raum, -sockel)
        # Fugen
        fu, n = steine(np.where(ax > X - 0.8, z, x), y, 0.86, 0.43)
        fb, nb = steine(x, z, 1.05, 0.78)
        wand = 0.018 * np.exp(-((fu / 0.028) ** 2)) + 0.012 * n
        boden = 0.010 * np.exp(-((fb / 0.025) ** 2)) + 0.007 * nb
        raum = raum + np.where(y < 0.05, -boden, wand * (y > 0.1))
        aus = np.maximum(
            np.maximum(ax - X - TIEF, np.abs(z) - Z - TIEF),
            np.maximum(np.hypot(ax + R - X, np.maximum(y - 4.6, 0)) - R - 0.5, -y - 0.5),
        )
        d = np.maximum(aus, -raum)
        # Fenster: innen weiter als außen
        for z0 in FENSTER:
            t = np.clip((X + 0.32 - np.abs(x)) / 0.32, 0, 1)
            q = spitz(z - z0, y - BANK + 0.16 * t, W - 0.05 + 0.5 * t, H - 0.03 + 0.42 * t)
            d = sdf.smax(d, -np.maximum(q, 4 - x), 0.03)
        rund = np.hypot(x, y - 6.05) - 1.66 - 0.22 * np.clip((z + Z + 0.3) / 0.3, 0, 1)
        d = sdf.smax(d, -np.maximum(rund, z + Z - 0.5), 0.03)
        tor = spitz(x, y + 0.05, 2.7, 3.55)
        d = sdf.smax(d, -np.maximum(tor, z + Z - 0.5), 0.04)
        # Eingang vorn, dort steht oft die Kamera
        tor = spitz(x, y + 0.05, 2.4, 3.4)
        d = sdf.smax(d, -np.maximum(tor, -z + Z - 0.5), 0.04)
        return d + 0.010 * noise(p * 2.1, 2) + 0.004 * noise(p * 9, 2)

    pos, nrm, tri = sdf.mesh(f, (-X - 1, -0.6, -Z - 1), (X + 1, 10.4, Z + 1), 0.052)
    pos, nrm, tri, unten = _schnitt(pos, nrm, tri, 0.04)
    schreiben("halle", [_teil("glas_mauer", pos, nrm, tri[~unten]), _teil("glas_boden", pos, nrm, tri[unten])])


def _schnitt(pos, nrm, tri, y):
    """Dreiecke an der Höhe y teilen, damit zwei Materialien an einer geraden Linie zusammenstoßen. Dazu: Was liegt
    darunter?"""
    h = pos[:, 1] - y
    h = np.where(np.abs(h) < 1e-5, 1e-5, h)
    u = h[tri] < 0
    quer = u.any(1) & ~u.all(1)
    t = tri[quer]
    # Die Ecke, die allein auf ihrer Seite liegt, nach vorn drehen
    v = u[quer]
    allein = np.where(v.sum(1) == 1, v.argmax(1), (~v).argmax(1))
    a, b, c = (t[np.arange(len(t)), (allein + k) % 3] for k in range(3))

    def mitte(p, q):
        """Neue Ecken auf den Kanten p–q, für beide Nachbarn dieselbe Rechnung"""
        p, q = np.minimum(p, q), np.maximum(p, q)
        w = (h[p] / (h[p] - h[q]))[:, None].astype(pos.dtype)
        return pos[p] + (pos[q] - pos[p]) * w, nrm[p] + (nrm[q] - nrm[p]) * w

    (ab, nab), (ac, nac) = mitte(a, b), mitte(a, c)
    n, k = len(pos), np.arange(len(t))
    x, z = n + k, n + len(t) + k
    neu = np.concatenate([np.stack([a, x, z], 1), np.stack([x, b, c], 1), np.stack([x, c, z], 1)])
    ist = h[a] < 0
    return (
        np.concatenate([pos, ab, ac]),
        np.concatenate([nrm, nab, nac]),
        np.concatenate([tri[~quer], neu]),
        np.concatenate([u[~quer].all(1), ist, ~ist, ~ist]),
    )


def _teil(mat, pos, nrm, tri):
    i, t = np.unique(tri, return_inverse=True)
    return Part(mat, pos[i], nrm[i], t.reshape(-1, 3))


def grotte():
    """Höhle hinter dem Tor, z von −9,5 bis −24. Oben ein Loch, durch das die Sonne fällt"""

    def raum(p):
        x, y, z = p[:, 0], p[:, 1], p[:, 2]
        hohl = sdf.ell(p, (0.3, 1.4, -16.8), (5.6, 3.9, 6.4))
        hohl = sdf.smin(hohl, sdf.ell(p, (0, 1.2, -10.6), (1.9, 2.5, 2.6)), 0.8)
        hohl = sdf.smin(hohl, sdf.cone(p, (1.6, 3.5, -17.5), (4.2, 8.5, -18.6), 1.0, 1.3), 0.7)
        fels = (
            0.55 * noise(p * 0.55 + 7, 3) + 0.20 * noise(p * np.array([1.7, 2.6, 1.7], F), 3) + 0.05 * noise(p * 7, 2)
        )
        hohl = hohl + fels * np.clip((-9.3 - z) / 1.2, 0, 1)
        # Boden flach, damit man gehen kann
        return sdf.smax(hohl, -(y + 0.02 + 0.05 * noise(p * 1.4, 3) - 0.05), 0.35)

    def f(p):
        y, z, hohl = p[:, 1], p[:, 2], raum(p)
        aussen = hohl - 0.9
        aussen = np.maximum(aussen, np.maximum(z + 9.62, y - 5.6))
        aussen = np.maximum(aussen, np.where(z > -11.5, y - 4.05, -9))
        return np.maximum(aussen, -hohl)

    pos, nrm, tri = sdf.mesh(f, (-7.5, -2, -25), (8, 6, -9.4), 0.074)
    # Nur was man von innen sieht
    innen = np.abs(raum(pos.astype(F))) < 0.05
    tri = tri[innen[tri].any(1)]
    da, tri = np.unique(tri, return_inverse=True)
    pos, nrm, tri = pos[da], nrm[da], tri.reshape(-1, 3)
    # Strahlen sehen nur bei Netzen über 9 m Radius (und bis 340 000 Dreiecke) alles, sonst ein gröberes, das durch
    # den Boden ragt und ihn verschattet, siehe mesh/ray.rs. Ein Splitter tief im Fels macht den Radius groß genug
    tief = np.array([[0, -14, -16.6], [0.1, -14, -16.6], [0, -14, -16.5]], F)
    oben = np.tile(np.array([0, 1, 0], F), (3, 1))
    schreiben("hoehle", [Part("glas_fels", pos, nrm, tri), Part("glas_fels", tief, oben, [[0, 2, 1]])])


def tafel(name, mat, w, h, nx, ny, rund=False):
    """Ebene Scheibe in der x-y-Ebene, unten bei y = 0"""
    x, y = np.meshgrid(np.linspace(-w / 2, w / 2, nx + 1), np.linspace(0, h, ny + 1))
    p = np.stack([x, y, 0 * x], -1).reshape(-1, 3)
    uv = np.stack([x / w + 0.5, 1 - y / h], -1).reshape(-1, 2)
    i = (np.arange(ny)[:, None] * (nx + 1) + np.arange(nx)).ravel()
    t = np.concatenate([np.stack([i, i + 1, i + nx + 2], 1), np.stack([i, i + nx + 2, i + nx + 1], 1)])
    if rund:
        c = p[t].mean(1) - [0, h / 2, 0]
        t = t[np.hypot(c[:, 0], c[:, 1]) < w / 2]
    schreiben(name, [Part(mat, p, np.tile([0.0, 0, 1], (len(p), 1)), t, uv=uv)])


def moebel():
    rng = np.random.RandomState(3)
    # Tisch: dicke Bohlen, gespreizte Beine
    t = []
    for k in range(5):
        z = (k - 2) * 0.186
        a = quader("glas_holz", (0, 0, 0), (1.16 + rng.uniform(-0.03, 0.03), 0.031, 0.0905), 0.006)
        t.append(
            bewegt(
                a,
                (rng.uniform(-0.01, 0.01), 0.835 + rng.uniform(-0.003, 0.003), z),
                drehung(z=rng.uniform(-0.25, 0.25), x=rng.uniform(-0.6, 0.6)),
            )
        )
    for x in (-0.88, 0.88):
        t.append(quader("glas_holz", (x, 0.765, 0), (0.05, 0.04, 0.44), 0.006))
        for s in (-1, 1):
            t.append(
                bewegt(
                    quader("glas_holz", (0, 0.36, 0), (0.042, 0.385, 0.042), 0.007),
                    (x, 0, s * 0.34),
                    drehung(x=-6 * s, z=4 * np.sign(x)),
                )
            )
    t.append(quader("glas_holz", (0, 0.23, 0), (0.92, 0.032, 0.045), 0.006))
    schreiben("werktisch", t)
    # Boden der Kapelle, deckt die Naht zwischen Wand und Boden
    schreiben("kapellenboden", [quader("glas_boden", (0, -0.086, 0), (5.5, 0.10, 9.72))])
    # Sockel aus Stein für Kugel und Schmuck
    p = [
        (0, 0),
        (0.30, 0, 1),
        (0.30, 0.10, 1),
        (0.235, 0.16),
        (0.205, 0.24),
        (0.195, 0.72),
        (0.225, 0.82),
        (0.28, 0.88, 1),
        (0.28, 0.985, 1),
        (0, 0.985),
    ]
    from formen import bogen

    schreiben("sockel", [drehen("glas_mauer", bogen(p), 40)])
    # Dreifuß für den Rundkolben
    q = np.linspace(0, 2 * np.pi, 13)
    ring = drehen("glas_eisen", np.stack([0.034 - 0.003 * np.cos(q), 0.128 - 0.003 * np.sin(q)], 1)[::-1], 48)
    beine = [
        bewegt(
            drehen("glas_eisen", [(0, -0.002), (0.003, 0), (0.0026, 0.130), (0, 0.132)], 10),
            (0.052 * np.cos(a), 0, 0.052 * np.sin(a)),
            drehung(y=-np.degrees(a) - 90) @ drehung(x=-8),
        )
        for a in (0.4, 2.5, 4.6)
    ]
    schreiben("dreifuss", [ring, *beine])
    # Bücher
    b = []
    y = 0.0
    for k, (w, h, d) in enumerate(((0.125, 0.021, 0.17), (0.11, 0.016, 0.155), (0.10, 0.024, 0.14))):
        R = drehung(y=(-9, 14, 3)[k])
        b.append(bewegt(quader("glas_papier", (0.003, y + h, 0), (w - 0.008, h - 0.004, d - 0.006)), dreh=R))
        for s in (-1, 1):
            b.append(bewegt(quader("glas_leder", (0, y + h + s * (h - 0.002), 0), (w, 0.0024, d), 0.001), dreh=R))
        b.append(bewegt(quader("glas_leder", (-w, y + h, 0), (0.003, h, d), 0.0012), dreh=R))
        y += 2 * h + 0.001
    schreiben("buecher", b)
    # Kerze
    p = [
        (0, 0),
        (0.017, 0.0, 1),
        (0.0175, 0.004),
        (0.0165, 0.06),
        (0.0168, 0.088),
        (0.0150, 0.096),
        (0.0125, 0.0925),
        (0, 0.089),
    ]
    docht = drehen("glas_docht", [(0, 0.085), (0.0011, 0.086), (0.0009, 0.103), (0, 0.104)], 8)
    teller = drehen(
        "glas_messing",
        bogen(
            [
                (0, -0.008),
                (0.030, -0.008),
                (0.042, -0.001),
                (0.0435, 0.001),
                (0.041, 0.0015),
                (0.028, -0.004),
                (0, -0.004),
            ]
        ),
        48,
    )
    schreiben("kerze", [drehen("glas_wachs", bogen(p), 40), docht, teller])
    # Flamme: ein Körper, der umso heller leuchtet, je dicker er ist. Null liegt am Docht, dort kippt sie
    f = [(0, -0.0035), (0.0028, -0.002), (0.0054, 0.005), (0.0060, 0.011), (0.0046, 0.021), (0.0022, 0.032), (0, 0.041)]
    schreiben("flamme", [drehen("glas_flamme", bogen(f), 40)])


def schilde():
    """Kugel für Schutzschild, Tuch für Rauch und Hitze"""
    a = np.linspace(-np.pi / 2, np.pi / 2, 33)
    schreiben("schild", [drehen("glas_schild", np.stack([np.cos(a), np.sin(a)], 1), 64)])
    tafel("schleier", "glas_rauch", 1.0, 1.0, 8, 8)


def alle():
    for k in range(3):
        tafel(f"fenster{k}", f"glas_fenster{k}", W, H, 6, 18)
    tafel("rose", "glas_rose", 3.4, 3.4, 40, 40, rund=True)
    tafel("scheibe", "glas_scheibe", 1.0, 1.0, 1, 1)
    moebel()
    schilde()
    kapelle()
    grotte()
