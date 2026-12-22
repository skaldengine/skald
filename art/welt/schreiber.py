"""Schreibt die Einträge der Szene als TOML: gesammelt in O, abgelegt von welt.py"""

import numpy as np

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


KOPF = """# Von art/welt.py erzeugt. Änderungen hier wirken sofort, gehen aber \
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
"""


def titel(t):
    O.append("# ---------------- " + t + "\n")


def frei(model, x, y, z, yaw=0, **k):
    block("entity", model=model, pos=[x, y, z], rot=yaw if isinstance(yaw, list) else [yaw, 0, 0], **k)
