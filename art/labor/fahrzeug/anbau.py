"""Alles, was am Auto außen sitzt: Leuchten, Gitter, Spiegel, Flügel, Splitter, Diffusor, Auspuff, Wischer, Schild."""

import numpy as np
import bleche
from form import A, Mesh, cut
from karosse import body, body_top, roof_top
from koerper import bend, box, facing, join, loft, revolve, rounded, tube, turn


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
    """Gehäuse unter dem Glas, drei Linsen und ein Leuchtband am unteren Rand"""
    tray, _ = shaft(bleche.lamp, 0.075)
    lenses, rings = [], []
    for x, share, r in ((0.655, 0.58, 0.026), (0.715, 0.60, 0.027), (0.770, 0.62, 0.025)):
        at, aim = on(bleche.lamp, x, share, 0.044), turn("y", -12) @ turn("y", 90)
        ring = revolve([(-0.035, r * 1.10), (0.004, r * 1.22), (0.006, r * 1.14), (0.0, r * 1.02), (-0.02, r * 0.9)], 40)
        ball = revolve([(0.010 * np.cos(t), r * np.sin(t)) for t in np.linspace(np.pi / 2, 0, 9)], 40)
        rings.append(ring.moved(at, aim))
        lenses.append(ball.moved(at, aim))
    line = bend([on(bleche.lamp, x, 0.14, 0.015) for x in (0.615, 0.66, 0.71, 0.76, 0.80)], 8)
    return tray, join(rings), join(lenses), tube(line, 0.0045, 10)


def mirror():
    r = []
    for t in np.linspace(0, 1, 9):
        k = np.sqrt(np.clip(1 - (1 - t) ** 2.4, 0.0, 1)) * 0.94 + 0.06
        o = rounded(0.185 * k, 0.108 * k, 0.045 * k, 6)
        r.append(np.c_[o[:, 0] + 0.012 * (1 - t), o[:, 1] * (1 - 0.10 * np.sign(o[:, 0]) * o[:, 0] / 0.1), np.full(28, -0.075 + 0.085 * t)])
    case = loft(r, 50)
    face = loft([np.c_[rounded(0.170, 0.094, 0.040, 6), np.full(28, z)] for z in (0.004, 0.0125)], 40)
    at = A([0.985, 0.905, -0.400])
    arm = loft([np.c_[rounded(a, b, 0.006, 3), np.zeros(16)][:, [2, 1, 0]] + p for p, a, b in ((A([0.795, 0.800, -0.445]), 0.075, 0.016), (A([0.86, 0.838, -0.440]), 0.055, 0.014), (A([0.925, 0.872, -0.435]), 0.050, 0.016))], 40)
    to = turn("y", 8)
    return case.moved(at, to), face.moved(at, to), arm


def airfoil(chord, thick, camber, n=17):
    t = np.linspace(0, 1, n) ** 1.6
    y = 5 * thick * (0.2969 * np.sqrt(t) - 0.126 * t - 0.3516 * t**2 + 0.2843 * t**3 - 0.1036 * t**4)
    c = -camber * 4 * t * (1 - t)
    up, down = np.c_[t, c + y], np.c_[t, c - y]
    return np.r_[up[::-1], down[1:-1]] * chord


def wing():
    """Heckflügel auf zwei Schwanenhälsen, mit Endplatten und Abrisskante"""
    f = airfoil(0.275, 0.13, 0.055)
    rings = []
    for x in np.linspace(-0.80, 0.80, 25):
        k = 1 - 0.18 * (abs(x) / 0.80) ** 3
        a = np.radians(9 + 3 * np.cos(np.pi * x / 1.6))
        q = f * k
        z, y = q[:, 0] * np.cos(a) + q[:, 1] * np.sin(a), -q[:, 1] * 0 + q[:, 0] * np.sin(a) + q[:, 1]
        rings.append(np.c_[np.full(len(q), x), 1.155 + y - 0.012 * np.cos(np.pi * x / 1.6), 1.925 + z])
    blade = loft(rings, 60)
    ends = []
    for s in (-1, 1):
        o = A([(1.895, 1.215), (2.17, 1.245), (2.215, 1.215), (2.20, 1.075), (2.13, 1.040), (1.97, 1.055), (1.90, 1.12)])
        ends.append(loft([np.c_[np.full(7, s * 0.803 + x), o[:, 1], o[:, 0]] for x in (-0.003, 0.003)], 30))
    necks = []
    for s in (-1, 1):
        c = bend([(0.850, 1.86), (0.965, 1.845), (1.09, 1.875), (1.185, 1.945), (1.198, 2.005)], 7)
        w = np.interp(np.linspace(0, 1, len(c)), [0, 0.4, 1], [0.075, 0.042, 0.050])
        d = np.gradient(c, axis=0)
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        ring = []
        for (y, z), h, (dy, dz) in zip(c, w, d):
            o = rounded(0.012, 2 * h * 0.5, 0.004, 3)
            ring.append(np.c_[s * 0.36 + o[:, 0], y - dz * o[:, 1], z + dy * o[:, 1]])
        necks.append(loft(ring, 45))
        necks.append(box((0.040, 0.010, 0.12), 0.004).moved((s * 0.36, 0.868, 1.862), turn("x", 3)))
    return blade, join(ends), join(necks)


def outline(y, at_nose, n=33):
    """Vorderkante des Bugs in der Draufsicht bei Höhe y"""
    p = body.at(np.linspace(0.0, 0.30, 400).repeat(80), np.tile(np.linspace(0.05, 0.5, 80), 400), False)
    p = p[np.abs(p[:, 1] - y) < 0.012]
    x = np.linspace(0, 0.86, n)
    z = A([p[np.abs(p[:, 0] - q) < 0.02][:, 2].min() if (np.abs(p[:, 0] - q) < 0.02).any() else np.nan for q in x])
    good = ~np.isnan(z)
    return x, np.interp(x, x[good], z[good])


def splitter():
    x, z = outline(0.145, True)
    z = np.convolve(np.pad(z, 3, "edge"), np.ones(7) / 7, "valid")
    x, z = np.r_[-x[:0:-1], x], np.r_[z[:0:-1], z]
    rings = [A([(q, 0.098, r - 0.040), (q, 0.104, r - 0.046), (q, 0.110, r - 0.040), (q, 0.114, r + 0.10), (q, 0.098, r + 0.10)]) for q, r in zip(x, z)]
    lip = loft(rings, 40)
    return lip


def skirts():
    out = []
    for s in (-1, 1):
        r = [A([(s * 0.86, 0.098), (s * (0.955 + 0.02 * np.sin(t * np.pi)), 0.100), (s * (0.958 + 0.02 * np.sin(t * np.pi)), 0.107), (s * 0.86, 0.118)]) for t in np.linspace(0, 1, 15)]
        out.append(loft([np.c_[q, np.full(4, z)] for q, z in zip(r, np.linspace(-0.90, 0.90, 15))], 40))
    return join(out)


def diffuser():
    r = []
    for x in np.linspace(-0.70, 0.70, 15):
        r.append(A([(x, 0.120, 1.55), (x, 0.200, 1.90), (x, 0.315, 2.13), (x, 0.330, 2.13), (x, 0.215, 1.89), (x, 0.135, 1.55)]))
    plate = loft(r, 40)
    fins = []
    for x in (-0.52, -0.31, -0.105, 0.105, 0.31, 0.52):
        o = A([(1.60, 0.112), (2.08, 0.132), (2.165, 0.20), (2.165, 0.318), (1.90, 0.205), (1.60, 0.128)])
        fins.append(loft([np.c_[np.full(6, x + d), o[:, 1], o[:, 0]] for d in (-0.004, 0.004)], 30))
    back = box((0.98, 0.12, 0.02), 0.004).moved((0, 0.375, 2.03))
    return plate + join(fins), back


def exhaust():
    pipe, inner = [], []
    for s in (-1, 1):
        p = [(0.0, 0.050), (0.235, 0.052), (0.240, 0.050), (0.236, 0.0465), (0.10, 0.045)]
        pipe.append(revolve(p, 40).moved((s * 0.066, 0.392, 1.955), turn("y", -90)))
        inner.append(revolve([(0.05, 0.0), (0.05, 0.046)], 24).moved((s * 0.066, 0.392, 1.955), turn("y", -90)))
    m = join(inner)
    m.nrm[:] = [0, 0, 1]
    return join(pipe), facing(m)


def wiper():
    line = []
    for x in np.linspace(-0.46, 0.34, 21):
        z = -0.86 + 0.10 * (x + 0.05) ** 2 + 0.02 * (x + 0.46)
        line.append((x, roof_y(abs(x), z) + 0.011, z))
    blade = tube(line, 0.005, 8)
    arm = tube(bend([(-0.10, roof_y(0.10, -0.905) + 0.016, -0.915), (-0.02, roof_y(0.02, -0.88) + 0.03, -0.875), line[12]], 6), [*np.linspace(0.010, 0.006, 13)], 8)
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
    pins = [revolve([(0.0, 0.017), (0.004, 0.016), (0.005, 0.010), (0.010, 0.006), (0.0105, 0.0)], 20).moved(rot=turn("z", 90)).moved((x, float(body_top(A([x]), A([z]))[0]), z)) for x, z in ((0.40, -1.80), (0.46, -0.98))]
    ring = [(0.017 * np.cos(t), 0.017 * np.sin(t)) for t in np.linspace(0, 2 * np.pi, 25)]
    hook = tube([(0.33 + x, 0.41 + y, -2.215) for x, y in ring], 0.0045, 8, False)
    fin = loft([np.c_[A([(0.0, -0.05), (0.006, 0.0), (0.0, 0.05), (-0.006, 0.0)]) * [k, k * 1.0], np.zeros(4)][:, [0, 2, 1]] + [0, roof_y(0, 0.50) + y, 0.50 + 0.03 * j] for j, (k, y) in enumerate(((1.0, -0.004), (0.8, 0.02), (0.45, 0.045)))], 50)
    return grip, join(pins), hook, fin


def plate():
    b = box((0.50, 0.115, 0.006), 0.003, 2)
    return b.moved((0, 0.520, 2.212), turn("x", 4))


def intakes(front):
    grid, dark = [], []
    along = lambda p: (p[:, 2], p[:, 1])
    for region, deep, plane in ((bleche.mouth, 0.16, comb.__defaults__[0]), (bleche.gill, 0.05, comb.__defaults__[0]),
                                (bleche.vent, 0.06, comb.__defaults__[0]), (bleche.scoop, 0.12, along)):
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
        ("trim", tray.both()), ("chrome", rings.both()), ("lens", lenses.both()), ("lamp", strip.both()),
        ("carbon", skirts()), ("carbon", floor), ("under", back + soot + dark), ("chrome", pipe), ("trim", wiper() + fin),
        ("paint", grip.both()), ("nut", pins.both()), ("plate", plate()), ("trim", grid),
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
