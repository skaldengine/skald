"""Stellt die Szene von Weltenflug zusammen -> games/weltenflug/scenes/weltenflug.toml.  python art/welt.py
Lage von Fluss, Wegen und Häusern kommt aus plan.py, der Tempel aus der Arena von Winterwacht."""

import os, tomllib, numpy as np
from plan import *

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
R = np.random.RandomState(12)
O = []


def val(v):
    if isinstance(v, bool):
        return str(v).lower()
    if isinstance(v, str):
        return '"%s"' % v
    if isinstance(v, (int, float, np.floating, np.integer)):
        return ("%.3f" % v).rstrip("0").rstrip(".") if float(v) != int(v) else str(int(v))
    if isinstance(v, dict):
        return "{ " + ", ".join("%s = %s" % (k, val(x)) for k, x in v.items()) + " }"
    return "[" + ", ".join(val(x) for x in v) + "]"


def block(kind, **k):
    O.append("[[%s]]\n" % kind + "\n".join("%s = %s" % (a, val(b)) for a, b in k.items() if b is not None) + "\n")


def ent(model, x, z, yaw=0, y=0, **k):
    k.setdefault("ground", True)
    k.setdefault("snow", 0.7)
    block("entity", model=model, pos=[x, y, z], rot=yaw if isinstance(yaw, list) else [yaw, 0, 0], **k)


def titel(t):
    O.append("# ---------------- " + t + "\n")


def dreh(x, z, a):
    a = np.radians(a)
    return x * np.cos(a) + z * np.sin(a), -x * np.sin(a) + z * np.cos(a)  # um y wie in der Engine


O.append("""# Von art/welt.py erzeugt. Änderungen hier wirken sofort, gehen aber \
beim nächsten Lauf des Skripts verloren.
[env]
sun_angle = 352
sun_height = 25
sun_strength = 8.0
sun_color = [1.0, 0.72, 0.47]
sun_size = 1.6
moon = false
sky = 0.78
clouds = 0.42
aurora = 0.05
fog = 0.0014
fog_height = 16
exposure = 1.0
contrast = 1.2
snow_cover = 0.6
snowfall = 0.35
wind = 0.8
zenith = [0.040, 0.115, 0.330]
horizon = [0.34, 0.40, 0.54]

[camera]
pos = [34, 30, 200]
target = [10, 4, 60]
fov = 52
""")
titel("Tal")
for n, m in (("boden", "tal"), ("eis", "flusseis"), ("berge", "talberge")):
    block("entity", name=n, model=m, snow=0.02 if m == "flusseis" else None)
bx, bz, bl = BRUECKE
block("entity", name="bruecke", model="bruecke", pos=[bx, 0, bz], snow=0.55)
titel("Dorf")
GR = {"haus0": (8.4, 5.8, 2.75, -1.3), "haus1": (5.6, 4.8, 2.45, 1.1), "haus2": (10.6, 7.0, 3.35, 0)}
KA = {"haus0": (1.9, -0.2, 6.75), "haus1": (-1.3, 0.1, 6.25), "haus2": (-2.8, 0.3, 8.2)}
LA = dict(color=[1, 0.47, 0.16], radius=0.12, flicker=0.12)
for i, (m, x, z, a) in enumerate(HAEUSER):
    L, W, H, t = GR[m]
    lx = {"haus0": 1.5, "haus1": -1.2, "haus2": -3.0}[m]
    ent(
        m,
        x,
        z,
        a,
        y=0.10,
        name="haus_%d" % i,
        glow=1,
        tags=["haus"],
        collider=dict(shape="box", size=[L / 2, H / 2 + 0.8, W / 2], offset=[0, H / 2 + 0.8, 0]),
        light=dict(pos=[lx, 1.6, W / 2 + (1.1 if m != "haus2" else 2.0)], power=3.2, range=8, **{**LA, "radius": 0.35}),
    )


def lampe(x, z, a, p=6.0):
    ent("laterne", x, z, a, glow=1, tags=["laterne"], light=dict(pos=[0.62, 2.06, 0], power=p, range=13, **LA))


W = spline(WEG, 0.5)
T = np.gradient(W, axis=0)
T /= np.linalg.norm(T, axis=1)[:, None]
hp = np.array([[h[1], h[2]] for h in HAEUSER])
for k, zz in enumerate((37, 19, 1, -10, -24, -38, -54, -70)):
    i = np.argmin(np.abs(W[:, 1] - zz) + (W[:, 0] > 14) * 99)
    s = 1 if k % 2 else -1
    p = W[i] + np.array([-T[i, 1], T[i, 0]]) * 2.7 * s
    to = W[i] - p
    lampe(p[0], p[1], np.degrees(np.arctan2(-to[1], to[0])))
for sx, sz in ((-1, -1), (-1, 1), (1, -1), (1, 1)):
    lampe(bx + sx * (bl + 2.6), bz + sz * 2.9, 90 * sz, 5)
lampe(-17, 12.9, 90)
lampe(-33.2, 8.0, -90)
lampe(14.6, -1.6, 90)
px, pz, pr = PLATZ
ent("campfire", px, pz, 20, name="feuer", glow=1, snow=0, fire=dict(pos=[0, 0.05, 0], scale=1.15, power=15))
for a, d in ((25, 2.5), (150, 2.4), (262, 2.6)):
    ent("sitzstamm", px + d * np.cos(np.radians(a)), pz + d * np.sin(np.radians(a)), 90 - a, snow=0.4)
ent("brunnen", 2.2, 14.6, 25, collider=dict(shape="cylinder", size=[1.1, 0.5], offset=[0, 0.5, 0]))
ent("stand0", -11.4, 3.6, 62, name="stand_0")
ent("stand1", 1.9, 1.2, -100, name="stand_1")
ent("karren", -8.0, 16.6, [38, 0, 0])
ent("karren", 6.6, -4.4, [200, 0, 0])
ent("karren", 45.5, 59.6, [15, 0, 0])
KRAM = [
    ("fass", -9.0, 4.9),
    ("fass", -9.6, 4.4),
    ("kiste", -10.0, 1.6),
    ("kiste", 3.8, 3.0),
    ("fass", 4.0, -0.5),
    ("kiste", 3.6, -0.9),
]
for i, (m, x, z, a) in enumerate(HAEUSER):
    L, WW, H, t = GR[m]
    for _ in range(3 + i % 3):
        s = R.choice([-1, 1])
        u = R.uniform(-0.38, 0.45) * L
        q = R.rand()
        if abs(u - t) < 1.3:
            u = t + 1.9
        lx, lz = (u, WW / 2 + 0.62) if q < 0.5 and m != "haus2" else (s * (L / 2 + 0.68), R.uniform(-0.4, 0.4) * WW)
        dx, dz = dreh(lx, lz, a)
        KRAM.append((R.choice(["fass", "kiste", "fass"]), x + dx, z + dz))
    dx, dz = dreh(-np.sign(t or 1) * 0 - L / 2 - 1.0, -0.4, a)
    ent("woodpile", x + dx, z + dz, a + 90, snow=0.3) if i % 2 == 0 else None
for m, x, z in KRAM:
    ent(m, x, z, R.uniform(0, 360), scale=R.uniform(0.85, 1.1))


# Zäune: am Weg entlang, an den Höfen und am Ufer
def zaun(P, luecke=()):
    q = spline(P, 3.2)
    for i in range(len(q) - 1):
        if i in luecke:
            continue
        c, d = (q[i] + q[i + 1]) / 2, q[i + 1] - q[i]
        ent(
            "zaun%d" % (i % 2),
            c[0],
            c[1],
            np.degrees(np.arctan2(-d[1], d[0])) + R.uniform(-2, 2),
            scale=np.linalg.norm(d) / 3.2,
        )


zaun([(17, 47.5), (9, 44.5), (6.8, 38), (3.6, 32)])
zaun([(15.5, 22), (18, 12), (18.4, 3)])
zaun([(-20.5, 24.5), (-28, 25.5), (-36, 24)])
zaun([(-5.5, -9), (-6.2, -20), (-3.8, -29)])
zaun([(4.2, -20), (6.0, -29), (7.6, -40), (7.5, -52)], (2,))
zaun([(-46, 12), (-45, -4), (-36, -7)])
zaun([(44, 63), (52, 72), (53, 90), (55.5, 108)])
titel("Turm und Burg")
tx, tz, th, _ = TURM
ent("turm", tx, tz, 100, name="turm", glow=1, light=dict(pos=[0, 13.4, 0], power=22, range=26, **{**LA, "radius": 0.3}))
ent("schale", tx, tz, 0, y=11.25, glow=1, fire=dict(pos=[0, 1.2, 0], scale=1.1, power=14)) if 0 else None
ax, az, ah, _ = BURG
block("entity", name="burg", model="burg", pos=[ax, ah + 0.2, az], rot=[-28, 0, 0], glow=1, snow=0.75)
titel("Tempel: die Arena aus Winterwacht")
A = tomllib.load(open(ROOT + "/games/winterwacht/scenes/winterwacht.toml", "rb"))
x0, z0, h0 = TEMPEL
for e in A["entity"]:
    p = e.get("pos", [0, 0, 0])
    if e.get("character") or e.get("model") in (None, "terrain", "mountains", "sword") or p[2] > 18:
        continue
    e = dict(e)
    e["pos"] = [p[0] + x0, p[1] + (0 if e.get("ground") else h0), p[2] + z0]
    e.pop("tags", None)
    e["name"] = "t_" + e["name"] if e.get("name") else None
    if e["model"] in ("bannkreis",) or "menhir" in e["model"]:
        e["glow"] = 1.0
    block("entity", **e)
block(
    "entity",
    name="schwert",
    model="sword",
    pos=[x0, h0 + 1.43, z0],
    rot=[0, 0, -90],
    glow=1.6,
    snow=0,
    light=dict(pos=[0, 0, 0], color=[0.3, 0.7, 1.0], power=6, radius=0.2, range=9),
)
# ---------------------------------------------------------------- Was die Welt füllt
import struct


def _hgt():
    b = open(ROOT + "/cache/art/tal.hgt", "rb").read()
    n = struct.unpack("<I", b[4:8])[0]
    return np.frombuffer(b, "<f4", n * n, 16).reshape(n, n)


HG = _hgt()
hoehe = lambda x, z: float(HG[int(np.clip((x + 200) * 4, 0, 1600)), int(np.clip((z + 200) * 4, 0, 1600))])
RU = np.random.RandomState(77)
u_ = RU.uniform


def frei(model, x, y, z, yaw=0, **k):
    block("entity", model=model, pos=[x, y, z], rot=yaw if isinstance(yaw, list) else [yaw, 0, 0], **k)


nach = lambda dx, dz: float(
    np.degrees(np.arctan2(dx, dz))
)  # Drehung, bei der +z eines Modells in Richtung (dx, dz) zeigt
titel("Burgfelsen: Klippen in zwei Kränzen, dazwischen gefrorene Wasserfälle")
for ring, (rr, sc, n) in enumerate(((43.5, 2.7, 15), (36.0, 1.75, 17))):
    for i in range(n):
        g = np.radians(360 * (i + 0.5 * ring) / n + u_(-6, 6))
        r = rr + u_(-1.6, 1.6)
        x, z = ax + r * np.cos(g), az + r * np.sin(g)
        if z < -196 or abs(x - fluss_x(z)) < 8:
            continue
        k = sc * u_(0.8, 1.2)
        frei(
            "klippe%d" % (i % 3),
            x - 2.2 * np.cos(g),
            hoehe(x, z) - 1.5 * k,
            z - 2.2 * np.sin(g),
            [nach(np.cos(g), np.sin(g)) + u_(-22, 22), u_(-7, 3), u_(-6, 6)],
            scale=k,
            snow=0.95,
            paint={"klippe": "klippe_gross"},
        )
for g, k in ((74, 2.5), (112, 1.9), (22, 2.2)):
    g = np.radians(g)
    r = 40.5
    x, z = ax + r * np.cos(g), az + r * np.sin(g)
    frei(
        "eisfall",
        x,
        hoehe(x + 4 * np.cos(g), z + 4 * np.sin(g)) - 0.6,
        z,
        nach(np.cos(g), np.sin(g)),
        scale=k,
        snow=0.6,
    )
titel("Turmfelsen und Hänge")
for i in range(9):
    g = np.radians(40 * i + u_(-9, 9))
    r = TURM[3] + u_(3.2, 5.4)
    x, z = tx + r * np.cos(g), tz + r * np.sin(g)
    k = u_(0.75, 1.25)
    frei(
        "klippe%d" % ((i + 1) % 3),
        x,
        hoehe(x, z) - 0.7 * k - 1.2,
        z,
        [nach(np.cos(g), np.sin(g)) + u_(-25, 25), u_(-6, 4), u_(-6, 6)],
        scale=k,
        snow=0.95,
    )
for x, z, g, k in (
    (-62, 8, 80, 1.7),
    (-66, -14, 95, 2.1),
    (-58, -36, 70, 1.6),
    (-64, 66, 110, 1.8),
    (62, -6, -88, 1.7),
    (66, -30, -80, 2.2),
    (60, 24, -100, 1.5),
    (58, -58, -70, 1.9),
    (-46, -62, 60, 1.6),
    (-38, -80, 60, 1.5),
    (74, 40, -90, 2.1),
    (-78, 100, 95, 2.4),
    (-60, 130, 100, 1.9),
    (84, 120, -95, 2.3),
):
    for j in range(2):
        frei(
            "klippe%d" % RU.randint(3),
            x + u_(-4, 4),
            hoehe(x, z) - 1.6 * k - j,
            z + u_(-8, 8),
            [g + u_(-25, 25), u_(-8, 2), u_(-6, 6)],
            scale=k * u_(0.7, 1.15),
            snow=0.95,
        )
titel("Ufer: Fels, Wurzeln, Schilf")
for z in np.arange(-92, 146, 4.6):
    for s in (-1, 1):
        zz = z + u_(-1.6, 1.6)
        if abs(zz - BRUECKE[1]) < 6.5 or (s < 0 and -9 < zz < 1):
            continue
        b = FLUSS_B + 2.6
        x = float(fluss_x(zz)) + s * b
        g = nach(-s, 0) + u_(-14, 14)
        q = RU.rand()
        if q < 0.46:
            k = u_(0.28, 0.52)
            frei(
                "klippe%d" % RU.randint(3),
                x + s * u_(-0.2, 0.7),
                EIS_Y - 0.15 - 0.3 * k,
                zz,
                [g, u_(-8, 4), u_(-8, 8)],
                scale=k,
                snow=1,
            )
        if q > 0.30:
            xo = float(fluss_x(zz)) + s * (FLUSS_B + 2.5)
            frei(
                "wurzel%d" % RU.randint(2),
                xo - s * 0.1,
                hoehe(xo + s * 1.1, zz) - 0.10,
                zz + u_(-1, 1),
                g,
                scale=u_(0.75, 1.15),
                snow=0.6,
                wind=True,
            )
        for _ in range(RU.poisson(1.5)):
            xs = float(fluss_x(zz)) + s * u_(FLUSS_B - 0.9, FLUSS_B + 0.8)
            frei(
                "schilf%d" % RU.randint(2),
                xs,
                hoehe(xs, zz) - 0.05,
                zz + u_(-2, 2),
                u_(0, 360),
                scale=u_(0.75, 1.25),
                snow=0.4,
                wind=True,
            )
# Schlucht am Tempel: hohe Wände mit Klippen und Eis, hinten versperrt ein gefrorener Fall den Fluss
for z in np.arange(-154, -58, 5.2):
    for s in (-1, 1):
        zz = z + u_(-1.8, 1.8)
        xf = float(fluss_x(zz))
        oben = hoehe(xf + s * 9.4, zz)
        q = RU.rand()
        if q < 0.72:
            j = RU.randint(3)
            k = (oben - EIS_Y + 0.4) / (7.1, 9.3, 4.7)[j] * u_(0.55, 0.95)
            frei(
                "klippe%d" % j,
                xf + s * u_(7.9, 8.8),
                EIS_Y - 0.4,
                zz,
                [nach(-s, 0) + u_(-16, 16), u_(-6, 3), u_(-6, 6)],
                scale=k,
                snow=1,
            )
        elif oben > 4:
            k = (oben - EIS_Y) / 9.0
            frei("eisfall", xf + s * 7.6, EIS_Y - 0.1, zz, nach(-s, 0) + u_(-8, 8), scale=k, snow=0.7)
xf = float(fluss_x(-158))
frei("eisfall", xf - 3, EIS_Y - 0.4, -157, 4, scale=2.0, snow=0.8)
frei("eisfall", xf + 4.5, EIS_Y - 0.4, -159, -8, scale=2.1, snow=0.8)
for x, z, k in ((xf - 9, -158, 2.0), (xf + 10, -159, 2.1), (xf - 2, -163, 2.3), (xf + 5, -164, 2.2)):
    frei("klippe%d" % RU.randint(3), x, EIS_Y - 1.5, z, u_(-15, 15), scale=k, snow=1)
frei("boot", 18.6, EIS_Y - 0.05, -7.6, [64, 0, 5], snow=0.5, name="boot")
frei("boot", 29.2, EIS_Y - 0.08, 38.5, [-30, 0, -6], snow=0.6)
ent("fischgestell", 14.4, -7.6, 74, snow=0.4)
ent("schlitten", 6.4, 1.6, 205, snow=0.4)
ent("schlitten", -19.5, 11.6, 78, snow=0.45)
ent("stumpf", -8.0, -13.6, 40, snow=0.6)
ent("stumpf", 12.8, 20.2, 210, snow=0.6)
titel("Mühle, Tor, Masten, Lichterketten")
MU = (-26.5, -50.0, 38.0)
frei("muehle", MU[0], hoehe(*MU[:2]) - 0.15, MU[1], MU[2], name="muehle", glow=1, snow=0.8)
dx, dz = dreh(0, 2.42, MU[2])
frei("fluegel", MU[0] + dx, hoehe(*MU[:2]) - 0.15 + 8.6, MU[1] + dz, MU[2], name="fluegel", snow=0.35)
TO = (3.0, -44.6, 3.0)
frei("holztor", TO[0], hoehe(*TO[:2]) - 0.1, TO[1], TO[2], name="tor", glow=1, snow=0.7)
for s in (-1, 1):
    block(
        "entity",
        model="handlaterne",
        pos=[TO[0] + 1.5 * s, hoehe(*TO[:2]) + 2.0, TO[1]],
        visible=False,
        light=dict(pos=[0, 0.45, 0], power=4.5, range=10, **LA),
    )
MA = [(-10.6, -0.6, 200), (3.6, -3.4, 250), (5.0, 7.9, 300), (-8.9, 14.6, 120)]
for x, z, a in MA + [(-0.4, -48.8, 20), (6.6, -48.6, 160), (13.0, 47.6, 200), (9.0, 52.6, 220)]:
    ent("mast", x, z, a, snow=0.5, wind=True)
for i in range(4):
    a, b = np.array(MA[i][:2]), np.array(MA[(i + 1) % 4][:2])
    c = (a + b) / 2
    L = np.linalg.norm(b - a)
    m = "lichter0" if L < 12.6 else "lichter1"
    frei(
        m,
        c[0],
        5.05,
        c[1],
        float(np.degrees(np.arctan2(-(b - a)[1], (b - a)[0]))),
        scale=L / (11 if m == "lichter0" else 14) * 0.985,
        name="kette_%d" % i,
        glow=1,
        snow=0,
        wind=True,
        light=dict(pos=[0, -1.0, 0], color=[1, 0.50, 0.20], power=7, radius=0.8, range=15),
    )
titel("Häuser: Eiszapfen, Leitern, Efeu, Kram")
TRA = {
    "haus0": [(3.62, 2.16, 4.4), (-3.62, 2.16, 4.4)],
    "haus1": [(3.08, 1.86, 3.0), (-3.08, 1.86, 3.0)],
    "haus2": [(5.68, 2.42, 3.3), (-4.38, 2.52, 5.6)],
}
for i, (m, x, z, a) in enumerate(HAEUSER):
    L, WW, H_, t = GR[m]
    y0 = hoehe(x, z) + 0.10
    for lz, ly, half in TRA[m]:
        for lx in np.arange(-half + 1.1, half, 2.35):
            if RU.rand() < 0.78:
                dx, dz = dreh(lx + u_(-0.1, 0.1), lz, a)
                frei(
                    "traufe%d" % RU.randint(2),
                    x + dx,
                    y0 + ly + 0.03,
                    z + dz,
                    a + 180 * RU.randint(2),
                    scale=u_(0.7, 1.1),
                )
    s = RU.choice([-1, 1])
    dx, dz = dreh(s * (L / 2 + 0.12), u_(-0.25, 0.1) * WW, a)
    frei(
        "efeu%d" % RU.choice([0, 2]), x + dx, y0 - 0.1, z + dz, a + 90 * s, scale=u_(0.75, 0.95), snow=0.8, wind=True
    ) if i not in (2, 8) or 1 else None
    dx, dz = dreh(-np.sign(t or 1) * L * 0.30, WW / 2 + 0.02, a)
    ent("besen", x + dx, z + dz, a, snow=0.3) if i % 2 == 0 and m != "haus2" else None
    dx, dz = dreh(u_(-0.3, 0.3) * L, -WW / 2 - 1.5, a)
    ent("zeug", x + dx, z + dz, u_(0, 360), y=-0.07, snow=0.5) if i % 3 != 1 else None
    dx, dz = dreh((t or 0) + u_(-0.6, 0.6), WW / 2 + 2.0 + (1.6 if m == "haus2" else 0), a)
    ent("stroh0", x + dx, z + dz, u_(0, 360), scale=u_(0.6, 1.0), rt=False, snow=0.1)
for x, z, a in ((-9.6, 6.3, 20), (4.3, 2.3, 190), (-1.0, 15.8, 80)):
    ent("zeug", x, z, a, y=-0.07, snow=0.4)
for x, z in ((-11.8, 5.4), (-10.6, 2.5), (1.4, 2.9), (2.9, 0.6), (-7.4, 15.4), (6.0, -3.2), (13.4, 6.2)):
    ent("stroh0", x, z, u_(0, 360), scale=u_(0.7, 1.15), rt=False, snow=0.1)
for i, (x, z, a) in enumerate(
    (
        (12.6, 5.0, 30),
        (14.2, 6.6, 200),
        (13.0, 8.0, 110),
        (15.0, 4.4, 290),
        (11.9, 6.6, 160),
        (-33.5, -9.5, 40),
        (-35.2, -8.2, 200),
    )
):
    ent("schaf%d" % (i % 2), x, z, a, y=-0.05, scale=u_(0.9, 1.08), snow=0.35, name="schaf_%d" % i)
titel("Bewuchs an Turm und Brücke")
for i, g in enumerate((10, 62, 118, 170, 205, 262, 318)):
    g = np.radians(g)
    frei(
        "efeu%d" % (i % 3),
        tx + 3.48 * np.cos(g),
        hoehe(tx, tz) - 0.4,
        tz + 3.48 * np.sin(g),
        nach(np.cos(g), np.sin(g)),
        scale=u_(1.2, 1.9),
        snow=0.8,
        wind=True,
    )
for sx, sz, m, k in (
    (-8.4, 1, 2, 1.0),
    (8.0, 1, 0, 0.9),
    (-7.6, -1, 0, 1.0),
    (8.8, -1, 2, 1.1),
    (-5.6, 1, 2, 0.8),
    (5.4, -1, 2, 0.8),
):
    frei("efeu%d" % m, bx + sx, EIS_Y - 0.1, bz + sz * 2.42, 0 if sz > 0 else 180, scale=k, snow=0.7, wind=True)
titel("Wald, Felsen, Bewuchs")
f = [[float(fluss_x(z)), z] for z in range(-198, 200, 12)]
pl = lambda P: [[float(a), float(b)] for a, b in P]
FREI = [
    [-4, 8, 22],
    [-25, 9, 21],
    [-38, 6, 14],
    [2, -14, 15],
    [2, 28, 15],
    [2, -34, 14],
    [-9, 38, 9],
    [x0, z0, 21],
    [ax, az, 27],
    [tx, tz, 9],
    [bx, bz, 15],
]
P = [pl(WEG), pl(GASSE), pl(STEG)]
block(
    "scatter",
    models=["kiefer0", "kiefer1", "kiefer2", "kiefer3"],
    count=1500,
    seed=11,
    radius=[0, 192],
    scale=[0.8, 1.6],
    sink=0.1,
    tilt=4,
    align=0,
    clump=0.35,
    wind=True,
    spacing=3.0,
    snow=0.66,
    max_slope=46,
    avoid=FREI,
    paths=P + [f],
    path_width=9.5,
    collide=0.3,
)
for cx, cz, c in ((-120, -160, 230), (120, -160, 200), (-20, -195, 60)):
    block(
        "scatter",
        models=["kiefer0", "kiefer1", "kiefer2", "kiefer3"],
        count=c,
        seed=241 + int(cx),
        center=[cx, cz],
        radius=[0, 78],
        scale=[0.8, 1.6],
        sink=0.1,
        tilt=4,
        align=0,
        clump=0.35,
        wind=True,
        spacing=3.0,
        snow=0.66,
        max_slope=46,
        avoid=FREI,
        paths=P + [f],
        path_width=9.5,
    )
block(
    "scatter",
    models=["rock0", "rock1", "rock2", "rock3"],
    count=170,
    seed=4,
    radius=[0, 190],
    scale=[0.4, 2.2],
    max_slope=34,
    sink=0.3,
    tilt=25,
    height=[-1.35, -0.1],
    spacing=1.8,
    avoid=[[bx, bz, 7]],
    paths=P,
    path_width=2.6,
    snow=0.85,
)
block(
    "scatter",
    models=["rock0", "rock1", "rock2", "rock3"],
    count=260,
    seed=9,
    radius=[20, 195],
    scale=[0.6, 4.5],
    max_slope=34,
    sink=0.34,
    tilt=25,
    height=[0.5, 80],
    clump=0.4,
    spacing=2.4,
    avoid=FREI,
    paths=P,
    path_width=4.5,
    snow=0.85,
)
block(
    "scatter",
    models=["shrub0", "shrub1", "shrub2"],
    count=420,
    seed=7,
    radius=[0, 120],
    scale=[1.2, 2.8],
    clump=0.45,
    wind=True,
    height=[-0.6, 40],
    avoid=[[px, pz, 9], [x0, z0, 17], [bx, bz, 11]] + [[h[1], h[2], 6.4] for h in HAEUSER],
    paths=P,
    path_width=2.6,
)
block(
    "scatter",
    models=["grass0", "grass1", "grass2"],
    count=2600,
    seed=6,
    center=[2, 10],
    radius=[0, 95],
    scale=[0.9, 1.9],
    clump=0.6,
    wind=True,
    rt=False,
    height=[-1.0, 14],
    avoid=[[bx, bz, 13], [px, pz, 6]] + [[h[1], h[2], 4.0] for h in HAEUSER],
    paths=P,
    path_width=1.7,
)
block(
    "scatter",
    models=["peb0", "peb1", "peb2", "peb3"],
    count=500,
    seed=5,
    center=[px, pz],
    radius=[1.2, 34],
    scale=[0.02, 0.11],
    sink=0.2,
    tilt=180,
    rt=False,
    avoid=[[bx, bz, 13]] + [[h[1], h[2], 4.5] for h in HAEUSER],
)
block(
    "scatter",
    models=["birke0", "birke1", "birke2"],
    count=230,
    seed=31,
    radius=[8, 150],
    scale=[0.75, 1.35],
    sink=0.1,
    tilt=5,
    align=0,
    clump=0.62,
    wind=True,
    spacing=2.2,
    snow=0.7,
    max_slope=38,
    height=[-0.6, 45],
    avoid=FREI[1:],
    paths=P + [f],
    path_width=6.0,
    collide=0.18,
)
block(
    "scatter",
    models=["totbaum0", "totbaum1"],
    count=70,
    seed=32,
    radius=[20, 170],
    scale=[0.7, 1.5],
    sink=0.1,
    tilt=9,
    align=0,
    spacing=9,
    snow=0.9,
    max_slope=44,
    avoid=FREI,
    paths=P + [f],
    path_width=6.5,
    collide=0.25,
)
block(
    "scatter",
    models=["strauch0", "strauch1", "strauch2"],
    count=520,
    seed=33,
    radius=[6, 125],
    scale=[0.7, 1.5],
    clump=0.5,
    wind=True,
    height=[-0.7, 40],
    spacing=1.2,
    snow=0.7,
    avoid=[[px, pz, 10], [x0, z0, 17], [bx, bz, 11]] + [[h[1], h[2], 6.0] for h in HAEUSER],
    paths=P,
    path_width=3.0,
)
block(
    "scatter",
    models=["farn0", "farn1"],
    count=700,
    seed=34,
    radius=[5, 90],
    scale=[0.7, 1.5],
    clump=0.6,
    wind=True,
    height=[-0.7, 30],
    snow=0.6,
    rt=False,
    avoid=[[bx, bz, 13], [px, pz, 9], [x0, z0, 16]] + [[h[1], h[2], 4.6] for h in HAEUSER],
    paths=P,
    path_width=2.6,
)
block(
    "scatter",
    models=["halme0", "halme1"],
    count=2600,
    seed=35,
    center=[2, 20],
    radius=[0, 110],
    scale=[0.7, 1.6],
    clump=0.62,
    wind=True,
    rt=False,
    height=[-1.1, 16],
    snow=0.5,
    avoid=[[bx, bz, 13], [px, pz, 7]] + [[h[1], h[2], 3.9] for h in HAEUSER],
    paths=P,
    path_width=1.9,
)
block(
    "scatter",
    models=["nadeln0", "nadeln1"],
    count=900,
    seed=36,
    radius=[6, 85],
    scale=[0.9, 2.2],
    clump=0.5,
    rt=False,
    height=[-1.0, 20],
    snow=0,
    avoid=[[bx, bz, 13], [x0, z0, 14]],
)
block(
    "scatter",
    models=["truemmer0", "truemmer1", "truemmer2", "truemmer3"],
    count=44,
    seed=13,
    center=[x0, z0],
    radius=[12.5, 21],
    scale=[0.25, 0.95],
    sink=0.3,
    tilt=60,
    paths=P,
    path_width=2.4,
    snow=0.8,
)
block(
    "scatter",
    models=["eis0", "eis1"],
    count=46,
    seed=24,
    center=[x0, z0 - 7.1],
    radius=[1.8, 5.2],
    scale=[0.05, 0.20],
    tilt=22,
    clump=0.35,
    snow=0.3,
    rt=False,
)
open(ROOT + "/games/weltenflug/scenes/weltenflug.toml", "w", encoding="utf8", newline="\n").write("\n".join(O))
print(len(O), "Blöcke")
