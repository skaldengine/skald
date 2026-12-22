"""Setzt die Arena von Winterwacht zusammen: Steinkreis, Säulen, Mauern, Feuer, Relikte. Schreibt
scenes/winterwacht.toml neu.
Einmal-Werkzeug für die grobe Verteilung, danach wird die toml von Hand weiter bearbeitet."""

import math, random, os

R = random.Random(12)
out = []


def e(model, x, z, yaw=0, y=0.0, nick=0, roll=0, sc=1.0, snow=0.8, col=None, name=None, extra=""):
    s = (
        "[[entity]]\n"
        + (f'name = "{name}"\n' if name else "")
        + f'model = "{model}"\npos = [{x:.2f}, {y:.2f}, {z:.2f}]\nrot = [{yaw:.0f}, {nick:.0f}, {roll:.0f}]\n'
        + (f"scale = {sc:.2f}\n" if sc != 1 else "")
        + f"ground = true\nsnow = {snow}\n"
        + (f"collider = {col}\n" if col else "")
        + extra
    )
    out.append(s)


def cyl(r, h):
    return f'{{ shape = "cylinder", size = [{r:.2f}, {h:.2f}], offset = [0, {h:.2f}, 0] }}'


def box(x, y, z):
    return f'{{ shape = "box", size = [{x:.2f}, {y:.2f}, {z:.2f}], offset = [0, {y:.2f}, 0] }}'


def ring(deg, r):
    a = math.radians(deg)
    return r * math.cos(a), r * math.sin(a)


def innen(x, z):
    return math.degrees(math.atan2(-x, -z))


# Steinkreis: 90° = Tor im Süden, 270° = Säulengang im Norden
for i, g in enumerate((62, 32, 4, -24, 118, 148, 176, 204)):
    x, z = ring(g + R.uniform(-3, 3), 13.9)
    e(
        f"menhir{(i * 3) % 4}",
        x,
        z,
        innen(x, z) + R.uniform(-7, 7),
        sc=R.uniform(1.0, 1.22),
        col=cyl(0.75, 2.1),
        name=f"menhir_{i}",
        extra='tags = ["rune"]\n',
    )
e("tor", 0, 16.2, 0, name="tor", col=None)
for s in (-1, 1):
    out.append(f"[[entity]]\npos = [{s * 2.35}, 0, 16.2]\nground = true\ncollider = {box(0.5, 2, 0.5)}\n")
e("zapfen0", -1.35, 16.2, 0, y=5.35, roll=-38, snow=0.6)
e("zapfen1", -2.36, 15.70, 0, y=3.52, snow=0.6)
for x, m, sc in ((-7.4, "pfeiler1", 1), (-4.3, "pfeiler0", 1), (4.3, "pfeiler0", 1.0), (7.4, "pfeiler2", 1.05)):
    e(m, x, -13.4 + abs(x) * 0.12, R.uniform(0, 360) if m != "pfeiler0" else 0, sc=sc, col=cyl(0.55, 2.4))
for x, m in ((-4.3, "zapfen0"), (4.3, "zapfen1")):
    e(m, x, -12.10, 0, y=5.18, snow=0.6)
for g, r, m in (
    (228, 17.6, "mauer0"),
    (252, 17.9, "mauer1"),
    (289, 17.6, "mauer2"),
    (312, 17.4, "mauer0"),
    (18, 17.8, "mauer2"),
    (47, 18.2, "mauer1"),
    (133, 18.0, "mauer2"),
    (162, 17.7, "mauer1"),
    (190, 17.9, "mauer0"),
    (68, 18.9, "mauer0"),
    (112, 18.9, "mauer1"),
):
    x, z = ring(g, r)
    L = {"mauer0": 2.2, "mauer1": 1.6, "mauer2": 2.5}[m]
    e(m, x, z, innen(x, z) + R.uniform(-9, 9), y=-0.12, nick=R.uniform(-2, 2), col=box(L, 0.9, 0.4))
for x, z, y, n in (
    (-8.9, -10.6, 0, 20),
    (-10.0, -9.2, 0, 70),
    (6.2, -12.0, 0, 110),
    (9.6, -10.3, 0, 35),
    (8.6, -11.8, 0, 300),
):
    e(f"trommel{int(x) % 2}", x, z, n, y=0.36, roll=R.uniform(-6, 6), col=box(0.5, 0.3, 0.45))
# Feuerschalen
for i, (x, z) in enumerate(
    (ring(45, 10.7), ring(135, 10.7), ring(225, 10.4), ring(315, 10.4), (-3.7, 18.1), (3.7, 18.1))
):
    e(
        "schale",
        x,
        z,
        R.uniform(0, 120),
        snow=0.35,
        col=cyl(0.45, 0.6),
        name=f"schale_{i}",
        extra='glow = 1.0\ntags = ["schale"]\nfire = { pos = [0, 1.2, 0], scale = 1.05, power = 11 }\n',
    )
e("banner0", -5.9, -11.6, 14, col=None, extra="wind = true\n")
e("banner1", 5.9, -11.6, -11, extra="wind = true\n")
e("banner1", -3.1, 15.2, 188, nick=4, extra="wind = true\n")
e("banner0", 10.9, -4.0, 285, roll=9, extra="wind = true\n")
e("banner0", -11.2, 3.2, 100, roll=-12, nick=5, extra="wind = true\n")
# Relikte: Schwerter im Boden, Schilde
for k in range(20):
    g = R.uniform(0, 360)
    r = R.uniform(7.9, 12.4)
    x, z = ring(g, r)
    if abs(x) < 2.2 and z > 0:
        continue
    e(f"relikt{k % 3}", x, z, R.uniform(0, 360), y=-0.10, nick=R.uniform(-20, 20), roll=R.uniform(-17, 17), snow=0.6)
for k in range(9):
    x, z = ring(R.uniform(0, 360), R.uniform(8.3, 12.6))
    lehnt = k % 3 == 0
    e(
        f"schild{k % 2}",
        x,
        z,
        R.uniform(0, 360),
        y=0.10 if not lehnt else 0.30,
        nick=R.uniform(-14, 14) if not lehnt else 62,
        roll=R.uniform(-10, 10),
        snow=0.7,
    )
for k in range(14):
    g = R.choice((R.uniform(195, 345), R.uniform(0, 360)))
    x, z = ring(g, R.uniform(10.4, 15.6))
    if abs(x) < 2.6 and z > 0:
        continue
    s = R.uniform(0.5, 1.3)
    e(f"truemmer{k % 4}", x, z, R.uniform(0, 360), y=0.12 * s, nick=R.uniform(-20, 20), roll=R.uniform(-20, 20), sc=s)
# Banneis um den knienden Wächter
for k in range(9):
    a = 40 * k + R.uniform(-12, 12)
    x, z = ring(a, R.uniform(0.95, 1.75))
    e(
        f"eis{k % 2}",
        x,
        z - 7.1,
        R.uniform(0, 360),
        y=-0.12,
        sc=R.uniform(0.55, 1.05),
        snow=0.35,
        name=f"eis_{k}",
        extra='tags = ["bannEis"]\n',
    )
arena = "\n".join(out)
p = os.path.join(os.path.dirname(__file__), "..", "games", "winterwacht", "scenes", "winterwacht.toml")
s = open(p, encoding="utf8").read()
a = s.index("# ---------------- Arena")
b = s.index("[[scatter]]")
kopf = """# ---------------- Arena
[[entity]]
name = "platz"
model = "platz"
snow = 0.45
[[entity]]
name = "bann"
model = "bannkreis"
snow = 0
glow = 0.0
[[entity]]
name = "altar"
model = "altar"
pos = [0, -0.02, 0]
rot = [22.5, 0, 0]
snow = 0.7
collider = { shape = "cylinder", size = [0.80, 0.6], offset = [0, 0.6, 0] }
[[entity]]
name = "schwert"
model = "sword"
pos = [0, 1.43, 0]
rot = [0, 0, -90]
glow = 0.6
snow = 0.0
[[entity]]
name = "boss"
character = "waechter"
pos = [0, 0, -7.1]
rot = [180, 0, 0]
ground = true
tags = ["boss"]
[[entity]]
name = "held"
character = "wanderer"
pos = [3.0, 0, 37.5]
ground = true
tags = ["held"]

"""
s = s[:a] + kopf + arena + "\n" + s[b:]
open(p, "w", encoding="utf8", newline="\n").write(s)
print(len(out), "Dinge")
