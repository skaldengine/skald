import os
import numpy as np
from form import P, TARGET, noised
from land import WIDE, river, height

MIDDLE = np.array([0.0, -55.0])
RINGS = [46, 79, 111, 143, 175, 207, 239, 271, 303, 335, 367]
RAMPART = 398.0
LAND = [520, 660]
QUAY = WIDE + 13.0
FAR = 800.0


def place(R, w):
    a = np.radians(w)
    k = 1 + 0.055 * np.sin(2 * a + 0.6) + 0.03 * np.sin(3 * a + 2.1)
    x, y = np.cos(a), np.sin(a)
    r = R * k + 5.5 * noised(x * 2.3 + R / 90, y * 2.3 - R / 70, 11)
    return MIDDLE + r * np.array([x, y])


def dist(p):
    return (p[1] - river(p[0])) * 0.94


def without_river(p):
    p = np.asarray(p)
    d = np.array([abs(dist(q)) - QUAY for q in p])
    parts, now = [], []
    for i in range(len(p)):
        if i and (d[i] > 0) != (d[i - 1] > 0):
            t = d[i - 1] / (d[i - 1] - d[i])
            q = p[i - 1] + (p[i] - p[i - 1]) * t
            if d[i] > 0:
                now = [q]
            else:
                parts.append(now + [q])
                now = []
        if d[i] > 0:
            now.append(p[i])
    if len(now) > 1:
        parts.append(now)
    return [np.array(t) for t in parts if len(t) > 1 and length(t) > 24]


def length(p):
    p = np.asarray(p)
    return np.linalg.norm(np.diff(p, axis=0), axis=1).sum()


def lights(p, every=22):
    p = np.asarray(p)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    q = np.linspace(0, s[-1], max(round(s[-1] / every), 1) + 1)
    return np.stack([np.interp(q, s, p[:, 0]), np.interp(q, s, p[:, 1])], 1)


streets, zones, houses, rampart = [], [], [], []
taken = []


def street(art, p, every=22):
    p = lights(p, 3)
    dense = np.concatenate(taken) if taken else []
    near = np.array([len(dense) > 0 and np.abs(dense - (q[0] + 1j * q[1])).min() < 7 for q in p])
    border = np.flatnonzero(np.diff(np.concatenate([[False], near, [False]]).astype(int)))
    twofold = np.zeros(len(p), bool)
    for a, b in zip(border[::2], border[1::2]):
        if b - a > 6:
            twofold[a + 1 : b - 1] = True
    border = np.flatnonzero(np.diff(np.concatenate([[True], twofold, [True]]).astype(int)))
    for a, b in zip(border[::2], border[1::2]):
        if length(p[a:b]) > 20:
            streets.append((art, lights(p[a:b], every)))
            taken.append(p[a:b, 0] + 1j * p[a:b, 1])


def new(route, lines):
    with open(route + ".new", "w", encoding="utf8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    os.replace(route + ".new", route)


def spoke(w, since, till, bridge=False):
    r = np.arange(since, till + 0.1, 3.0)
    p = np.array([place(q, w + 3.0 * np.sin(q / 95 + w)) for q in r])
    return [p] if bridge else without_river(p)


def plan():
    main = [2, 47, 90, 133, 181, 226, 270, 315]
    for w in main:
        for i, t in enumerate(spoke(w, RINGS[0], FAR if w != 90 else 640, w == 90)):
            street("street", t)
    across = [place(RINGS[0], 90), MIDDLE + [-1.8, 14], MIDDLE + [-1.8, -20], place(RINGS[0], 270)]
    streets.append(("alley", np.array(across)))
    for s in (-1, 1):
        x = np.arange(-352, 353, 4.0)
        q = np.array([[a, river(a) + s * QUAY / 0.94] for a in x])
        q = np.array([a for a in q if np.linalg.norm(a - MIDDLE) < RAMPART * (0.97 if s < 0 else 1.0)])
        street("quay", q, 26)
    for k, R in enumerate(RINGS):
        w = np.arange(0, 361, 1.5)
        p = np.array([place(R, a) for a in w])
        p[-1] = p[0]
        for t in without_river(p):
            street("street" if k in (0, 5) else "lane", t, 20)
    for i, w in enumerate(main):
        n = main[(i + 1) % 8] + (360 if i == 7 else 0)
        for t in spoke((w + n) / 2, RINGS[2], RINGS[-1]):
            street("lane", t)
        for f in (0.26, 0.74):
            for t in spoke(w + (n - w) * f, RINGS[6], RINGS[-1]):
                street("lane", t)
    for R in LAND:
        p = np.array([place(R, a) for a in np.arange(0, 361, 1.5)])
        p[-1] = p[0]
        for t in without_river(p):
            street("track", t, 34)
    circle = lambda R, n=48: [place(R, a) for a in np.arange(0, 360, 360 / n)]
    zones.append(("land", circle(FAR - 20)))
    zones.append(("town", circle(RAMPART - 5)))
    zones.append(("none", circle(RINGS[0] - 4, 24)))
    houses.extend(
        [
            ("church", MIDDLE + [-18, 2], 4),
            ("market", MIDDLE + [17, -13], 2),
            ("market", MIDDLE + [17, 12], 184),
            ("well", MIDDLE + [4.2, 0], 0),
        ]
    )
    for w in (181, 2, 270):
        houses.append(("toll", place(RAMPART + 24, w + 2), None))


def spot_rampart():
    w = np.arange(0, 360, 0.25)
    p = np.array([place(RAMPART, a) for a in w])
    gates = []
    for art, q in streets:
        if art == "street" and length(q) > 300:
            f = lights(q, 2)
            r = np.array([np.linalg.norm(p - a, axis=1).min() for a in f])
            i = r.argmin()
            if r[i] < 2:
                d = f[min(i + 1, len(f) - 1)] - f[max(i - 1, 0)]
                gates.append((f[i], np.degrees(np.arctan2(-d[0], -d[1]))))
    for q, yaw in gates:
        rampart.append(("gate", q, yaw))
    free = lambda q: all(np.linalg.norm(q - t[0]) > 6.4 for t in gates) and abs(dist(q)) > WIDE + 7
    L = 9.0
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))])
    n = int(s[-1] / L)
    corners = [
        np.array([np.interp(s[-1] * i / n, s, p[:, 0]), np.interp(s[-1] * i / n, s, p[:, 1])]) for i in range(n + 1)
    ]
    for i, (a, b) in enumerate(zip(corners[:-1], corners[1:])):
        m, d = (a + b) / 2, b - a
        if not (free(a) and free(b) and free(m)):
            for q in (a, b):
                if abs(WIDE + 7 - abs(dist(q))) < 9 and free(q):
                    rampart.append(("tower", q, 0))
            continue
        rampart.append(("rampart", m, np.degrees(np.arctan2(-d[1], d[0]))))
        if i % 7 == 3:
            rampart.append(("tower", a, np.degrees(np.arctan2(-d[1], d[0]))))


def emit():
    z = ["# Written by art/lab/simulation/town.py"]
    r = lambda p: "[" + ", ".join(f"[{a:.1f}, {b:.1f}]" for a, b in p) + "]"
    for art, p in streets:
        z += ["[[start.road]]", f'kind = "{art}"', f"points = {r(p)}"]
    for art, p in zones:
        z += ["[[start.zone]]", f'kind = "{art}"', f"area = {r(p)}"]
    for art, p, yaw in houses:
        z += ["[[start.building]]", f'kind = "{art}"', f"pos = [{p[0]:.1f}, {p[1]:.1f}]"]
        z += [f"yaw = {yaw}"] if yaw is not None else []
    o = os.path.join(TARGET, "sims", "simulation")
    os.makedirs(o, exist_ok=True)
    new(os.path.join(o, "plan.toml"), z)
    z = ["# The town wall. Written by art/lab/simulation/town.py"]
    for art in ("rampart", "tower", "gate"):
        z += ["[[place]]", f'model = "{P}town{art}"' if art != "gate" else f'model = "{P}gate"', 'rows = """']
        z += [f"{p[0]:.2f} {height(p[0], p[1]) - 0.1:.2f} {p[1]:.2f} {yaw:.1f}" for a, p, yaw in rampart if a == art]
        z += ['"""']
    o = os.path.join(TARGET, "scenes", "simulation")
    os.makedirs(o, exist_ok=True)
    new(os.path.join(o, "rampart.toml"), z)
    km = sum(length(p) for a, p in streets if a != "track") / 1000
    print(len(streets), "streets,", round(km, 1), "km in the town,", len(rampart), "parts of the wall")


def picture(f):
    from PIL import Image, ImageDraw

    b = Image.new("RGB", (1300, 1300), (92, 120, 70))
    d = ImageDraw.Draw(b)
    q = lambda p: tuple(np.asarray(p) * 0.75 + 650)
    x = np.arange(-870, 871, 10.0)
    d.line([q((a, river(a))) for a in x], fill=(70, 110, 140), width=int(WIDE * 1.5))
    grey = (210, 210, 210)
    colour = dict(street=(230, 220, 190), lane=(200, 185, 160), quay=grey, alley=grey, track=(170, 140, 90))
    for art, p in streets:
        d.line(
            [q(a) for a in p],
            fill=colour[art],
            width=5 if art == "street" else 3,
        )
    for a, p, _ in rampart:
        x, y = q(p)
        r = dict(rampart=2, tower=5, gate=6)[a]
        d.rectangle([x - r, y - r, x + r, y + r], fill=(60, 50, 50) if a != "gate" else (200, 40, 30))
    for a, p, _ in houses:
        x, y = q(p)
        d.rectangle([x - 6, y - 6, x + 6, y + 6], fill=(150, 50, 40))
    b.save(f)


if __name__ == "__main__":
    import sys

    plan()
    spot_rampart()
    emit()
    if len(sys.argv) > 1:
        picture(sys.argv[1])
