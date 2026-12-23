"""Alles, was am Auto außen sitzt: Leuchten, Gitter, Spiegel, Flügel, Splitter, Diffusor, Auspuff, Wischer, Schild."""

import numpy as np
import bleche
from form import A, Mesh, cut
from karosse import body, body_top, roof_top
from koerper import bend, box, facing, join, loft, revolve, rounded, tube, turn


def hexagons(w, h, cell, at, rot=np.eye(3), bar=0.0016):
    """Wabengitter in der Ebene x–y"""
    out = []
    dx, dy = cell * 1.5, cell * np.sqrt(3)
    c = np.radians(np.arange(6) * 60)
    P = np.c_[np.cos(c), np.sin(c)]
    # Ein Steg je Kante, jede nur einmal
    for i in range(int(-w / 2 / dx) - 1, int(w / 2 / dx) + 2):
        for j in range(int(-h / 2 / dy) - 1, int(h / 2 / dy) + 2):
            m = A([i * dx, (j + 0.5 * (i % 2)) * dy])
            for k in range(3):
                a, b = m + P[k] * cell, m + P[k + 1] * cell
                if max(abs(a[0]), abs(b[0])) > w / 2 or max(abs(a[1]), abs(b[1])) > h / 2:
                    continue
                d = (b - a) / np.linalg.norm(b - a)
                n = A([-d[1], d[0]]) * bar
                q = A([[*(a - n), 0], [*(b - n), 0], [*(b + n), 0], [*(a + n), 0]])
                z = A([0, 0, 0.010])
                out.append((q, q + z, n / bar))
    pos, nrm, tri = [], [], []
    for q, r, n in out:
        for face, m in (([q[0], q[1], q[2], q[3]], [0, 0, -1]), ([q[3], q[2], r[2], r[3]], [*n, 0]), ([q[1], q[0], r[0], r[1]], [*-n, 0])):
            k = len(pos)
            pos += face
            nrm += [m] * 4
            tri += [(k, k + 1, k + 2), (k, k + 2, k + 3)]
    return facing(Mesh(pos, nrm, tri)).moved(at, rot)


def pocket(f, zs, r=0.02):
    """Schacht nach innen: f(z) gibt (Mitte x, y, Breite, Höhe)"""
    rings = []
    for z in zs:
        x, y, w, h = f(z)
        rings.append(np.c_[rounded(w, h, r, 5) + [x, y], np.full(24, z)])
    m = loft(rings, 40)
    return Mesh(m.pos, -m.nrm, m.tri[:, ::-1], m.uv)


def headlamp():
    """Gehäuse unter dem Glas, drei Linsen und ein Tagfahrlicht"""
    tray = cut(body.inner(0.055), bleche.lamp, 0.012, edge=False)
    wall = cut(body.inner(0.002), bleche.lamp, 0.010, wrap=0.0005, depth=0.058)
    # Nur die umgelegte Kante behalten
    n = len(cut(body.inner(0.002), bleche.lamp, 0.010, edge=False).pos)
    wall.tri = wall.tri[wall.tri.min(1) >= n]
    wall = Mesh(wall.pos, -wall.nrm, wall.tri[:, ::-1], wall.uv)
    lenses, rings, lamps = [], [], []
    for x, y, z, r in ((0.655, 0.585, -1.905, 0.034), (0.715, 0.625, -1.815, 0.031), (0.765, 0.660, -1.715, 0.027)):
        to = turn("y", -14) @ turn("x", 6)
        aim = to @ turn("y", 90)
        ring = revolve([(-0.06, r * 1.20), (0.004, r * 1.25), (0.006, r * 1.16), (0.0, r * 1.04), (-0.03, r * 0.9)], 40)
        ball = revolve([(0.012 * np.cos(t), r * np.sin(t)) for t in np.linspace(np.pi / 2, 0, 9)], 40)
        rings.append(ring.moved((x, y, z), aim))
        lenses.append(ball.moved((x, y, z), aim))
        lamps.append(revolve([(-0.004, r * 0.55), (-0.004, 0.0)], 24).moved((x, y, z), aim))
    # Leuchtband am unteren Rand
    lo = bend([(0.600, 0.535, -1.985), (0.665, 0.545, -1.955), (0.740, 0.580, -1.880), (0.800, 0.640, -1.760), (0.826, 0.690, -1.650)], 8)
    strip = tube(lo + A([-0.004, 0.012, 0.022]), 0.0052, 10)
    return tray + wall, join(rings), join(lenses), strip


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
    fins = []
    for s in (-1, 1):
        o = A([(-1.93, 0.29), (-1.70, 0.36), (-1.69, 0.335), (-1.945, 0.265)])
        fins.append(loft([np.c_[s * (0.800 + (o[:, 0] + 1.93) * 0.30 + d), o[:, 1], o[:, 0]] for d in (0.0, 0.055)], 30))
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
    back = box((1.42, 0.12, 0.02), 0.004).moved((0, 0.375, 2.03))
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


def intakes():
    grid, dark = [], []
    grid.append(hexagons(0.98, 0.20, 0.0105, (0, 0.255, -2.075)))
    dark.append(pocket(lambda z: (0, 0.255, 1.06, 0.21), (-2.10, -1.98, -1.80)))
    for s in (-1, 1):
        grid.append(hexagons(0.30, 0.26, 0.0105, (s * 0.685, 0.285, -1.905), turn("y", s * -28)))
        dark.append(pocket(lambda z: (s * 0.68, 0.285, 0.30, 0.27), (-1.93, -1.80, -1.70)))
        grid.append(hexagons(0.36, 0.24, 0.0105, (s * 0.66, 0.52, 2.02), turn("y", s * 25)))
        dark.append(pocket(lambda z: (s * 0.65, 0.52, 0.36, 0.25), (1.80, 1.90, 2.0)))
        q = pocket(lambda z: (0, 0.575, 0.18, 0.28), (0.0, 0.10, 0.16))
        dark.append(q.moved((s * 0.90, 0, 0.80), turn("y", s * -90)))
        # Lamellen im seitlichen Einlass
        for y in (0.50, 0.545, 0.59, 0.635):
            grid.append(box((0.012, 0.005, 0.15), 0.002, 1).moved((s * 0.875, y, 0.81), turn("z", s * 20)))
    return join(grid), join(dark)


def build():
    tray, rings, lenses, strip = headlamp()
    case, face, arm = mirror()
    blade, ends, necks = wing()
    floor, back = diffuser()
    pipe, soot = exhaust()
    grip, pins, hook, fin = handles()
    grid, dark = intakes()
    return [
        ("trim", tray.both()), ("chrome", rings.both()), ("lens", lenses.both()), ("lamp", strip.both()),
        ("paint", case.both()), ("mirror", face.both()), ("carbon", arm.both()),
        ("carbon", blade + ends), ("nut", necks), ("carbon", splitter()), ("carbon", skirts()),
        ("carbon", floor), ("under", back + soot + dark), ("chrome", pipe), ("trim", wiper() + fin),
        ("paint", grip.both()), ("nut", pins.both()), ("hook", hook), ("plate", plate()), ("trim", grid),
    ]
