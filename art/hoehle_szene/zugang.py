"""Der Stollen vom Tor zur Arena"""

import numpy as np

from hoehle_form import weg_h, weg_w, weg_x, weg_y
from .buch import JADE, WARM, gier, strahl


def nischen(r, ding, licht, wand):
    """Nischen mit Figuren und Lampen"""
    for z, s, m in ((87, 1, 0), (80, -1, 1), (74.5, 1, 0), (55, -1, 0), (47.5, 1, 1), (41, -1, 0)):
        p, n = wand(z, s, 1.3, 1.1)
        yaw = gier(n * [1, 0, 1])
        y = float(weg_y(z))
        q = np.array([p[0], y + 0.45, p[2]])
        ding("hoehle_nische", q - n * [1, 0, 1] * 0.30 - [0, 0.75, 0], yaw, 0.52)
        if m:
            ding("hoehle_fluegelwesen", q - n * [1, 0, 1] * 0.18, yaw, 1.7)
        else:
            ding("hoehle_buddha_ganz", q - n * [1, 0, 1] * 0.18 - [0, 0.1, 0], yaw, 0.98)
        v = n * [1, 0, 1]
        ding(
            f"hoehle_lampen{r.integers(0, 2)}",
            q + v * 0.42 - [0, 0.43, 0],
            yaw,
            1.15,
            glow=1,
            tags=["lampen"],
            rt=False,
        )
        licht(q + v * 0.95 + [0, 0.45, 0], WARM, 6, 0.12, 12, 0.12)


def schrein(r, ding, licht, wand):
    """Schreinkammer: großes Relief, Räuchergefäß, Lampen am Wasser"""
    p, n = wand(64, 1, 2.0, 2.4)
    yaw = gier(n * [1, 0, 1])
    ding("hoehle_paradies", p - n * 0.1 + [0, -1.1, 0], yaw, 1.6)
    ding("hoehle_rahmen", p - n * 0.1 + [0, -1.1, 0], yaw, 1.6)
    y = -0.7
    v = n * [1, 0, 1]
    ding("hoehle_raeucher", p * [1, 0, 1] + v * 1.7 + [0, y, 0], yaw, 0.8, glow=0)
    for e in (-2.2, -1.2, 1.3, 2.4):
        ding(
            f"hoehle_lampen{r.integers(0, 3)}",
            p * [1, 0, 1] + v * r.uniform(0.7, 1.1) + np.array([-v[2], 0, v[0]]) * e + [0, y + 0.28, 0],
            yaw,
            1.2,
            glow=1,
            tags=["lampen"],
            rt=False,
        )
    licht(p * [1, 0, 1] + v * 1.4 + [0, y + 1.3, 0], WARM, 9, 0.25, 14, 0.1)
    p, n = wand(67, -1, 1.6, 2.0)
    ding("hoehle_versammlung", p - n * 0.08 + [0, -0.6, 0], gier(n * [1, 0, 1]), 1.35)
    ding("hoehle_rahmen", p - n * 0.08 + [0, -0.6, 0], gier(n * [1, 0, 1]), (1.35, 1.02, 1.2))
    licht(p + n * 1.1 - [0, 0.9, 0], WARM, 4, 0.2, 10, 0.1)


def bewuchs(r, ding, wand):
    """Leuchtpilze, Kristalle, Tropfsteine, Wurzeln, Steine"""
    for z in np.arange(29, 98, 0.55):
        s = r.choice([-1, 1])
        m = r.random()
        y = float(weg_y(z))
        x = float(weg_x(z))
        w = float(weg_w(z))
        if m < 0.22:
            p, n = wand(z, s, r.uniform(0.05, 1.3))
            ding(
                f"hoehle_pilze{r.integers(0, 2)}",
                p - n * 0.03,
                r.uniform(0, 360),
                r.uniform(0.3, 0.85),
                0,
                -np.degrees(np.arcsin(np.clip(n[0], -1, 1))) * 0.35,
                glow=1,
                tags=["pilze"],
                rt=False,
            )
        elif m < 0.50:
            ding(
                r.choice(
                    ["rock_moss_set_01_rock01", "rock_moss_set_01_rock04", "rock_moss_set_02_rock11", "boulder_01"]
                ),
                (x + s * w * r.uniform(0.86, 1.05), y - 0.05, z),
                r.uniform(0, 360),
                r.uniform(0.3, 0.8),
                r.normal(0, 8),
                r.normal(0, 8),
            )
        elif m < 0.56:
            ding(
                f"hoehle_stumpf{r.integers(0, 2)}",
                (x + s * w * r.uniform(0.85, 1.0), y, z),
                r.uniform(0, 360),
                r.uniform(0.22, 0.5),
            )
        o = np.array([x + r.uniform(-1, 1) * w * 0.75, y + 2, z])
        p, n, t = strahl(o, (0, 1, 0))
        p = p[0]
        if r.random() < 0.55:
            g = r.uniform(0.12, 0.32)
            ding(
                f"hoehle_zapfen{r.integers(0, 5)}",
                p + [0, 0.3 * g, 0],
                r.uniform(0, 360),
                (g, g * r.uniform(0.6, 1.2), g),
            )
        if r.random() < 0.20:
            ding(
                f"hoehle_wurzel{r.integers(0, 2)}",
                p + [0, 0.05, 0],
                r.uniform(0, 360),
                r.uniform(0.22, 0.5),
                0,
                0,
                tags=["wurzel"],
            )
    for i, z in enumerate((92, 70, 60, 36)):
        p, n = wand(z, (-1) ** i, 0.4)
        ding(
            "hoehle_kristall0",
            p - n * 0.1,
            r.uniform(0, 360),
            0.55,
            name=f"kristall_s{i + 1}",
            tags=["kristall"],
            glow=1,
            light=dict(pos=[0, 0.5, 0], color=JADE, power=3.5, radius=0.25, range=9),
        )


def weglampen(ding, licht):
    """Lampen auf dem Weg zum Tor"""
    for z, s in ((33, 1), (31, -1)):
        x = float(weg_x(z)) + s * (float(weg_w(z)) - 0.5)
        ding("hoehle_lampen1", (x, float(weg_y(z)), z), 90, 1.3, glow=1, tags=["lampen"], rt=False)
        licht((x, float(weg_y(z)) + 0.9, z), WARM, 9, 0.25, 13, 0.1)
    for z in (89, 82, 56, 50, 43):
        licht((float(weg_x(z)), float(weg_y(z)) + float(weg_h(z)) * 0.72, z), [0.42, 0.60, 0.80], 1.6, 0.8, 10)


def huellen(huelle):
    """Hüllen: Wände und Decke, damit weder Held noch Kamera in den Fels geraten"""
    zs = np.arange(27.5, 104, 1.5)
    for z in zs:
        x, w, y, h = float(weg_x(z)), float(weg_w(z)), float(weg_y(z)), float(weg_h(z))
        dx = float(weg_x(z + 0.75) - weg_x(z - 0.75)) / 1.5
        yaw = np.degrees(np.arctan(dx))
        c = np.cos(np.arctan(dx))
        q = np.array([c, 0, -np.sin(np.arctan(dx))])
        for s in (-1, 1):
            p = np.array([x, 0, z]) + q * s * (w * 0.90 + 0.6 - 0.0)
            huelle("box", (0.6, h * 0.5, 1.0), (p[0], y + h * 0.5, p[2]), yaw)
        huelle("box", (w + 1.0, 0.6, 1.0), (x, y + h * 0.93 + 0.5, z), yaw)


def stollen(r, ding, licht, huelle):
    def wand(z, seite, hoch, breit=0):
        """Punkt an der Stollenwand auf Höhe hoch über dem Boden"""
        o = np.array([[float(weg_x(z)), float(weg_y(z)) + hoch, z]])
        dx = float(weg_x(z + 0.5) - weg_x(z - 0.5))
        d = np.array([seite, 0, -seite * dx])
        d /= np.linalg.norm(d)
        q = np.array([-d[2], 0, d[0]])
        if breit:
            o = np.vstack(
                [o + q * a + [0, b, 0] for a in np.linspace(-breit, breit, 5) for b in (-0.6 * hoch, 0, 0.5 * hoch)]
            )
            p, n, t = strahl(o, d)
            return np.array([o[0][0] * 0 + float(weg_x(z)), float(weg_y(z)) + hoch, z]) + d * float(
                np.percentile(t, 25)
            ), -d
        p, n, t = strahl(o, d)
        return p[0], n[0]

    nischen(r, ding, licht, wand)
    schrein(r, ding, licht, wand)
    bewuchs(r, ding, wand)
    weglampen(ding, licht)
    huellen(huelle)
