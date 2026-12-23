"""Kopf der Szene, das Buch für ihre Einträge und Hilfen für Lage und Richtung"""

import numpy as np

from hoehle_form import boden, hohl
from sdf import F


def zahl(a):
    return f"{float(a):.3f}".rstrip("0").rstrip(".") if isinstance(a, (float, np.floating)) else str(a)


def wert(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return f'"{v}"'
    if isinstance(v, dict):
        return "{ " + ", ".join(f"{k} = {wert(w)}" for k, w in v.items()) + " }"
    if isinstance(v, (list, tuple, np.ndarray)):
        return "[" + ", ".join(wert(w) for w in v) + "]"
    return zahl(v)


def strahl(o, d, weit=90.0, start=0.0):
    """Vom Hohlraum bis zum Fels. o, d: (n, 3) oder (3,). → Treffer, Normale (in den Raum), Abstand"""
    o, d = np.atleast_2d(np.asarray(o, F)), np.atleast_2d(np.asarray(d, F))
    o, d = np.broadcast_arrays(o, d)
    d = d / np.linalg.norm(d, axis=1, keepdims=True)
    t = np.full(len(o), start, F)
    for _ in range(90):
        s = -hohl(o + d * t[:, None])
        t = np.minimum(t + np.maximum(s, 0) * 0.55, weit)
        if (s < 0.02).all():
            break
    p = o + d * t[:, None]
    e = 0.35
    n = -np.stack([hohl(p + np.array(v, F) * e) - hohl(p - np.array(v, F) * e) for v in np.eye(3)], 1)
    return p, n / np.linalg.norm(n, axis=1, keepdims=True).clip(1e-6), t


def gier(n):
    return np.degrees(np.arctan2(-n[0], -n[2]))


def richtung(yaw):
    w = np.radians(yaw)
    return np.array([-np.sin(w), 0, -np.cos(w)])


WARM, KALT, JADE = [1, 0.47, 0.15], [0.55, 0.76, 1.0], [0.25, 1.0, 0.62]
KOPF = """# Von art/hoehle_szene.py erzeugt: python art/hoehle.py szene
height = "hoehle.hgt"
preload = ["held", "orun", "orun_zorn", "drache", "glefe", "riss", "spalt", "runen", "feuerbogen", "sword", \
"wanderer", "hoehle_truemmer1", "rock_moss_set_01_rock02", "rock_moss_set_01_rock04", "boulder_01"]

[env]
sun_angle = -32
sun_height = 60
sun_strength = 13.0
sun_color = [1.0, 0.92, 0.78]
sun_size = 1.6
moon = false
zenith = [0.10, 0.16, 0.24]
horizon = [0.10, 0.15, 0.20]
sky = 0.05
indoor = 1
clouds = 0
aurora = 0
fog = 0.0023
fog_height = 60
fog_far = 110
exposure = 1.7
contrast = 1.15
saturation = 1.05
lift = [0.002, 0.003, 0.004]
vignette = 0.25
snow_cover = 0
snowfall = 0
wind = 0.35

# Unten Feuchte und Schmutz, oben der Staub der Jahrhunderte
[env.contact]
reach = 0.6
creep = 0.12
dirt = 0.6
damp = 0.7
litter = 0.15
dust = 0.4
dust_color = [0.20, 0.185, 0.165]

[camera]
pos = [0, 4.9, 29]
target = [0, 6.5, -10]
fov = 52

[[entity]]
name = "held"
character = "held"
pos = [0, 0, 19]
rot = [0, 0, 0]
glow = 1.0

[[entity]]
name = "orun"
character = "orun"
pos = [0, 0, -9]
rot = [180, 0, 0]

"""


class Buch:
    """Sammelt die Einträge der Szene als TOML"""

    def __init__(self):
        self.T = []
        self.lichter = 0

    def tab(self, kopf, **k):
        self.T.append(f"[[{kopf}]]\n" + "".join(f"{a} = {wert(b)}\n" for a, b in k.items()))

    def ding(self, model, pos, yaw=0.0, scale=1.0, nick=0.0, roll=0.0, **k):
        s = scale if np.isscalar(scale) else [float(a) for a in scale]
        name = {"name": k.pop("name")} if "name" in k else {}
        if "light" in k or "fire" in k:
            self.lichter += 1
        self.tab(
            "entity",
            **name,
            model=model,
            pos=[float(a) for a in pos],
            rot=[float(yaw) % 360, float(nick), float(roll)],
            scale=s if isinstance(s, list) else float(s),
            **k,
        )

    def licht(self, pos, farbe, power, radius=0.3, weit=14, flacker=0.0):
        self.lichter += 1
        k = dict(color=farbe, power=float(power), radius=float(radius), range=float(weit), flicker=float(flacker))
        pos = [float(a) for a in pos]
        # Tageslicht liegt fest, Lampen und Jade sind Entitäten, damit Skripte sie dimmen können
        if farbe in (WARM, JADE):
            self.tab(
                "entity",
                pos=pos,
                light=dict(pos=[0, 0, 0], **k),
                tags=["lampenlicht" if farbe is WARM else "jadelicht"],
            )
        else:
            self.tab("light", pos=pos, **k)

    def huelle(self, form, size, pos, yaw=0.0, nick=0.0, roll=0.0):
        rot, form = [float(yaw), float(nick), float(roll)], dict(shape=form, size=[float(a) for a in size])
        self.T.append(
            f"[[entity]]\npos = {wert([float(a) for a in pos])}\nrot = {wert(rot)}\ncollider = {wert(form)}\n"
            'tags = ["huelle"]\n'
        )


by = lambda x, z: float(boden(np.array([x]), np.array([z]))[0])


def richte(x, z, zx=0, zz=0):
    return gier(np.array([zx - x, 0, zz - z]))
