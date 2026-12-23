"""Wald und Zäune der Laborszene: tausende Dinge als Zeilen von [[place]].
-> games/labor/scenes/szenen/{forest,fences}.toml.  python art/labor/szenen/wald.py"""

import os

import numpy as np

ZIEL = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../games/labor/scenes/szenen")) + "/"
KOPF = "# Written by art/labor/szenen/wald.py\n"
r = np.random.default_rng(4)
zahl = lambda v, n=2: f"{v:.{n}f}".rstrip("0").rstrip(".").replace("-0", "0" if abs(v) < 0.5 * 10**-n else "-0")


def weg(z):
    """Mitte des Weges durch das Dorf"""
    return 2.0 * np.sin(z * 0.09) - 0.4


def dichte(x, z):
    """Lichtungen und Dickicht"""
    v = np.sin(x * 0.11 + 1.3) * np.cos(z * 0.09 - 0.4) + 0.6 * np.sin(x * 0.043 - z * 0.061 + 2.0)
    return np.clip(0.55 + 0.5 * v, 0.05, 1)


def wald(n=3200):
    P = np.zeros((0, 2))
    zeilen = []
    while len(zeilen) < n:
        a, d = r.uniform(0, 2 * np.pi), 112 * np.sqrt(r.uniform(0.058, 1))
        x, z = d * np.cos(a), d * np.sin(a)
        if abs(x - weg(z)) < 4.5 or r.uniform() > dichte(x, z) * (1.25 - d / 150):
            continue
        if len(P) and np.min(np.hypot(*(P - [x, z]).T)) < 1.9:
            continue
        P = np.vstack([P, [x, z]])
        birke = r.uniform() < 0.22
        m = f"szenen_birke{r.integers(3)}" if birke else f"tree{r.integers(2)}"
        s = r.uniform(0.85, 1.25) if birke else r.uniform(0.7, 1.5)
        zeilen.append(
            f"{m} {zahl(x)} -0.1 {zahl(z)} {r.integers(360)} {zahl(r.normal(0, 1.6), 1)} {zahl(r.normal(0, 1.6), 1)} "
            f"{zahl(s)} {zahl(r.uniform())}"
        )
    zeilen.sort()
    return (
        KOPF
        + '[[place]]\nname = "forest"\ngroup = "nature"\nground = true\nwind = true\nsnow = 0.55\ntags = ["tree"]\n'
        + 'collider = { shape = "cylinder", size = [0.2, 2], offset = [0, 2, 0] }\n'
        + 'columns = "model x y z yaw pitch roll scale variation"\nrows = """\n'
        + "\n".join(zeilen)
        + '\n"""\n'
    )


def zaeune():
    """Zu beiden Seiten des Weges, mit Lücken vor den Häusern. Ein Feld ist 2,4 m lang."""
    t = KOPF
    for s, name in ((-1, "west"), (1, "east")):
        zeilen = []
        for k, z in enumerate(np.arange(-34, 40, 2.4)):
            if abs(z) < 19:
                continue
            x, dx = weg(z) + s * 3.4, weg(z + 0.5) - weg(z - 0.5)
            yaw = 90 + np.degrees(np.arctan2(dx, 1)) + r.normal(0, 1.5)
            zeilen.append(f"szenen_zaun{k % 2} {zahl(x)} -0.04 {zahl(z)} {zahl(yaw, 1)} {zahl(r.normal(0, 1.2), 1)}")
        t += (
            f'\n[[place]]\nname = "fence_{name}"\ngroup = "village/fences"\nground = true\nsnow = 0.7\n'
            'tags = ["fence"]\n'
            'collider = { shape = "box", size = [1.2, 0.5, 0.08], offset = [0, 0.5, 0] }\n'
            'columns = "model x y z yaw pitch"\nrows = """\n' + "\n".join(zeilen) + '\n"""\n'
        )
    return t


if __name__ == "__main__":
    for n, t in (("forest", wald()), ("fences", zaeune())):
        open(ZIEL + n + ".toml", "w", encoding="utf8", newline="\n").write(t)
