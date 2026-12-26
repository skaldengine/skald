import os

import numpy as np

TARGET = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../tests/lab/scenes/scenery")) + "/"
HEAD = "# Written by art/lab/scenery/forest.py\n"
r = np.random.default_rng(4)
number = lambda v, n=2: f"{v:.{n}f}".rstrip("0").rstrip(".").replace("-0", "0" if abs(v) < 0.5 * 10**-n else "-0")


def way(z):
    return 2.0 * np.sin(z * 0.09) - 0.4


def density(x, z):
    v = np.sin(x * 0.11 + 1.3) * np.cos(z * 0.09 - 0.4) + 0.6 * np.sin(x * 0.043 - z * 0.061 + 2.0)
    return np.clip(0.55 + 0.5 * v, 0.05, 1)


def forest(n=3200):
    P = np.zeros((0, 2))
    lines = []
    while len(lines) < n:
        a, d = r.uniform(0, 2 * np.pi), 112 * np.sqrt(r.uniform(0.058, 1))
        x, z = d * np.cos(a), d * np.sin(a)
        if abs(x - way(z)) < 4.5 or r.uniform() > density(x, z) * (1.25 - d / 150):
            continue
        if len(P) and np.min(np.hypot(*(P - [x, z]).T)) < 1.9:
            continue
        P = np.vstack([P, [x, z]])
        birch = r.uniform() < 0.22
        m = f"scenery_birch{r.integers(3)}" if birch else f"tree{r.integers(2)}"
        s = r.uniform(0.85, 1.25) if birch else r.uniform(0.7, 1.5)
        lines.append(
            f"{m} {number(x)} -0.1 {number(z)} {r.integers(360)} "
            f"{number(r.normal(0, 1.6), 1)} {number(r.normal(0, 1.6), 1)} "
            f"{number(s)} {number(r.uniform())}"
        )
    lines.sort()
    return (
        HEAD
        + '[[place]]\nname = "forest"\ngroup = "nature"\nground = true\nwind = true\nsnow = 0.55\ntags = ["tree"]\n'
        + 'collider = { shape = "cylinder", size = [0.2, 2], offset = [0, 2, 0] }\n'
        + 'columns = "model x y z yaw pitch roll scale variation"\nrows = """\n'
        + "\n".join(lines)
        + '\n"""\n'
    )


def fences():
    t = HEAD
    for s, name in ((-1, "west"), (1, "east")):
        lines = []
        for k, z in enumerate(np.arange(-34, 40, 2.4)):
            if abs(z) < 19:
                continue
            x, dx = way(z) + s * 3.4, way(z + 0.5) - way(z - 0.5)
            yaw = 90 + np.degrees(np.arctan2(dx, 1)) + r.normal(0, 1.5)
            lines.append(
                f"scenery_fence{k % 2} {number(x)} -0.04 {number(z)} {number(yaw, 1)} {number(r.normal(0, 1.2), 1)}"
            )
        t += (
            f'\n[[place]]\nname = "fence_{name}"\ngroup = "village/fences"\nground = true\nsnow = 0.7\n'
            'tags = ["fence"]\n'
            'collider = { shape = "box", size = [1.2, 0.5, 0.08], offset = [0, 0.5, 0] }\n'
            'columns = "model x y z yaw pitch"\nrows = """\n' + "\n".join(lines) + '\n"""\n'
        )
    return t


if __name__ == "__main__":
    for n, t in (("forest", forest()), ("fences", fences())):
        open(TARGET + n + ".toml", "w", encoding="utf8", newline="\n").write(t)
