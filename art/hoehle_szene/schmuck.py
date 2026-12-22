"""Banner, Gebetsfahnen, Glocken, Ampeln und Lotoslichter"""

import numpy as np

from hoehle_form import WASSER, hohl
from sdf import F
from .buch import WARM, strahl


def behang(r, ding):
    """Banner, Gebetsfahnen und Glocken"""
    # ---------------------------------------------------------------- Banner, Fahnen, Glocken
    for x, z, w, m, g in (
        (-8.8, -33.5, 180, 0, 1.5),
        (8.8, -33.5, 180, 0, 1.5),
        (-13.6, -33, 170, 1, 1.4),
        (13.8, -33, 190, 1, 1.4),
    ):
        p, n, t = strahl((x, 14, z), (0, 1, 0))
        y = 17.5
        ding(f"hoehle_banner{m}", (x, y, z), w, g, wind=True, tags=["banner"])
        for e in (-1, 1):
            y1 = y + 6
            ding("hoehle_kette", (x + e * 1.2 * g, y + 30, z), 0, (1.2, 5.0, 1.2))

    def fahnen(a, b, m, lang):
        a, b = np.array(a, float), np.array(b, float)
        v = b - a
        L = np.linalg.norm(v)
        yaw = np.degrees(np.arctan2(-v[2], v[0]))
        ding(
            f"hoehle_fahnen{m}",
            a,
            yaw,
            L / lang,
            0,
            np.degrees(np.arcsin(v[1] / L)),
            wind=True,
            rt=False,
            tags=["fahnen"],
        )

    for w0, y0, w1, y1 in (
        (38, 27, 142, 25),
        (55, 30, 160, 24),
        (20, 24, 120, 30),
        (-28, 21, 62, 17),
        (208, 20, 118, 17),
    ):
        E = []
        for w, y in ((w0, y0), (w1, y1)):
            a = np.radians(w)
            p, n, t = strahl((0, y, -2), (np.cos(a), 0, np.sin(a)))
            E.append(p[0])
        fahnen(*E, 2, 54.0)
    for x, z, y in ((-14, 9, 17), (15.5, 7, 19), (-9, 21, 14), (10, 21.5, 14.5), (-21, -8, 21), (22, -7, 20)):
        p, n, t = strahl((x, 22, z), (0, 1, 0))
        y1 = p[0, 1]
        ding("hoehle_glocke", (x, y, z), r.uniform(0, 360), 1.35, tags=["glocke"])
        ding("hoehle_kette", (x, y1, z), 0, (1.3, (y1 - y) / 6, 1.3))


def ampeln(r, ding, licht):
    """Ampeln in allen Höhen und Lotoslichter auf dem schwarzen Wasser"""
    N = 74
    a = r.uniform(0, 2 * np.pi, N)
    R = r.uniform(21.5, 36, N)
    O = np.stack([R * np.cos(a), np.full(N, 11.0), -3 + R * np.sin(a)], 1).astype(F)
    O = O[(hohl(O) < -2.2) & ~((np.abs(O[:, 0]) < 9) & (O[:, 2] < 0))]
    p, n, t = strahl(O, (0, 1, 0))
    for o, q in zip(O, p):
        y = r.uniform(5, 24) if r.random() < 0.6 else r.uniform(4, 10)
        if y < q[1] - 4 and not (abs(o[0]) < 8 and o[2] > 8):
            ding(
                "hoehle_ampel",
                (o[0], y, o[2]),
                r.uniform(0, 360),
                (1.5, 1.5, 1.5),
                0,
                0,
                glow=1,
                tags=["lampen"],
                rt=False,
            )
    for w in (38, 60, 122, 146, 172, 200, -16, 8, -52, 232):
        for _ in range(r.integers(5, 10)):
            a = np.radians(w + r.normal(0, 5))
            R = r.uniform(21.6, 28)
            x, z = R * np.cos(a), R * np.sin(a)
            if abs(x) > 5 or z > 0:
                ding(
                    "hoehle_lotos",
                    (x, WASSER + 0.01, z),
                    r.uniform(0, 360),
                    r.uniform(1.2, 1.9),
                    glow=1,
                    tags=["lampen"],
                )
        a = np.radians(w)
        licht((24.5 * np.cos(a), 0.5, 24.5 * np.sin(a)), WARM, 4, 0.5, 9, 0.08)
