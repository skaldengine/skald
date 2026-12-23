"""Alles, was am Auto außen sitzt: Leuchten, Gitter, Spiegel, Flügel, Splitter, Diffusor, Auspuff, Wischer, Schild."""

import numpy as np
import bleche
from form import Mesh, cut
from spline import A
from karosse import body, body_top, roof_top
from luft import diffuser, exhaust, skirts, splitter, wing
from koerper import bend, box, join, loft, revolve, rounded, tube, turn


def comb(cell, bar, turned=lambda p: (p[:, 0], p[:, 1])):
    """Waben als Region: innen negativ auf den Stegen. `turned` gibt die Ebene, in der sie regelmäßig sind"""

    def f(p, n):
        x, y = turned(p)
        q, r = 2 / 3 * x / cell, (-x / 3 + np.sqrt(3) / 3 * y) / cell
        a, b, c = np.round(q), np.round(r), np.round(-q - r)
        da, db, dc = abs(a - q), abs(b - r), abs(c + q + r)
        a = np.where((da > db) & (da > dc), -b - c, a)
        b = np.where((db >= da) & (db > dc), -a - c, b)
        u, v = x - 1.5 * cell * a, y - np.sqrt(3) * cell * (b + a / 2)
        # Abstand zur nächsten Kante des Sechsecks
        k = np.max([abs(v), abs(v * 0.5 + u * 0.8660254), abs(v * 0.5 - u * 0.8660254)], 0)
        return 0.8660254 * cell - k - bar

    return f


def shaft(region, deep, grid=None, sunk=0.022, cell=0.0125, bar=0.0016):
    """Öffnung im Blech: Wände nach innen, dunkler Grund und davor ein Wabengitter: (Wand und Grund, Gitter)"""
    # Nur die umgelegte Kante ist die Wand, und man sieht sie von innen
    wall = cut(body.inner(0.001), region, 0.011, wrap=0.0005, depth=deep)
    n = len(cut(body.inner(0.001), region, 0.011, edge=False).pos)
    wall.tri = wall.tri[wall.tri.min(1) >= n]
    wall = Mesh(wall.pos, -wall.nrm, wall.tri[:, ::-1], wall.uv)
    back = cut(body.inner(deep), region, 0.02, edge=False)
    if grid is None:
        return wall + back, None
    # Grob gesucht wird die Öffnung, die feinen Stege fände das Übersichtsraster nicht
    lattice = comb(cell, bar, grid)
    bars = lambda p, n: np.where(len(p) == 271 * 166, region(p, n), np.maximum(region(p, n), lattice(p, n)))
    return wall + back, cut(body.inner(sunk), bars, 0.0025, wrap=0.0003, depth=0.007)


def on(region, x, share, by):
    """Punkt `by` Meter unter der Fläche bei x, `share` vom vorderen unteren zum hinteren oberen Rand der Region"""
    _, p, n = body.grid(((0, 1), (0, 1)), (540, 330))
    k = (region(p, n) < 0) & (np.abs(p[:, 0] - x) < 0.006)
    p, n = p[k], n[k]
    high = p[:, 1] * 0.70 + p[:, 2] * 0.72
    i = np.argmin(np.abs(high - (high.min() + share * np.ptp(high))))
    return p[i] - n[i] * by


def headlamp():
    """Gehäuse unter dem Glas, drei Linsen und ein Leuchtband am unteren Rand. Was leuchtet, liegt auf dem Glas,
    solange es dunkel und undurchsichtig ist"""
    tray, _ = shaft(bleche.lamp, 0.075)
    lenses, rings, spots = [], [], []
    for x, share, r in ((0.655, 0.58, 0.026), (0.715, 0.60, 0.027), (0.770, 0.62, 0.025)):
        at, aim = on(bleche.lamp, x, share, 0.044), turn("y", -12) @ turn("y", 90)
        ring = revolve(
            [(-0.035, r * 1.10), (0.004, r * 1.22), (0.006, r * 1.14), (0.0, r * 1.02), (-0.02, r * 0.9)], 40
        )
        ball = revolve([(0.010 * np.cos(t), r * np.sin(t)) for t in np.linspace(np.pi / 2, 0, 9)], 40)
        rings.append(ring.moved(at, aim))
        lenses.append(ball.moved(at, aim))
        front = [on(bleche.lamp, x + d, share, -0.0015) for d in (-0.012, 0.0, 0.012)]
        spots.append(tube(bend(front, 6), 0.011, 12))
    line = bend([on(bleche.lamp, x, 0.14, -0.001) for x in (0.615, 0.66, 0.71, 0.76, 0.80)], 8)
    return tray, join(rings), join(lenses), tube(line, 0.0045, 10) + join(spots)


def mirror():
    r = []
    for t in np.linspace(0, 1, 9):
        k = np.sqrt(np.clip(1 - (1 - t) ** 2.4, 0.0, 1)) * 0.94 + 0.06
        o = rounded(0.185 * k, 0.108 * k, 0.045 * k, 6)
        r.append(
            np.c_[
                o[:, 0] + 0.012 * (1 - t),
                o[:, 1] * (1 - 0.10 * np.sign(o[:, 0]) * o[:, 0] / 0.1),
                np.full(28, -0.075 + 0.085 * t),
            ]
        )
    case = loft(r, 50)
    face = loft([np.c_[rounded(0.170, 0.094, 0.040, 6), np.full(28, z)] for z in (0.004, 0.0125)], 40)
    at = A([0.985, 0.905, -0.400])
    arm = loft(
        [
            np.c_[rounded(a, b, 0.006, 3), np.zeros(16)][:, [2, 1, 0]] + p
            for p, a, b in (
                (A([0.795, 0.800, -0.445]), 0.075, 0.016),
                (A([0.86, 0.838, -0.440]), 0.055, 0.014),
                (A([0.925, 0.872, -0.435]), 0.050, 0.016),
            )
        ],
        40,
    )
    to = turn("y", 8)
    return case.moved(at, to), face.moved(at, to), arm


def wiper():
    line = []
    for x in np.linspace(-0.46, 0.34, 21):
        z = -0.86 + 0.10 * (x + 0.05) ** 2 + 0.02 * (x + 0.46)
        line.append((x, roof_y(abs(x), z) + 0.011, z))
    blade = tube(line, 0.005, 8)
    arm = tube(
        bend([(-0.10, roof_y(0.10, -0.905) + 0.016, -0.915), (-0.02, roof_y(0.02, -0.88) + 0.03, -0.875), line[12]], 6),
        [*np.linspace(0.010, 0.006, 13)],
        8,
    )
    return blade + arm


def roof_y(x, z):
    return float(max(roof_top(A([x]), A([z]))[0], body_top(A([x]), A([z]))[0]))


def handles():
    """Griffmulde und Griff, Tankdeckelring, Haubenbolzen, Abschleppöse, Antenne"""
    grip = []
    for t in np.linspace(0, 1, 13):
        z = 0.27 + 0.17 * t
        grip.append((0.905 + 0.012 * np.sin(np.pi * t), 0.693 + 0.006 * t, z))
    grip = tube(grip, 0.0085, 10)
    pins = [
        revolve([(0.0, 0.017), (0.004, 0.016), (0.005, 0.010), (0.010, 0.006), (0.0105, 0.0)], 20)
        .moved(rot=turn("z", 90))
        .moved((x, float(body_top(A([x]), A([z]))[0]), z))
        for x, z in ((0.40, -1.80), (0.46, -0.98))
    ]
    # Abschleppöse: steht mit einem Steg aus dem Blech, wo auch immer die Haut dort liegt
    _, p, _ = body.grid(((0, 1), (0, 1)), (540, 330))
    p = p[p[:, 2] < -1.5]
    x, y, z = p[np.argmin((p[:, 0] - 0.36) ** 2 + (p[:, 1] - 0.41) ** 2)]
    ring = [(x, y + 0.023 * np.sin(t), z - 0.046 + 0.023 * np.cos(t)) for t in np.linspace(0, 2 * np.pi, 25)]
    hook = tube(ring, 0.0055, 8, False) + tube([(x, y, z + 0.02), (x, y, z - 0.023)], 0.0075, 10)
    fin = loft(
        [
            np.c_[A([(0.0, -0.05), (0.006, 0.0), (0.0, 0.05), (-0.006, 0.0)]) * [k, k * 1.0], np.zeros(4)][:, [0, 2, 1]]
            + [0, roof_y(0, 0.50) + y, 0.50 + 0.03 * j]
            for j, (k, y) in enumerate(((1.0, -0.004), (0.8, 0.02), (0.45, 0.045)))
        ],
        50,
    )
    return grip, join(pins), hook, fin


def plate():
    b = box((0.50, 0.115, 0.006), 0.003, 2)
    # Die Schrift ist die erste Bande aus schilder.py, eine Hälfte ohne ihren Rand
    p = A([(-0.24, -0.05, 0.0032), (0.24, -0.05, 0.0032), (0.24, 0.05, 0.0032), (-0.24, 0.05, 0.0032)])
    uv = A([(0.055, 0.083), (0.445, 0.083), (0.445, 0.0), (0.055, 0.0)])
    text = Mesh(p, [(0, 0, 1)] * 4, [(0, 1, 2), (0, 2, 3)], uv)
    return [(m, q.moved((0, 0.520, 2.212), turn("x", 4))) for m, q in (("plate", b), ("schild", text))]


def intakes(front):
    grid, dark = [], []
    along = lambda p: (p[:, 2], p[:, 1])
    for region, deep, plane in (
        (bleche.mouth, 0.16, comb.__defaults__[0]),
        (bleche.gill, 0.05, comb.__defaults__[0]),
        (bleche.vent, 0.06, comb.__defaults__[0]),
        (bleche.scoop, 0.12, along),
    ):
        if front != (region in (bleche.mouth, bleche.gill)):
            continue
        d, g = shaft(region, deep, plane)
        dark.append(d)
        grid.append(g)
    return join(grid).both(), join(dark).both()


def build():
    tray, rings, lenses, strip = headlamp()
    case, face, arm = mirror()
    blade, ends, necks = wing()
    floor, back = diffuser()
    pipe, soot = exhaust()
    grip, pins, hook, fin = handles()
    grid, dark = intakes(False)
    grid_v, dark_v = intakes(True)
    auto = [
        ("trim", tray.both()),
        ("chrome", rings.both()),
        ("lens", lenses.both()),
        ("lamp", strip.both()),
        ("carbon", skirts()),
        ("carbon", floor),
        ("under", back + soot + dark),
        ("chrome", pipe),
        ("trim", wiper() + fin),
        ("paint", grip.both()),
        ("nut", pins.both()),
        *plate(),
        ("trim", grid),
    ]
    right = [("paint", case), ("mirror", face), ("carbon", arm)]
    # Was abgehen kann, ist ein Modell für sich
    return {
        "auto": auto,
        "bug": [("carbon", splitter()), ("under", dark_v), ("trim", grid_v), ("hook", hook)],
        "fluegel": [("carbon", blade + ends), ("nut", necks)],
        "spiegel_r": right,
        "spiegel_l": [(m, q.mirror()) for m, q in right],
    }
