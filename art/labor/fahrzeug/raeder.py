"""Räder, Scheiben und Sättel. Achse ist x, außen +x, Mitte des Rades im Ursprung."""

import numpy as np
from spline import A, through
from koerper import box, join, loft, revolve, rounded, tube, turn

RIM = 0.257  # Halbmesser der Felge an der Schulter, 20 Zoll


def tyre(r, w):
    """Reifen mit gewölbter Flanke, Felgenschutz, drei Rillen und Querkerben"""
    h = w / 2
    g = 0.0062
    out = [(-h * 0.80, RIM - 0.004), (-h * 0.90, RIM + 0.006), (-h * 0.965, RIM + 0.022), (-h, RIM + (r - RIM) * 0.52)]
    out += [(-h * 0.985, r - 0.026), (-h * 0.945, r - 0.012), (-h * 0.87, r - 0.0045)]
    tread = []
    for at in (-0.52, 0.0, 0.52):
        c = at * h
        y = lambda x: r - 0.004 * (x / h) ** 2
        tread += [(c - 0.0058, y(c)), (c - 0.0046, y(c) - g), (c + 0.0046, y(c) - g), (c + 0.0058, y(c))]
    out += tread + [(-x, y) for x, y in reversed(out)]
    # Zwischenpunkte, damit die Lauffläche rund bleibt
    m = [revolve(out, 144, uv=1.0)]
    # Kerben an der Schulter: dunkle, flache Keile knapp über der Lauffläche
    dark = []
    for k in range(48):
        for s in (-1, 1):
            notch = loft(
                [
                    np.c_[np.full(4, 0.0), *(rounded(0.0034, 0.010, 0.001, 0).T)] * [1, 1, 1] + [x * s * h, 0, 0]
                    for x in (0.62, 0.90)
                ]
            )
            pos = notch.pos
            pos[:, 1] = (
                r
                - 0.0036 * (pos[:, 0] / h) ** 2
                - 0.0092
                + (pos[:, 1] + 0.0017) * 0
                + (pos[:, 2] * 0 + 0.0094) * (pos[:, 1] > 0)
            )
            pos[:, 2] += (np.abs(pos[:, 0]) / h - 0.76) * 0.05 * s
            dark.append(notch.moved(rot=turn("x", k * 7.5 + (3.75 if s > 0 else 0))))
    # Schrift auf der Flanke: erhabene Balken als Andeutung zweier Schriftzüge
    text = []
    rng = np.random.default_rng(4)
    for start in (0, 180):
        a = start
        for _ in range(9):
            w0 = rng.uniform(2.2, 3.4)
            for q in range(rng.integers(2, 4)):
                bar = box((0.0012, 0.017, 0.0032), 0.0004, 1).moved((h * 0.992, (r + RIM) / 2 + 0.006, 0))
                text.append(bar.moved(rot=turn("x", a + q * 1.0)))
            hat = box((0.0012, 0.0032, 0.011), 0.0004, 1).moved(
                (h * 0.992, (r + RIM) / 2 + 0.006 + rng.choice([-0.007, 0.0, 0.007]), 0.004)
            )
            text.append(hat.moved(rot=turn("x", a)))
            a += w0 + 1.6
    return m[0], join(dark), join(text)


def rim(w, deep):
    """Zehn Doppelspeichen, konkav. `deep`: wie weit die Nabe hinter der Lippe liegt"""
    h = w / 2 - 0.012
    barrel = [(h, RIM - 0.002), (h + 0.006, RIM + 0.004), (h + 0.007, RIM - 0.006), (h - 0.002, RIM - 0.016)]
    barrel += [(h - 0.030, RIM - 0.024), (h - 0.055, RIM - 0.034), (-h + 0.04, RIM - 0.032), (-h, RIM - 0.012)]
    barrel += [
        (-h - 0.006, RIM + 0.004),
        (-h, RIM + 0.002),
        (-h + 0.03, RIM - 0.018),
        (h - 0.05, RIM - 0.020),
        (h - 0.02, RIM - 0.008),
    ]
    parts = [revolve(barrel, 120, closed=True)]
    face = through(
        [0.0, 0.06, 0.12, 0.20, RIM - 0.02], [h - deep, h - deep, h - deep * 0.80, h - deep * 0.30, h - 0.010]
    )
    for k in range(10):
        for s in (-1, 1):
            rings = []
            for t in np.linspace(0, 1, 9):
                q = 0.045 + (RIM - 0.026 - 0.045) * t
                # Zwei Beine laufen von der Nabe zum Rand auseinander
                a = s * np.radians(2.0 + 5.2 * t**1.1) * (1.0 if t > 0 else 1.0)
                wide, thick = 0.0125 - 0.0035 * np.sin(np.pi * t), 0.028 - 0.010 * t
                x = float(face(q))
                p = A(
                    [
                        (x - thick, -wide * 0.7),
                        (x - 0.006, -wide),
                        (x - 0.0012, -wide * 0.72),
                        (x, -wide * 0.35),
                        (x, wide * 0.35),
                        (x - 0.0012, wide * 0.72),
                        (x - 0.006, wide),
                        (x - thick, wide * 0.7),
                    ]
                )
                c, d = np.cos(a), np.sin(a)
                rings.append(np.c_[p[:, 0], q * c - p[:, 1] * d, q * d + p[:, 1] * c])
            parts.append(loft(rings, 30).moved(rot=turn("x", 36 * k)))
    x = h - deep
    hub = [
        (x - 0.10, 0.074),
        (x - 0.03, 0.074),
        (x - 0.008, 0.066),
        (x - 0.003, 0.058),
        (x - 0.003, 0.036),
        (x - 0.02, 0.034),
        (x - 0.02, 0.0),
    ]
    parts.append(revolve(hub, 60))
    # Zentralverschluss mit sechs Flanken
    ring = lambda r, x: np.c_[
        np.full(24, x),
        r * np.cos(np.linspace(0, 2 * np.pi, 24, False)),
        r * np.sin(np.linspace(0, 2 * np.pi, 24, False)),
    ]
    wave = 1 + 0.06 * np.sign(np.sin(np.linspace(0, 2 * np.pi, 24, False) * 6 + 0.1))[:, None]
    nut = [
        ring(0.034, x - 0.02),
        ring(0.034, x + 0.004) * [1, 1, 1],
        ring(0.030, x + 0.010),
        ring(0.021, x + 0.010),
        ring(0.019, x - 0.004),
    ]
    nut[1][:, 1:] *= wave
    nut[2][:, 1:] *= wave
    return join(parts), loft(nut, 30)


def disc(x):
    """Gelochte Scheibe mit Topf, dreht sich mit dem Rad"""
    r = 0.195
    ring = [
        (x + 0.017, 0.118),
        (x + 0.017, r - 0.002),
        (x + 0.015, r),
        (x - 0.015, r),
        (x - 0.017, r - 0.002),
        (x - 0.017, 0.118),
    ]
    pot = [(x + 0.012, 0.128), (x + 0.013, 0.112), (x + 0.028, 0.104), (x + 0.030, 0.0)]
    holes = []
    for k in range(60):
        a, q = 6 * k, 0.130 + 0.0125 * (k * 2 % 5)
        hole = revolve([(x + 0.0174, 0.0), (x + 0.0174, 0.0032)], 8)
        holes.append(hole.moved(rot=np.eye(3), by=(0, q, 0)).moved(rot=turn("x", a)))
    for m in holes:
        m.nrm[:] = [1, 0, 0]
        from koerper import facing

        facing(m)
    return revolve(ring, 96, closed=True), revolve(pot, 60), join(holes)


def caliper(x, front=True):
    """Sattel um die Scheibe, oben hinten. Dreht sich nicht"""
    r0, r1 = 0.120, 0.226
    half = 36 if front else 28
    rings = []
    for t in np.linspace(-1, 1, 15):
        a = np.radians(half * t)
        e = 1 - 0.35 * abs(t) ** 6
        w = 0.052 * (1 - 0.22 * abs(t) ** 5)
        top, low = r1 * (1 - 0.03 * abs(t) ** 4), r0 + 0.012 * abs(t) ** 3
        o = rounded(2 * w, (top - low) * e, 0.014, 4)
        q = (top + low) / 2 + o[:, 1]
        rings.append(np.c_[x + o[:, 0], q * np.cos(a), q * np.sin(a)])
    body = loft(rings, 40)
    back = turn("x", -100 if front else 80)
    bits = []
    for t in (-0.55, 0.0, 0.55):
        pin = revolve([(x + 0.050, 0.019), (x + 0.057, 0.018), (x + 0.058, 0.014), (x + 0.056, 0.0)], 20)
        bits.append(pin.moved((0, 0.172, 0)).moved(rot=turn("x", half * t)))
    line = tube([(x - 0.03, 0.215, 0.03), (x - 0.07, 0.20, 0.03), (x - 0.12, 0.17, 0.02)], 0.004, 8)
    return body.moved(rot=back), join(bits).moved(rot=back), line.moved(rot=back)


def wheel(r, w, deep):
    rubber, notch, text = tyre(r, w)
    metal, nut = rim(w, deep)
    x = w / 2 - 0.012 - deep - 0.062
    ring, pot, holes = disc(x)
    return [
        ("tyre", rubber),
        ("under", notch),
        ("tyre_text", text),
        ("rim", metal),
        ("nut", nut),
        ("disc", ring),
        ("trim", pot),
        ("under", holes),
    ], x
