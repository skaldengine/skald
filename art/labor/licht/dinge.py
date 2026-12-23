"""Kerze, Laterne, Leuchtschirm, Scheibe, Stab, Strahler und Sockel für die Lichtszene.
python art/labor/licht/dinge.py"""

from form import *

EISEN, MESSING, HOLZ = "licht_eisen", "licht_messing", "licht_holz"


def kerze():
    """Schwebende Kerze, Ursprung am Docht"""
    r = np.random.default_rng(4)
    w = np.linspace(0, 2 * np.pi, 20, endpoint=False)
    y = np.linspace(0, 1, 16)
    lauf = np.zeros((16, 20))
    for _ in range(5):
        a, ende, k = r.uniform(0, 2 * np.pi), r.uniform(0.25, 0.8), r.uniform(0.0025, 0.005)
        d = np.abs((w - a + np.pi) % (2 * np.pi) - np.pi)
        lauf += np.exp(-((d / 0.28) ** 2))[None] * k * (np.clip((y - 1 + ende) / 0.1, 0, 1))[:, None]
    rad = 0.021 + lauf - 0.002 * (1 - y[:, None]) ** 2
    p = np.stack([rad * np.cos(w), np.repeat(y[:, None] * 0.20 - 0.215, 20, 1), -rad * np.sin(w)], -1)
    mulde = [(0.0205, -0.015), (0.017, -0.012), (0.013, -0.019), (0.0, -0.022)]
    out = [gitter("licht_wachs", p, zu=(False, True)), dreh("licht_wachs", mulde, 20)]
    out.append(dreh("licht_wachs", [(0.0, -0.217), (0.019, -0.215)], 20))
    out.append(dreh("licht_docht", [(0.0014, -0.021), (0.0013, -0.004), (0.0, -0.003)], 6))
    fl = [
        (0.0, -0.006),
        (0.0042, -0.001),
        (0.0062, 0.006),
        (0.0058, 0.013),
        (0.0036, 0.022),
        (0.0014, 0.031),
        (0, 0.038),
    ]
    out.append(dreh("licht_flamme", fl, 12))
    return out


def laterne():
    """Sechseckige Handlaterne, Ursprung am Ring"""
    out, h0, h1, r = [], -0.40, -0.14, 0.078
    six = np.arange(6) * np.pi / 3
    platte = lambda y0, k: [(0, y0), (k, y0), (k + 0.006, y0 + 0.005), (k, y0 + 0.012), (0, y0 + 0.012)]
    out.append(dreh(EISEN, platte(h0 - 0.012, 0.094), 6))
    dach = [(0.098, h1), (0.104, h1 + 0.006), (0.098, h1 + 0.012), (0.055, h1 + 0.058), (0.05, h1 + 0.064)]
    dach += [(0.05, h1 + 0.078), (0.036, h1 + 0.094), (0.012, h1 + 0.104), (0.0, h1 + 0.105)]
    out += [dreh(EISEN, dach, 6), dreh(EISEN, [(0, h1 - 0.001), (0.098, h1)], 6, dreh=True)]
    for w in six:
        c, s = np.cos(w), -np.sin(w)
        out.append(zug(EISEN, [(c * r * 1.08, y, s * r * 1.08) for y in (h0, h1)], kreis(0.0065, 8), (0, 0, 1)))
    for y in (h0 + 0.075, h1 - 0.06):
        p = [(np.cos(w) * r * 1.08, y, -np.sin(w) * r * 1.08) for w in six]
        for a, b in zip(p, p[1:] + p[:1]):
            out.append(zug(EISEN, [a, b], kreis(0.0035, 6)))
    out.append(dreh("licht_scheibe", [(r, h0 + 0.002), (r, h1 - 0.002)], 6))
    w = np.linspace(0, 2 * np.pi, 28, endpoint=False)
    ring = lambda r, y: np.stack([np.cos(w) * r, y + np.sin(w) * r, 0 * w], 1)
    out.append(zug(EISEN, ring(0.034, 0), kreis(0.0045, 8), (0, 0, 1), zu=True))
    return out


def schirm():
    """Papierschirm in einem Holzrahmen, 1.1 × 1.9 m, Ursprung am Boden, Blick nach +z. Das Papier ist die Lampe"""
    b, h, y0 = 0.55, 1.9, 0.12
    out = []
    for s in (-1, 1):
        out.append(kasten(HOLZ, (s * b, 0.04, -0.03), (s * (b + 0.055), y0 + h + 0.055, 0.03)))
        out.append(kasten(HOLZ, (s * (b + 0.0), 0, -0.22), (s * (b + 0.055), 0.05, 0.22), 0.012))
    for y in (y0 - 0.055, y0 + h):
        out.append(kasten(HOLZ, (-b, y, -0.027), (b, y + 0.055, 0.027)))
    for x in np.linspace(-b, b, 5)[1:-1]:
        out.append(kasten(HOLZ, (x - 0.008, y0, 0.008), (x + 0.008, y0 + h, 0.024), 0.002))
    for y in np.linspace(y0, y0 + h, 8)[1:-1]:
        out.append(kasten(HOLZ, (-b, y - 0.008, 0.007), (b, y + 0.008, 0.022), 0.002))
    out.append(kasten("licht_papier", (-b, y0, -0.012), (b, y0 + h, -0.006), 0.001))
    return out


def scheibe():
    """Bronzering um eine leuchtende Scheibe von 1.5 m, Ursprung in ihrer Mitte, Blick nach +z"""
    w = np.linspace(0, 2 * np.pi, 120, endpoint=False)
    k = 1 + 0.012 * np.cos(w * 24)
    pr = [
        (-0.05, -0.05),
        (-0.055, 0.02),
        (-0.03, 0.045),
        (-0.012, 0.03),
        (0.012, 0.03),
        (0.03, 0.045),
        (0.055, 0.02),
        (0.05, -0.05),
    ]
    weg = np.stack([np.cos(w) * 0.79 * k, np.sin(w) * 0.79 * k, 0 * w], 1)
    out = [zug(MESSING, weg, pr, (0, 0, 1), zu=True)]
    m = np.eye(3)[[0, 2, 1]] * [[1], [1], [-1]]
    for a in np.arange(12) * np.pi / 6:
        knauf = dreh(MESSING, [(0.034, 0), (0.036, 0.012), (0.026, 0.03), (0.0, 0.04)], 14)
        out.append(
            bewegt(knauf, np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]]), (np.cos(a) * 0.79, np.sin(a) * 0.79, 0.03))
        )
    out.append(dreh(EISEN, [(0.80, 0), (0.80, 0.012), (0, 0.012)], 64))
    hinten = out.pop()
    out.append(bewegt(hinten, np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]]), (0, 0, -0.03)))
    return out


def stab():
    """Halter für einen leuchtenden Stab von 1.6 m, Ursprung am Boden, der Stab steht senkrecht"""
    fuss = [
        (0.17, 0),
        (0.17, 0.03),
        (0.15, 0.045),
        (0.09, 0.07),
        (0.05, 0.12),
        (0.045, 0.2),
        (0.055, 0.23),
        (0.034, 0.26),
        (0.0, 0.26),
    ]
    kopf = [(0.0, 1.86), (0.034, 1.86), (0.05, 1.885), (0.044, 1.92), (0.02, 1.96), (0.012, 2.0), (0.0, 2.02)]
    out = [dreh(MESSING, fuss, 40), dreh(MESSING, kopf, 28)]
    for w in (0.6, 0.6 + 2 * np.pi / 3, 0.6 + 4 * np.pi / 3):
        out.append(
            zug(MESSING, [(np.cos(w) * 0.05, y, np.sin(w) * 0.05) for y in (0.2, 1.9)], kreis(0.0045, 8), (0, 0, 1))
        )
    return out


def strahler():
    """Gehäuse mit Linse, Ursprung an der Linse, strahlt nach -z"""
    m = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]])  # y → -z
    k = [
        (0.0, -0.34),
        (0.05, -0.335),
        (0.09, -0.30),
        (0.095, -0.26),
        (0.10, -0.12),
        (0.115, -0.09),
        (0.115, 0.05),
        (0.122, 0.055),
    ]
    k += [(0.122, 0.07), (0.108, 0.07), (0.105, 0.0), (0.098, -0.01)]
    out = [bewegt(dreh(MESSING, k, 40), m)]
    out.append(bewegt(dreh("licht_linse", [(0.1, -0.012), (0.07, 0.004), (0.0, 0.012)], 32), m))
    for i in range(5):
        r = 0.108
        w = np.linspace(0, 2 * np.pi, 40, endpoint=False)
        out.append(
            zug(
                EISEN,
                np.stack([np.cos(w) * r, np.sin(w) * r, 0 * w + 0.15 + i * 0.025], 1),
                kreis(0.005, 6),
                (0, 0, 1),
                zu=True,
            )
        )
    return out


def sockel():
    p = [
        (0.52, 0),
        (0.52, 0.10),
        (0.47, 0.13),
        (0.42, 0.17),
        (0.40, 0.20),
        (0.40, 0.78),
        (0.42, 0.81),
        (0.48, 0.85),
        (0.50, 0.88),
    ]
    p += [(0.50, 0.96), (0.485, 0.975), (0.0, 0.98)]
    return [dreh("licht_zier", p, 8)]


def kugeln():
    """Drei Kugeln: matt, glänzend, metallisch. Zeigen Schatten, Spiegelbild und Glanz"""
    out = []
    for i, m in enumerate(("licht_matt", "licht_lack", "licht_metall")):
        t = np.linspace(0, np.pi, 40)
        out.append(dreh(m, np.stack([np.sin(t) * 0.24, 0.24 - np.cos(t) * 0.24], 1), 64, mitte=((i - 1) * 0.62, 0, 0)))
    return out


if __name__ == "__main__":
    for f in (kerze, laterne, schirm, scheibe, stab, strahler, sockel, kugeln):
        schreibe("licht_" + f.__name__, f())
