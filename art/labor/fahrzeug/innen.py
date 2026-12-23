"""Innenraum: Wanne, Armaturenbrett, Lenkrad, Schalensitze, Käfig und eine Person am Steuer. Fahrerplatz links."""

import numpy as np
from form import A, Mesh
from koerper import bend, box, join, loft, revolve, rounded, tube, turn

SEAT = A([-0.37, 0.0, 0.0])
WHEEL_AT, WHEEL_TILT = A([-0.37, 0.715, -0.335]), 24


def rows(stations):
    """Ringe quer zur Fahrt aus (z, x-Mitte, y unten, y oben, Breite, Radius)"""
    return [np.c_[rounded(w, t - b, r, 5) + [x, (t + b) / 2], np.full(24, z)] for z, x, b, t, w, r in stations]


def shell(m):
    """Von innen gesehen"""
    return Mesh(m.pos, -m.nrm, m.tri[:, ::-1], m.uv)


def tub():
    """Boden, Wände und Schottwand als Kasten von innen"""
    r = [(-1.02, 0, 0.13, 0.66, 1.30, 0.05), (-0.60, 0, 0.13, 0.74, 1.50, 0.05), (0.45, 0, 0.13, 0.76, 1.54, 0.05), (0.80, 0, 0.13, 0.80, 1.44, 0.05)]
    k = shell(loft(rows(r), 50))
    # Oben offen
    up = k.nrm[k.tri].sum(1)[:, 1] > -1.2
    k.tri = k.tri[up | (k.pos[k.tri][:, :, 1].min(1) < 0.55)]
    tunnel = loft(rows([(-1.0, 0, 0.12, 0.42, 0.26, 0.05), (-0.45, 0, 0.12, 0.40, 0.24, 0.05), (0.30, 0, 0.12, 0.36, 0.22, 0.05), (0.80, 0, 0.12, 0.40, 0.24, 0.05)]), 40)
    shelf = loft(rows([(0.66, 0, 0.60, 0.80, 1.46, 0.04), (1.05, 0, 0.62, 0.83, 1.30, 0.04)]), 40)
    return k + tunnel, shelf


def dash():
    top = []
    for x in np.linspace(-0.76, 0.76, 33):
        # Hutze über den Instrumenten
        b = np.exp(-(((x + 0.37) / 0.20) ** 4))
        y = 0.800 - 0.05 * (x / 0.76) ** 2 + 0.035 * b
        z = -0.50 - 0.035 * b + 0.05 * (x / 0.76) ** 2
        p = A([(y - 0.075, -0.84), (y - 0.02, -0.74), (y + 0.004, z - 0.06), (y - 0.004, z - 0.012), (y - 0.03, z), (y - 0.06, z - 0.035), (y - 0.15, z - 0.045), (y - 0.21, z - 0.02), (y - 0.25, z - 0.05), (y - 0.30, z - 0.22), (y - 0.28, -0.84)])
        top.append(np.c_[np.full(len(p), x), p])
    pad = loft(top, 40)
    screen = box((0.235, 0.105, 0.012), 0.008).moved((-0.37, 0.762, -0.548), turn("x", -12))
    glow = box((0.215, 0.088, 0.002), 0.001, 1).moved((-0.37, 0.763, -0.5405), turn("x", -12))
    console = loft(rows([(-0.62, 0, 0.36, 0.66, 0.24, 0.03), (-0.48, 0, 0.36, 0.60, 0.23, 0.03), (-0.20, 0, 0.34, 0.45, 0.19, 0.03), (0.12, 0, 0.32, 0.41, 0.17, 0.03)]), 40)
    middle = box((0.20, 0.13, 0.010), 0.008).moved((0, 0.655, -0.505), turn("x", -25))
    middle_glow = box((0.185, 0.112, 0.002), 0.001, 1).moved((0, 0.6568, -0.4995), turn("x", -25))
    knobs = [revolve([(0.0, 0.013), (0.016, 0.0125), (0.018, 0.010), (0.018, 0.0)], 20).moved((x, 0.500 + 0.0, -0.385), turn("z", 90)) for x in (-0.06, 0.0, 0.06)]
    toggles = [box((0.010, 0.026, 0.008), 0.003, 2).moved((x, 0.555, -0.445), turn("x", -30)) for x in np.linspace(-0.07, 0.07, 6)]
    vents = []
    for x in (-0.66, -0.10, 0.10, 0.62):
        ring = revolve([(0.0, 0.044), (0.010, 0.043), (0.011, 0.038), (0.002, 0.036), (-0.02, 0.034)], 32).moved(rot=turn("y", -90))
        vents.append(ring.moved((x, 0.735 - 0.05 * (x / 0.76) ** 2, -0.535 + 0.05 * (x / 0.76) ** 2)))
    return pad + console, screen + middle, glow + middle_glow, join(knobs + toggles), join(vents)


def steering():
    """Lenkrad um den Ursprung, dreht sich um z. Oben und unten abgeflacht"""
    t = np.linspace(0, 2 * np.pi, 73)
    rx, ry = 0.168, 0.158
    p = np.c_[rx * np.sign(np.cos(t)) * np.abs(np.cos(t)) ** 0.85, ry * np.sign(np.sin(t)) * np.abs(np.sin(t)) ** 0.95, np.zeros(73)]
    p[:, 1] = np.maximum(p[:, 1], -0.132)
    thick = 0.0145 + 0.0025 * np.exp(-(((np.abs(np.cos(t)) - 0.9) / 0.12) ** 2))
    ring = tube(p, thick, 14, False)
    pad = loft([np.c_[rounded(0.13, 0.085, 0.030, 5) * k, np.full(24, z)] for k, z in ((0.9, -0.012), (1.0, 0.0), (1.0, 0.012), (0.93, 0.018))], 40)
    spokes = [loft([np.c_[rounded(0.030 + 0.012 * q, 0.012, 0.004, 3)[:, [1]] * 0 + x, rounded(0.036 - 0.010 * q, 0.012, 0.004, 3)] for q, x in ((0, s * 0.055), (0.5, s * 0.11), (1, s * 0.160))], 40) for s in (-1, 1)]
    paddles = [box((0.075, 0.050, 0.004), 0.002, 2).moved((s * 0.105, 0.035, -0.030), turn("z", s * 14)) for s in (-1, 1)]
    mark = tube(p[17:20] * [1.0, 1.0, 1], 0.0168, 14)
    column = revolve([(0.0, 0.030), (0.24, 0.036), (0.24, 0.0)], 20).moved(rot=turn("y", 90))
    buttons = [revolve([(0.018, 0.0075), (0.021, 0.0065), (0.0215, 0.0)], 14).moved(rot=turn("y", -90)).moved((x, y, 0)) for x in (-0.045, 0.045) for y in (-0.02, 0.0, 0.02)]
    return ring, pad + join(spokes) + column, join(paddles), mark, join(buttons)


def seat():
    """Schale mit Flügeln, Gurte"""
    line = bend([(0.36, -0.30), (0.27, -0.24), (0.225, -0.02), (0.25, 0.16), (0.40, 0.255), (0.62, 0.33), (0.82, 0.40), (0.945, 0.435)], 6)
    t = np.linspace(0, 1, len(line))
    half = np.interp(t, [0, 0.2, 0.45, 0.6, 0.80, 0.90, 1.0], [0.20, 0.22, 0.215, 0.225, 0.245, 0.165, 0.135])
    wing = np.interp(t, [0, 0.15, 0.40, 0.55, 0.78, 0.88, 1.0], [0.03, 0.10, 0.12, 0.11, 0.12, 0.10, 0.09])
    d = np.gradient(line, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    up = np.c_[-d[:, 1], d[:, 0]] * -1  # zur Person hin
    outer, inner = [], []
    for (y, z), h, w, (ny, nz) in zip(line, half, wing, up):
        x = np.linspace(-1, 1, 25)
        lift = w * np.clip((np.abs(x) - 0.55) / 0.45, 0, 1) ** 2
        px = h * np.sign(x) * np.minimum(np.abs(x) * 1.12, 1.0)
        a = np.c_[px, y + ny * lift, z + nz * lift]
        outer.append(a)
        inner.append(a + np.c_[-np.sign(x) * 0.012 * (np.abs(x) > 0.7), np.full(25, ny * 0.018), np.full(25, nz * 0.018)])
    outer, inner = A(outer), A(inner)
    ring = np.concatenate([inner, outer[:, ::-1]], 1)
    s = loft(ring, 45)
    pads = []
    for a, b, w in ((2, 14, 0.16), (17, 27, 0.155), (30, 34, 0.11)):
        q = [np.c_[rounded(2 * w, 0.034, 0.015, 4)[:, 0], rounded(2 * w, 0.034, 0.015, 4)[:, 1:] * up[[i]] + line[[i]] + up[[i]] * 0.028] for i in range(a, min(b, len(line)))]
        pads.append(loft(q, 45))
    belts = []
    for x in (-0.075, 0.075):
        p = bend([(x, 0.80, 0.42), (x, 0.79, 0.335), (x * 0.9, 0.62, 0.105), (x * 0.5, 0.42, 0.02), (0.0, 0.335, 0.0)], 8)
        n = A([0, 0.35, -0.94])
        belts.append(loft([A([q + [-0.024, 0, 0], q + [0.024, 0, 0], q + [0.024, 0, 0] + n * 0.003, q + [-0.024, 0, 0] + n * 0.003]) for q in p], 40))
    return s, join(pads), join(belts)


def cage():
    r = 0.019
    hoop = bend([(-0.66, 0.16, 0.47), (-0.665, 0.70, 0.49), (-0.555, 1.06, 0.50), (-0.35, 1.145, 0.50), (0.35, 1.145, 0.50), (0.555, 1.06, 0.50), (0.665, 0.70, 0.49), (0.66, 0.16, 0.47)], 8)
    out = [tube(hoop, r)]
    out.append(tube([(-0.62, 0.30, 0.48), (0.50, 1.08, 0.50)], r))
    for s in (-1, 1):
        out.append(tube([(s * 0.50, 1.10, 0.50), (s * 0.46, 0.80, 1.12)], r))
        out.append(tube(bend([(s * 0.50, 1.085, 0.49), (s * 0.49, 1.095, 0.12), (s * 0.480, 1.025, -0.12), (s * 0.545, 0.86, -0.38), (s * 0.60, 0.70, -0.58), (s * 0.66, 0.20, -0.70)], 8), r))
    return join(out)


def person():
    """Mensch im Overall mit Helm, sitzend"""
    def limb(p, r, n=16):
        return tube(bend(p, 6), np.interp(np.linspace(0, 1, len(bend(p, 6))), np.linspace(0, 1, len(r)), r), n)

    body = loft([np.c_[rounded(w, d, min(w, d) * 0.46, 6) * [1, 1], np.zeros(28)][:, [0, 2, 1]] + [0, y, z] for y, z, w, d in
                 [(0.29, 0.06, 0.30, 0.24), (0.36, 0.10, 0.34, 0.25), (0.48, 0.16, 0.33, 0.23), (0.62, 0.21, 0.39, 0.24), (0.72, 0.25, 0.42, 0.22), (0.785, 0.275, 0.32, 0.16), (0.82, 0.285, 0.14, 0.12)]], 60)
    suit = [body]
    glove, boot = [], []
    for s in (-1, 1):
        hand = A([s * 0.165, 0.735, -0.325])
        suit.append(limb([(s * 0.175, 0.735, 0.25), (s * 0.255, 0.60, 0.10), (s * 0.235, 0.62, -0.10), hand * [1, 1, 1] + [0, -0.01, 0.075]], [0.062, 0.052, 0.045, 0.034]))
        glove.append(limb([hand + [0, -0.01, 0.080], hand + [0, 0.0, 0.03], hand + [-s * 0.012, 0.022, -0.012], hand + [-s * 0.03, 0.012, -0.03]], [0.036, 0.040, 0.034, 0.018]))
        suit.append(limb([(s * 0.09, 0.32, 0.05), (s * 0.13, 0.42, -0.36), (s * 0.12, 0.30, -0.62), (s * 0.11, 0.22, -0.78)], [0.092, 0.075, 0.058, 0.045]))
        boot.append(limb([(s * 0.11, 0.235, -0.76), (s * 0.11, 0.19, -0.83), (s * 0.11, 0.25, -0.93), (s * 0.11, 0.30, -0.965)], [0.048, 0.050, 0.040, 0.026]))
    c = A([0, 0.985, 0.235])
    a = np.linspace(0, 2 * np.pi, 40, endpoint=False)
    helmet = []
    for t in np.linspace(0.06, np.pi - 0.62, 22):
        y, k = np.cos(t) * 0.142, np.sin(t)
        x, z = 0.122 * k * np.cos(a), 0.150 * k * np.sin(a)
        chin = np.clip(-y / 0.142, 0, 1) * np.clip(-np.sin(a), 0, 1) * 0.030
        helmet.append(np.c_[c[0] + x, c[1] + y + np.zeros(40), c[2] + z - chin])
    helmet = loft(helmet, 60)
    visor = []
    for t in np.linspace(1.12, 1.80, 9):
        b = np.linspace(-np.pi * 0.90, -np.pi * 0.10, 25)
        y, k = np.cos(t) * 0.142, np.sin(t)
        visor.append(np.c_[c[0] + 0.1245 * k * np.cos(b), c[1] + y + np.zeros(25), c[2] + 0.1525 * k * np.sin(b) - np.clip(-y / 0.142, 0, 1) * np.clip(-np.sin(b), 0, 1) * 0.030])
    visor = loft(visor, 60, closed=False)
    if (visor.nrm @ A([0, 0, -1])).sum() < 0:
        visor = Mesh(visor.pos, -visor.nrm, visor.tri[:, ::-1], visor.uv)
    return join(suit), join(glove + boot), helmet, visor


def build():
    base, shelf = tub()
    pad, screens, glow, metal, vents = dash()
    out = [("trim", base + shelf), ("dash", pad), ("under", screens), ("screen", glow), ("chrome", metal + vents), ("cage", cage())]
    s, pads, belts = seat()
    for x in (-1, 1):
        at = SEAT * [-x, 1, 1]
        out += [("carbon", s.moved(at)), ("seat", pads.moved(at)), ("belt", belts.moved(at))]
    suit, dark, helmet, visor = person()
    person_ = [("suit", suit.moved(SEAT)), ("seat", dark.moved(SEAT)), ("helmet", helmet.moved(SEAT)), ("visor", visor.moved(SEAT))]
    ring, pad, paddles, mark, buttons = steering()
    # Dreht sich, steht deshalb um den Ursprung
    round_ = [("seat", ring), ("dash", pad), ("carbon", paddles), ("belt", mark), ("lamp_red", buttons)]
    pedals = [box((0.055, 0.09, 0.008), 0.003, 2).moved((-0.37 + x, 0.26, -0.965), turn("x", -30)) for x in (-0.11, 0.02, 0.12)]
    return {"auto": out + [("chrome", join(pedals))], "fahrer": person_, "lenkrad": round_}
