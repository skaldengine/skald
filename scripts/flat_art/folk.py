"""Leute von schräg oben in drei Richtungen: stehen, gehen, zuschlagen, rollen. Dazu ihre Köpfe groß für Gespräche."""

import numpy as np

from core import noise, ramp, rgb, sheet
from grove import Paper, merge, oval

W, H, FOOT = 40, 40, (20, 31)
SKIN = {"fair": ramp("8c4a4a c98062 f0b48c ffdcb8"), "brown": ramp("4a2a34 7d4a40 ab6f50 d49a70")}
BLADE = ramp("6f86a8 b9d4e6 ffffff")
BOOT = ramp("1d1826 3a2c38 5c4444")
DARK = "160f24"

# style: short, bun oder bald. apron, skirt, scarf, tabard, helm: Farbleiter oder nichts
PEOPLE = {
    "hero": {
        "skin": SKIN["fair"],
        "hair": ramp("4a1d22 8a3428 c85a30 f08c44"),
        "style": "short",
        "top": ramp("12313c 1c5a58 2f8a70 74c088"),
        "legs": ramp("241f38 40385c 5f5684"),
        "scarf": ramp("8a5a20 d89a30 ffd866"),
    },
    "marrit": {
        "skin": SKIN["brown"],
        "hair": ramp("55586c 8a90a4 c4c8d0 eef0ec"),
        "style": "bun",
        "top": ramp("3a1838 6c2a52 a4446a d8788c"),
        "skirt": ramp("2a1a3a 4a2c58 6c4478 94689c"),
        "scarf": ramp("8a5a20 d89a30 ffd866"),
    },
    "odo": {
        "skin": SKIN["fair"],
        "hair": ramp("1c1a24 3a3440 5c5058 84746c"),
        "style": "bald",
        "beard": True,
        "top": ramp("3c3a48 666072 948c94 c4b8b0"),
        "legs": ramp("241f38 40385c 5f5684"),
        "apron": ramp("3a2028 6a3c34 945c40 b87c50"),
        "wide": 1.18,
    },
    "pim": {
        "skin": SKIN["brown"],
        "hair": ramp("241420 48242c 744034 9c6040"),
        "style": "short",
        "top": ramp("7a3a1c c0702c ecac48 ffe08c"),
        "legs": ramp("1c2c4c 2c4c74 4c78a0"),
        "size": 0.78,
    },
    "bram": {
        "skin": SKIN["fair"],
        "hair": ramp("6a4420 a87830 dcae50 f8dc88"),
        "style": "short",
        "top": ramp("343c58 58688c 8c9cb8 ccd8e0"),
        "legs": ramp("2c2438 4c3c54 705c70"),
        "tabard": ramp("641c30 a4303c d85848 f48c60"),
        "helm": ramp("343c58 58688c 9cacc4 e4eef0"),
    },
}


def person(o, way="down", step=0.0, bob=0.0, swing=None, roll=None, lean=0.0, k=1, blink=False):
    """way: down, up oder side (nach rechts). step: −1 bis 1, swing: 0 bis 1 durch einen Hieb, roll: 0 bis 1"""
    p = Paper(W * k, H * k)
    size = o.get("size", 1.0)
    x, y = (p.x / k - FOOT[0]) / size + FOOT[0], (p.y / k - FOOT[1]) / size + FOOT[1]
    mx, low, wide = FOOT[0], FOOT[1], o.get("wide", 1.0)
    side, up = way == "side", way == "up"
    legs = o.get("legs", o.get("skirt"))
    if roll is not None:
        cy = low - 6.5
        r, a = oval(x, y, mx, cy, 7, 6.4), np.arctan2(y - cy, x - mx) + roll * 2 * np.pi
        p.put(r < 1, o["top"], 0.72 - r * 0.3 - (y - cy) * 0.03, 5 - r * 4)
        p.put((r < 1) & (np.sin(a) > 0.45), o["hair"], 0.75 - r * 0.2 - (y - cy) * 0.03, 5 - r * 4)
        p.put((r < 0.8) & (np.abs(np.sin(a - 0.2)) < 0.16), o.get("scarf", legs), 0.8, 5)
        return p.done(0.55, DARK)
    # Beine
    for n in (-1, 1):
        lift = max(step * n, 0) * 2.0
        fx = mx + (step * n * 3.2 if side else n * 2.5 * wide)
        top = low - 8 + bob
        on = (np.abs(x - (mx + (fx - mx) * np.clip((y - top) / 7, 0, 1))) < 1.9) & (y > top) & (y < low - lift)
        p.put(on, legs, 0.55 - (x - fx) * 0.08 - (side and n < 0) * 0.25, 2)
        p.put(on & (y > low - 3.2 - lift), BOOT, 0.7 - (y - low) * 0.05 - (x - fx) * 0.1, 2)
        if side:
            p.put(oval(x, y, fx + 1.2, low - 1.1 - lift, 2.3, 1.2) < 1, BOOT, 0.65, 2)
    by = low - 11.5 + bob
    cx = mx + lean * 0.5
    half = (3.8 if side else 5.0) * wide
    # Hinterer Arm
    if side:
        arm(p, x, y, o, cx - 0.5 - step * 3.0, by + 2.0, 0.3)
    # Rumpf, unten etwas weiter
    t = np.clip((y - by + 5) / 10, 0, 1)
    u = (x - cx) / (half * (0.86 + 0.18 * t))
    body = (np.abs(u) < 1) & (y > by - 5) & (y < by + 5)
    p.put(body, o["top"], 0.64 - u * 0.20 - t * 0.16 + (np.abs(u) > 0.8) * -0.08, 5 * (1 - u * u) + 1)
    if "skirt" in o:
        t = np.clip((y - by - 2) / 9, 0, 1)
        u = (x - cx) / (half * (1.0 + 0.45 * t))
        fold = np.sin(u * 6 + step * 2) * 0.12
        on = (np.abs(u) < 1) & (y > by + 2) & (y < low - 1.4 + np.sin(x * 1.7 + step * 2) * 0.4)
        p.put(on, o["skirt"], 0.66 - u * 0.2 - t * 0.14 + fold, 5 * (1 - u * u))
    if "tabard" in o:
        on = (np.abs(x - cx - side * 0.8) < 2.8) & (y > by - 4.4) & (y < by + 7)
        p.put(on, o["tabard"], 0.66 - (x - cx) * 0.06 - (y - by) * 0.02, 6)
    if "apron" in o and not up:
        on = (np.abs(x - cx - side * 1.6) < (2.4 if side else 3.4)) & (y > by - 2.6) & (y < by + 7.5)
        p.put(on, o["apron"], 0.62 - (x - cx) * 0.05 - (np.abs(y - by - 2.5) < 0.5) * 0.25, 6)
    p.put(body & (np.abs(y - by - 3.4) < 0.7), BOOT, 0.75, 6)
    # Arme: beim Hieb zeigt der vordere mit
    if side:
        if swing is None:
            arm(p, x, y, o, cx + 0.5 + step * 3.0, by + 2.4, 0.62)
        else:
            arm(p, x, y, o, cx + 4.6, by + 0.5 + (swing - 0.5) * 5, 0.62)
    else:
        for n in (-1, 1):
            out = 0.0 if swing is None or n < 0 else 1.6
            arm(p, x, y, o, cx + n * (half + 0.9 + out), by + 1.8 - step * n * 1.6 - out, 0.60 - n * 0.08)
    if "scarf" in o:
        p.put(oval(x, y, cx + side * 0.5, by - 4.4, 4.4 * wide, 1.9) < 1, o["scarf"], 0.68 - (x - cx) * 0.05, 7)
        if up or side:
            s = np.clip((y - by + 4) / 7, 0, 1)
            tx = cx - 3.4 * side - s * (3.0 + abs(step)) * side + np.sin(s * 3 + step * 2) * up
            tail = np.abs(x - tx) < 1.5 - s * 0.4
            p.put(tail & (y > by - 4) & (y < by + 3), o["scarf"], 0.6 - s * 0.3, 7)
    head(p, x, y, o, way, mx + lean, by - 9.6, blink)
    if swing is not None:
        blade(p, x, y, way, swing, mx, by)
    return p.done(0.55, DARK)


def arm(p, x, y, o, ax, ay, light):
    p.put(oval(x, y, ax, ay, 1.9, 3.6) < 1, o["top"], light - (y - ay) * 0.03, 6)
    p.put(oval(x, y, ax, ay + 3.4, 1.6, 1.5) < 1, o["skin"], light + 0.1, 6)


def head(p, x, y, o, way, hx, hy, blink):
    side, up = way == "side", way == "up"
    skin, hair, style = o["skin"], o["hair"], o["style"]
    r = oval(x, y, hx, hy, 6.0, 5.8)
    shade = 0.80 - r * 0.20 - (y - hy) * 0.04 - (x - hx) * 0.025
    if style == "bun":
        bun = oval(x, y, hx - (4.6 if side else 0), hy - (4.4 if side else 6.4), 3.0, 2.6)
        p.put(bun < 1, hair, 0.8 - bun * 0.3, 7)
    p.put(r < 1, skin, shade, 9 - r * 5)
    if side:
        p.put(oval(x, y, hx + 5.8, hy + 1.6, 1.2, 1.1) < 1, skin, 0.7, 7)
    # Haar: oben eine Kappe mit Stirnfransen, hinten alles
    strand = (noise(x / 1.3, y / 4, 0, 5) - 0.5) * 0.3
    big = oval(x, y, hx - side * 0.6, hy - 0.5, 6.7, 6.3)
    line = hy - 1.4 + np.abs(np.sin((x - hx) * 1.1)) * 1.3
    if up:
        cover = (big < 1) & (y < hy + (3.0 if style == "bald" else 4.6)) & ((style != "bald") | (y > hy - 1))
    elif side:
        cover = (big < 1) & ((y < line - 1.2 + (x < hx) * 9) & (x < hx + 5.5)) & (y < hy + 4.2)
        cover &= (style != "bald") | ((y > hy - 1.5) & (x < hx - 1))
    else:
        cover = (big < 1) & ((y < line) | ((np.abs(x - hx) > 5.0) & (y < hy + 2.6)))
        cover &= (style != "bald") | ((np.abs(x - hx) > 4.9) & (y > hy - 1.6))
    p.put(cover, hair, 0.76 - big * 0.18 - (y - hy) * 0.03 + strand, 10 - big * 5)
    if o.get("beard") and not up:
        on = (r < 1.12) & (y > hy + 1.9 + (np.abs(x - hx - side * 2.5) < 1.5) * -0.2) & (x > hx - 4.5 + side * 2)
        on |= oval(x, y, hx + side * 2.2, hy + 5.2, 3.6, 2.8) < 1
        p.put(on, hair, 0.72 - (y - hy) * 0.05 + strand, 9)
        p.put((np.abs(x - hx - side * 3) < 1.2) & (np.abs(y - hy - 3.3) < 0.5), skin, 0.1, 8)
    if not up:
        for e in (3.1,) if side else (-2.3, 2.3):
            on = (np.abs(x - hx - e) < 0.62) & (np.abs(y - hy - 0.9) < (0.3 if blink else 1.05))
            p.put(on & (r < 1), ramp(f"{DARK} {DARK}"), 0.5, 8)
        if not side and "helm" not in o:
            for e in (-3.9, 3.9):
                p.put((oval(x, y, hx + e, hy + 2.7, 1.2, 0.8) < 1) & (r < 0.95) & ~cover, skin, 0.62, 8)
    if "helm" in o:
        on = (oval(x, y, hx, hy - 0.8, 7.0, 6.6) < 1) & (y < hy - 1.2 + up * 5)
        p.put(on, o["helm"], 0.82 - (y - hy + 4) * 0.05 - (x - hx) * 0.05, 11)
        p.put(on & (np.abs(y - hy + 1.8 - up * 5) < 0.7), o["helm"], 0.2, 12)
        p.put((np.abs(x - hx + side) < 1.0) & (y > hy - 9.4) & (y < hy - 3), o["helm"], 0.95, 13)


def blade(p, x, y, way, swing, mx, by):
    """Klinge: ein Bogen, der hinter ihr ausläuft"""
    base = {"side": 0.0, "down": np.pi / 2, "up": -np.pi / 2}[way]
    a0 = base - 1.9 + 3.6 * swing
    cx, cy = mx + np.cos(base) * 1.5, by + np.sin(base) * 1.5
    ang = (np.arctan2(y - cy, x - cx) - a0 + np.pi) % (2 * np.pi) - np.pi
    rr = np.hypot(x - cx, y - cy)
    trail = (ang < 0.1) & (ang > -1.5 * min(swing * 2 + 0.2, 1)) & (rr > 7.5 - ang * 1.6) & (rr < 13.6 + ang * 0.9)
    p.put(trail, BLADE, 0.95 + ang * 0.6, 3)
    p.put((np.abs(ang) * rr < 1.1) & (rr > 5) & (rr < 14), BLADE, 0.9, 3)


def walks(o, ways=("down", "side", "up")):
    """Stehen und Gehen in jede Richtung, als Liste von Bildern und als Beschreibung"""
    frames, clips = [], {}

    def clip(name, some, **more):
        clips[name] = {"frames": f"{len(frames)}-{len(frames) + len(some) - 1}", **more}
        frames.extend(some)

    for way in ways:
        still = [person(o, way, bob=b, blink=i == 5) for i, b in enumerate((0, 0, 0.5, 0.9, 0.9, 0.5))]
        clip(f"idle_{way}", still, speed=4)
        turn = [i / 8 * 2 * np.pi for i in range(8)]
        run = [person(o, way, np.sin(a), 0.5 - abs(np.cos(a)) * 1.2, lean=1.2 * (way == "side")) for a in turn]
        clip(f"run_{way}", run, speed=12, events={2: "step", 6: "step"})
    return frames, clips, clip


def hero():
    o = PEOPLE["hero"]
    frames, clips, clip = walks(o)
    for way in ("down", "side", "up"):
        cuts = [person(o, way, 0.6, swing=v, lean=1.6 * (way == "side")) for v in (0.12, 0.45, 0.8, 0.98)]
        clip(f"slash_{way}", cuts, speed=18, once=True)
    clip("roll", [person(o, "side", roll=i / 6) for i in range(6)], speed=22)
    return merge(frames, 10), clips


def folk(name):
    frames, clips, _ = walks(PEOPLE[name])
    return merge(frames, 10), clips


def face(name, k=3):
    """Kopf und Schultern in doppelter Feinheit auf dunklem Grund, für das Fenster eines Gesprächs"""
    c = person(PEOPLE[name], "down", k=k)[0]
    size = PEOPLE[name].get("size", 1.0)
    n, top = 20 * k, int((FOOT[1] - 30 * size) * k) + 1
    cut = c[max(top, 0) : max(top, 0) + n, 10 * k : 10 * k + n]
    back = np.zeros((n, n, 4))
    y = np.linspace(0, 1, n)[:, None, None]
    back[..., :3], back[..., 3] = rgb("26304e") * (1 - y) + rgb("121427") * y, 1
    a = cut[..., 3:]
    back[..., :3] = back[..., :3] * (1 - a) + cut[..., :3] * a
    return np.repeat(np.repeat(back, 4, 0), 4, 1)


if __name__ == "__main__":
    # Zum Ansehen: python scripts/flat_art/folk.py aus.png
    import sys

    from core import save_color

    ways = [(w, s) for w in ("down", "side", "up") for s in (0, 0.9)]
    rows = [np.concatenate([person(o, *a)[0] for a in ways], 1) for o in PEOPLE.values()]
    save_color(sys.argv[1], sheet(rows, 1))
