"""Tropfsteine, Kristalle und der Rand der Öffnung"""

import numpy as np

from hoehle_form import OEFFNUNG, SAEULEN, SONNE, hohl, ufer
from sdf import F, noise
from .buch import JADE, by, gier, richte, strahl


def tropfsteine(r, ding):
    """Zapfen an der Decke, dichter in Flecken, und Säulen an der Wand"""
    # ---------------------------------------------------------------- Tropfsteine
    N = 900
    a = r.uniform(0, 2 * np.pi, N)
    R = 41 * np.sqrt(r.uniform(0.02, 1, N))
    O = np.stack([R * np.cos(a), np.full(N, 24.0), -6 + R * np.sin(a)], 1).astype(F)
    O = O[hohl(O) < -2.5]
    p, n, t = strahl(O, (0, 1, 0))
    sp = p - (p @ SONNE)[:, None] * SONNE
    frei = (np.linalg.norm(sp, axis=1) > OEFFNUNG + 1.0) & (n[:, 1] < -0.35) & (t < 60)
    p = p[frei]
    dichte = noise(p, 0.11, 2, 0.5, 5)
    j = 0
    for q, dd in zip(p, dichte):
        if r.random() > np.clip(0.45 + 1.6 * dd, 0.05, 0.95):
            continue
        i = r.choice(5, p=[0.2, 0.22, 0.28, 0.18, 0.12])
        g = r.uniform(0.7, 1.5) * (1.35 if q[1] > 40 else 1.0)
        ding(
            f"hoehle_zapfen{i}",
            q + [0, 0.5 * g, 0],
            r.uniform(0, 360),
            (g, g * r.uniform(0.85, 1.5), g),
            r.normal(0, 1.5),
            r.normal(0, 1.5),
            tags=["zapfen"],
        )
        j += 1
    print("Zapfen", j)
    for w, y in [(r.uniform(-180, 180), r.uniform(12, 33)) for _ in range(46)]:
        a = np.radians(w)
        p, n, t = strahl((0, y, -5), (np.cos(a), 0.1, np.sin(a)))
        p, n = p[0], n[0]
        if np.hypot(p[0], p[2]) > 16 and abs(n[1]) < 0.8:
            g = r.uniform(0.8, 1.7)
            dreh, neig = r.uniform(-60, 60), r.normal(0, 4)
            if any(
                np.hypot(p[0] - cx, p[2] - cz) < cr + 4.5 for cx, cz, cr in SAEULEN
            ):  # an der runden Säule stünde ein Vorhang ab wie eine Platte: dort schlanke Zapfen
                for k in range(3):
                    u = n[[2, 1, 0]] * [1, 0, -1] * (k - 1) * 0.75 * g
                    ding(
                        f"hoehle_zapfen{(k + j) % 3}",
                        p + u - n * 0.1 + [0, 0.4 * k, 0],
                        dreh * (k + 1),
                        (g * 0.62, g * (0.9 + 0.25 * ((k * 2) % 3)), g * 0.62),
                        0,
                        neig * 0.4,
                        tags=["zapfen"],
                    )
            else:
                ding("hoehle_vorhang", p - n * 0.05 + [0, 1.5, 0], gier(n) + dreh * 0.22, g, 0, neig, tags=["zapfen"])


def kristalle(r, ding):
    """Jadekristalle mit eigenem Licht"""
    # ---------------------------------------------------------------- Jadekristalle
    for i, (x, z, g, m) in enumerate(
        (
            (-27.2, 6, 1.5, 2),
            (28, 4, 1.6, 2),
            (-24.5, -17, 1.7, 0),
            (25.5, -15.5, 1.6, 1),
            (-11.5, -30.5, 1.5, 2),
            (12, -31, 1.7, 2),
            (-17.5, 25, 1.3, 1),
            (18, 25.5, 1.4, 0),
        )
    ):
        rr = float(ufer(np.array([x]), np.array([z]))[0])
        a = np.arctan2(z, x)
        x, z = (rr + 0.4) * np.cos(a), (rr + 0.4) * np.sin(a)
        y = by(x, z)
        w = richte(x, z)
        ding(
            f"hoehle_kristall{m}",
            (x, y - 0.42 * g, z),
            r.uniform(0, 360),
            g * 1.3,
            0,
            0,
            name=f"kristall{i + 1}",
            tags=["kristall"],
            glow=1,
            light=dict(pos=[0, 2.6, 0], color=JADE, power=16, radius=0.6, range=16),
        )
        for _ in range(5):
            b, d = r.normal(0, 1.7, 2)
            ding(
                f"hoehle_kristall{r.integers(0, 2)}",
                (x + b, by(x + b, z + d) - 0.22, z + d),
                r.uniform(0, 360),
                r.uniform(0.4, 0.9),
                r.normal(0, 14),
                r.normal(0, 14),
                tags=["kristall_klein"],
                glow=0.7,
            )


def rand_oeffnung(r, ding):
    """Rand der Öffnung: Wurzeln, Farn, lose Blöcke"""
    e1 = np.cross(SONNE, [0, 0, 1.0])
    e1 /= np.linalg.norm(e1)
    e2 = np.cross(SONNE, e1)
    for i in range(46):
        a = r.uniform(0, 2 * np.pi)
        d = e1 * np.cos(a) + e2 * np.sin(a)
        o = SONNE * r.uniform(50, 60)
        p, n, t = strahl(o, d, 30)
        p, n = p[0], n[0]
        if i < 26:
            ding(
                f"hoehle_wurzel{r.integers(0, 3)}",
                p - n * 0.4,
                r.uniform(0, 360),
                r.uniform(1.0, 2.2),
                r.normal(0, 6),
                r.normal(0, 6),
                tags=["wurzel"],
            )
        elif i < 38:
            ding(
                r.choice(["rock_moss_set_01_rock02", "rock_moss_set_01_rock04", "boulder_01"]),
                p - n * 0.2,
                r.uniform(0, 360),
                r.uniform(1.4, 2.6),
                r.uniform(-40, 40),
                r.uniform(-40, 40),
                tags=["brocken"],
            )
        else:
            ding(f"fern_02_{r.choice(list('abcd'))}", p - n * 0.1, r.uniform(0, 360), r.uniform(1.5, 3), wind=True)
