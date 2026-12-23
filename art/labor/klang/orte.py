"""Rechnet Plätze für Fackeln, Schänke und Wasserfall aus der Landschaft und druckt sie als TOML
python art/labor/klang/orte.py"""

import numpy as np
from welt import F, GANG, boden, fest, hohl


def wand(p, d):
    """Vom Punkt in der Luft in Richtung d bis zum Fels"""
    p, d = np.array(p, F), np.array(d, F) / np.linalg.norm(d)
    for t in np.arange(0, 20, 0.02):
        if fest((p + d * t)[None].astype(F))[0] < 0.02:
            q = p + d * t
            e = 0.05
            n = np.array(
                [
                    fest((q + np.eye(3)[k] * e)[None].astype(F))[0]
                    - fest((q - np.eye(3)[k] * e)[None].astype(F))[0]
                    for k in range(3)
                ]
            )
            return q, n / np.linalg.norm(n)
    return None, None


def fackel(p, d):
    q, n = wand(p, d)
    q = q + n * 0.2
    yaw = np.degrees(np.arctan2(-n[0], -n[2])) + 180
    print(f"""[[entity]]
model = "klang_fackel"
tags = ["torch"]
pos = [{q[0]:.2f}, {q[1]:.2f}, {q[2]:.2f}]
rot = [{yaw % 360:.0f}, 0, 0]
fire = {{ pos = [0, 0.1, 0], scale = 0.2, power = 5 }}""")


for i, (seite, k, u) in enumerate(((1, 0, 0.75), (-1, 1, 0.8), (1, 2, 0.8), (-1, 3, 0.7), (1, 4, 0.75))):
    a, b = np.array(GANG[k], float), np.array(GANG[k + 1], float)
    d = b - a
    p = a + d * u
    fackel((p[0], 1.75, p[2]), (d[2] * seite * -1, 0, d[0] * seite))
for x, z, dx, dz in ((3, -38, 1, 0.1), (-8, -40, -1, 0.2), (5, -46, 0.6, -0.6)):
    fackel((x, 2.0, z), (dx, 0, dz))
x, z = np.meshgrid(np.linspace(6, 13, 15), np.linspace(5, 11, 13))
h = boden(x.ravel().astype(F), z.ravel().astype(F))
print("# Schänke: Boden", h.min(), h.max(), "Tür", boden(np.array([5.9], F), np.array([8.0], F)))
for y in (0, 3, 6, 8, 9, 10, 11):
    print(
        "# Wand hinter dem Fall",
        y,
        wand((-3.5, y + 0.0, -46), (0, 0, -1))[0],
        "Decke",
        wand((-3.5, 3, -50), (0, 1, 0))[0],
    )
print(
    "# hier geht der Held",
    [float(hohl(np.array([[x, 1, z]], F))[0]) for x, z in ((0, -1), (2.6, -11), (-0.4, -29), (-1, -38))],
)
