"""Was im Berg haust und was dort verloren ging: Schreiber aus Knochen, bissige Geldkassetten, der Eintreiber, eine
Gans. Alle von schräg oben, das Licht kommt von links oben."""

import numpy as np

from core import ramp
from folk import DARK
from grove import AMBER, Paper, merge, oval

BONE = ramp("4a4258 8c8494 c8c0b4 f4ecd4")
CLOTH = ramp("1c1c38 303460 4c5890 7c94bc")
IRON = ramp("201e30 40405a 6c7088 a4aec0 e0ecf0")
WOOD = ramp("2c1a28 5a3230 8a5234 b87c44 e0b070")
ROBE = ramp("1a1028 34183c 5c2448 8c3850 bc5c54")
GOLD = ramp("5a3018 a86420 e8a830 ffe070 fff8c8")
PLUME = ramp("8c90ac c4c8d8 eceef0 ffffff")
BILL = ramp("8a4018 e07c28 ffb850")
COLD = "7fe8ff"


def eyes(p, x, y, spots, r=0.7, color=COLD, glow=0.9):
    for ex, ey in spots:
        on = oval(x, y, ex, ey, r, r + 0.35) < 1
        p.put(on, ramp(f"{color} ffffff"), 0.9, 8)
        p.glow(on, color, glow)


def clerk(way="down", step=0.0, bob=0.0, throw=None):
    """Schreiber: Schädel mit Augenschirm, Ärmelschoner, eine Feder in der Hand"""
    p = Paper(32, 40)
    x, y, mx, low = p.x, p.y, 16, 36
    side, up = way == "side", way == "up"
    for n in (-1, 1):
        fx, lift = mx + (step * n * 3 if side else n * 2.2), max(step * n, 0) * 2
        p.put((np.abs(x - fx) < 1.0) & (y > low - 8) & (y < low - lift), BONE, 0.45 + 0.2 * (n > 0), 2)
        p.put(oval(x, y, fx + side, low - 0.8 - lift, 1.9, 1.1) < 1, BONE, 0.6, 2)
    by = low - 12 + bob
    half = 3.4 if side else 4.6
    u = (x - mx) / half
    on = (np.abs(u) < 1 - np.clip((y - by) / 30, 0, 0.2)) & (y > by - 5) & (y < by + 6.5 + np.sin(x * 2.1) * 0.9)
    p.put(on, CLOTH, 0.62 - u * 0.2 - (y - by) * 0.025, 4 * (1 - u * u))
    if not up:
        rib = (np.abs(x - mx - side) < 2.4) & (y > by - 3.6) & (y < by + 3)
        p.put(rib, BONE, 0.86 - ((y - by) % 2 < 1) * 0.6, 5)
    lift = 0 if throw is None else np.sin(throw * np.pi) * 6
    for n in (-1, 1) if not side else (1,):
        ax, ay = mx + n * (half + 1.2) + side * -2.4, by + 1.5 - (lift if n > 0 else 0)
        p.put(oval(x, y, ax, ay, 1.3, 3.4) < 1, CLOTH, 0.55, 5)
        p.put(oval(x, y, ax, ay + 3.4, 1.2, 1.2) < 1, BONE, 0.8, 6)
    # Die Feder
    fx, fy = (mx + half + 1.6 - side * 1.2), by + 4 - lift
    quill = (np.abs(x - fx - (fy - y) * 0.35) < 1.0 - np.abs(y - fy + 5) * 0.08) & (y < fy) & (y > fy - 10)
    p.put(quill, PLUME, 0.7 - (x - fx) * 0.1, 7)
    hx, hy = mx + side * 0.8, by - 10
    r = oval(x, y, hx, hy, 5.6, 5.2)
    jaw = (np.abs(x - hx - side) < 3.3) & (y > hy + 2) & (y < hy + 6.4)
    p.put(jaw, BONE, 0.66 - (x - hx) * 0.05, 6)
    p.put(r < 1, BONE, 0.86 - r * 0.24 - (y - hy) * 0.03 - (x - hx) * 0.03, 9 - r * 5)
    if not up:
        spots = [(hx + 2.8, hy + 0.9)] if side else [(hx - 2.1, hy + 0.9), (hx + 2.1, hy + 0.9)]
        for ex, ey in spots:
            p.put(oval(x, y, ex, ey, 1.7, 1.8) < 1, ramp(f"{DARK} 2a2440"), 0.2, 4)
        eyes(p, x, y, spots)
        p.put(jaw & (y > hy + 4.2) & (np.floor(x) % 2 == 0), BONE, 0.2, 5)
    # Augenschirm
    p.put(oval(x, y, hx + side * 1.4, hy - 2.0, 6.4, 1.7) < 1, ramp("0e3c30 1c7050 44b070"), 0.65 - (x - hx) * 0.05, 11)
    return p.done(0.55, DARK)


def clerks():
    frames, clips = [], {}

    def clip(name, some, **o):
        clips[name] = {"frames": f"{len(frames)}-{len(frames) + len(some) - 1}", **o}
        frames.extend(some)

    for way in ("down", "side", "up"):
        clip(f"idle_{way}", [clerk(way, bob=b) for b in (0, 0.5, 1, 0.5)], speed=5)
        clip(
            f"run_{way}", [clerk(way, np.sin(i / 6 * 2 * np.pi), abs(np.sin(i / 6 * np.pi))) for i in range(6)], speed=9
        )
        clip(f"throw_{way}", [clerk(way, throw=t) for t in (0.2, 0.5, 0.5, 0.8, 1)], speed=10, once=True)
    return merge(frames, 10), clips


def coffer(k=0, up=0.0, mouth=0.0, squash=0.0):
    """Geldkassette mit Zähnen. mouth: 0 zu bis 1 weit offen"""
    p = Paper(28, 32)
    x, y, mx, low = p.x, p.y, 14, 29 - up
    wide, high = 9 + squash, 7.5 - squash
    base = (np.abs(x - mx) < wide) & (y > low - high) & (y < low)
    p.put(base, WOOD, 0.58 - (x - mx) * 0.018 - ((y - low) % 3 < 1) * 0.16, 4)
    gap = mouth * 6
    if gap > 0:
        inner = (np.abs(x - mx) < wide - 1) & (y > low - high - gap) & (y <= low - high + 0.5)
        p.put(inner, ramp("1a0818 5c1428 a83040"), 0.5 + (y > low - high - gap * 0.4) * 0.4, 1)
    lid = low - high - gap
    dome = (np.abs(x - mx) < wide) & (y > lid - 5 - (1 - ((x - mx) / wide) ** 2) * 2) & (y < lid + 0.5)
    p.put(dome, WOOD, 0.78 - (y - lid + 5) * 0.05 - (x - mx) * 0.02, 7)
    for bx in (-wide + 1, 0, wide - 1):
        band = (np.abs(x - mx - bx) < 1.1) & (base | dome)
        p.put(band, IRON, 0.62 - (x - mx) * 0.02 + dome * 0.12, 8)
    p.put((base & (y > low - 1.6)) | (dome & (y > lid - 1)), IRON, 0.5 - (x - mx) * 0.02, 8)
    if gap > 1:
        for edge, s in ((lid + 0.5, 1), (low - high + 0.5, -1)):
            tooth = np.abs((x - mx) % 4 - 2) < 1.7 - (y - edge) * s * 0.75
            p.put(tooth & ((y - edge) * s > -0.5) & ((y - edge) * s < 2.4) & (np.abs(x - mx) < wide - 1), PLUME, 0.8, 6)
        eyes(p, x, y, [(mx - 4, lid - 2.6), (mx + 4, lid - 2.6)], 0.9, "ffb040")
    else:
        p.put(oval(x, y, mx, lid + 1.5, 2.2, 2.4) < 1, GOLD, 0.7 - (x - mx) * 0.08, 9)
        p.put((np.abs(x - mx) < 0.6) & (np.abs(y - lid - 1.7) < 1), ramp(f"{DARK} {DARK}"), 0, 5)
    return p.done(0.6, DARK)


def coffers():
    hop = [coffer(mouth=0.2, squash=1.2), coffer(up=3, mouth=0.8, squash=-0.8), coffer(up=5, mouth=1)]
    hop += [coffer(up=2, mouth=0.6), coffer(mouth=0.1, squash=1.6)]
    awake = [coffer(mouth=m) for m in (0.25, 0.4, 0.5, 0.4)]
    clips = {
        "shut": {"frames": "0"},
        "idle": {"frames": "1-4", "speed": 7},
        "hop": {"frames": "5-9", "speed": 10, "once": True},
    }
    return merge([coffer(), *awake, *hop], 10), clips


def goose(way="side", step=0.0, neck=0.0, wing=0.0):
    """Bischof, die Gans. neck: gereckt, wing: schlägt"""
    p = Paper(28, 28)
    x, y, mx, low = p.x, p.y, 13, 25
    side, up = way == "side", way == "up"
    for n in (-1, 1):
        fx, lift = mx + (step * n * 2.4 if side else n * 2.4), max(step * n, 0) * 1.6
        p.put((np.abs(x - fx) < 0.7) & (y > low - 4) & (y < low - lift), BILL, 0.45, 1)
        p.put(oval(x, y, fx + side * 0.9, low - 0.5 - lift, 1.9, 0.9) < 1, BILL, 0.6, 1)
    cy = low - 7 + abs(step) * -0.6
    r = oval(x, y, mx - side * 1.5, cy, 7.2 if side else 5.4, 4.7)
    p.put(r < 1, PLUME, 0.84 - r * 0.3 - (y - cy) * 0.05, 7 - r * 4)
    if side:
        tail = oval(x, y, mx - 8.4, cy - 1.8, 2.6, 1.6)
        p.put(tail < 1, PLUME, 0.8 - tail * 0.3, 4)
    for n in (1,) if side else (-1, 1):
        wx, wy = mx - side * 2.6 + (0 if side else n * 4.8), cy - 0.4 - wing * 3.5
        w = oval(x, y, wx, wy, 4.6 if side else 1.9, 2.6 + wing * 2.4)
        p.put(w < 1, PLUME, 0.62 - (y - wy) * 0.08 - ((x + y) % 3 < 1) * 0.16, 9 - w * 3)
    nx, top = mx + side * 4.6, cy - 9 - neck * 3
    on = (np.abs(x - nx + side * np.sin((y - top) * 0.35) * 0.8) < 1.7) & (y > top) & (y < cy)
    p.put(on, PLUME, 0.80 - (x - nx) * 0.1, 8)
    h = oval(x, y, nx + side * 0.6, top, 2.8, 2.5)
    p.put(h < 1, PLUME, 0.95 - h * 0.25, 9)
    if not up:
        bx = nx + (4.0 if side else 0)
        bill = oval(x, y, bx, top + (0.7 if side else 1.4), 2.6 if side else 1.4, 1.1 + (neck > 0.5) * 0.5)
        p.put(bill < 1, BILL, 0.72 - (y - top) * 0.1, 10)
        for e in (1.3,) if side else (-1.5, 1.5):
            p.put((np.abs(x - nx - e) < 0.6) & (np.abs(y - top + 0.5) < 0.6), ramp(f"{DARK} {DARK}"), 0, 9)
    return p.done(0.5, "2a2c48")


def geese():
    frames, clips = [], {}
    for way in ("down", "side", "up"):
        some = [goose(way), goose(way, neck=0.3), goose(way, neck=0.5), goose(way, neck=0.3)]
        some += [goose(way, np.sin(i / 6 * 2 * np.pi)) for i in range(6)]
        some += [goose(way, neck=1, wing=w) for w in (0.4, 1, 0.3, 1, 0.3)]
        n = len(frames)
        clips[f"idle_{way}"] = {"frames": f"{n}-{n + 3}", "speed": 3}
        clips[f"run_{way}"] = {"frames": f"{n + 4}-{n + 9}", "speed": 12}
        clips[f"honk_{way}"] = {"frames": f"{n + 10}-{n + 14}", "speed": 11, "once": True}
        frames += some
    return merge(frames, 15), clips


def collector(bob=0.0, arm=0.0, book=0.0, lean=0.0, hurt=0.0, kneel=0.0):
    """Der Eintreiber: hoch, in rotem Amtsrock, Kette aus Münzen, Hauptbuch. arm: erhobene Hand, book: Buch über Kopf"""
    p = Paper(64, 72)
    x, y, mx, low = p.x, p.y, 32 + lean, 67
    x = x - (low - y) * hurt * 0.12
    by = low - 24 + bob + kneel * 9
    t = np.clip((y - by + 12) / (low - by + 12), 0, 1)
    half = 7.5 + 8.5 * t**1.4 + np.sin(y * 0.3 + bob) * 0.5
    u = (x - mx) / half
    hem = low - 1 + np.sin(x * 0.9 + bob * 2) * 1.2
    p.put(
        (np.abs(u) < 1) & (y > by - 12) & (y < hem),
        ROBE,
        0.64 - u * 0.22 - t * 0.16 + np.sin(u * 9) * 0.09,
        9 * (1 - u * u),
    )
    p.put((np.abs(u) < 1) & (y > hem - 3.5) & (y < hem - 1), GOLD, 0.55 - u * 0.2, 9)
    p.put((np.abs(x - mx) < 1.3) & (y > by - 8) & (y < hem - 3), GOLD, 0.42, 10)
    # Kette aus Münzen
    for i in range(9):
        a = np.pi * (i + 0.5) / 9
        cx, cy = mx - np.cos(a) * 9.5, by - 7 + np.sin(a) * 9
        c = oval(x, y, cx, cy, 1.9, 1.9)
        p.put(c < 1, GOLD, 0.85 - c * 0.35, 12)
    for n in (-1, 1):
        up = (arm if n > 0 else 0) * 14 + book * 20
        ax, ay = mx + n * (11.5 - book * 2), by - 2 - up * 0.5
        p.put(oval(x, y, ax, ay, 4.0, 8.4) < 1, ROBE, 0.62 - n * 0.1 - (y - ay) * 0.015, 11)
        hand = ay + 8 - up * 0.72
        p.put(oval(x, y, ax, ay + (7 if up < 8 else -7), 3.4, 2.0) < 1, GOLD, 0.6, 12)
        p.put(oval(x, y, ax + n * 0.4, hand if up < 8 else ay - 10, 2.6, 2.8) < 1, BONE, 0.82, 13)
    # Hauptbuch, unter dem Arm oder über dem Kopf
    bx, bz = (mx - 13, by + 5) if book < 0.3 else (mx, by - 36 + (1 - book) * 24)
    w, h = (5.5, 7) if book < 0.3 else (12, 6)
    p.put((np.abs(x - bx) < w) & (np.abs(y - bz) < h), ramp("142c34 1e4c4c 34786a 60a888"), 0.6 - (y - bz) * 0.03, 14)
    p.put((np.abs(x - bx) < w - 1.5) & (np.abs(y - bz - h + 1.4) < 1), BONE, 0.9, 13)
    p.put(oval(x, y, bx, bz, 2, 2) < 1, GOLD, 0.8, 15)
    # Schädel mit Perücke und Hut
    hx, hy = mx + lean * 0.3, by - 21
    for n in (-1, 1):
        for i in range(4):
            c = oval(x, y, hx + n * (8.4 + i * 0.3), hy + 1 + i * 3.6, 3.4, 2.5)
            p.put(c < 1, PLUME, 0.7 - c * 0.35 - n * 0.06, 10)
    p.put((np.abs(x - hx) < 4.8) & (y > hy + 4) & (y < hy + 10.5), BONE, 0.62 - (x - hx) * 0.03, 11)
    r = oval(x, y, hx, hy, 8.2, 7.8)
    p.put(r < 1, BONE, 0.88 - r * 0.22 - (y - hy) * 0.02 - (x - hx) * 0.02, 15 - r * 6)
    spots = [(hx - 3.2, hy + 1.6), (hx + 3.2, hy + 1.6)]
    for ex, ey in spots:
        p.put(oval(x, y, ex, ey, 2.5, 2.6) < 1, ramp(f"{DARK} 2a2440"), 0.2, 9)
    eyes(p, x, y, spots, 1.1 - 0.5 * kneel, COLD, 1.0 - 0.6 * kneel)
    p.put((np.abs(x - hx) < 0.8) & (np.abs(y - hy - 4.6) < 1.1), BONE, 0.1, 9)
    p.put((np.abs(x - hx) < 4) & (np.abs(y - hy - 8.6) < 0.9) & (np.floor(x) % 2 == 0), BONE, 0.15, 10)
    brim = oval(x, y, hx, hy - 4.6, 14.5, 3.0 + 0 * x)
    p.put(brim < 1, CLOTH, 0.55 - (x - hx) * 0.012, 18)
    crown = (np.abs(x - hx) < 8.2 - (hy - 5 - y) * 0.16) & (y > hy - 15.5) & (y < hy - 4.5)
    p.put(crown, CLOTH, 0.66 - (x - hx) * 0.035, 20 - np.abs(x - hx) * 0.5)
    p.put(crown & (y > hy - 8.2), AMBER, 0.62 - (x - hx) * 0.04, 20)
    p.put(oval(x, y, hx + 4, hy - 7, 1.9, 1.9) < 1, GOLD, 0.9, 22)
    return p.done(0.5, DARK)


def collectors():
    frames, clips = [], {}

    def clip(name, some, **o):
        clips[name] = {"frames": f"{len(frames)}-{len(frames) + len(some) - 1}", **o}
        frames.extend(some)

    clip("idle", [collector(b) for b in (0, 0.6, 1.2, 1.4, 1.2, 0.6)], speed=6)
    clip(
        "throw",
        [collector(0, a, lean=v) for a, v in ((0.5, -2), (1, -3), (1, -3), (0.6, 2), (0.2, 1))],
        speed=9,
        once=True,
    )
    up = [collector(0, 0, b) for b in (0.4, 0.8, 1, 1, 1)]
    clip("slam", [*up, collector(3, 0, 0.35), collector(4), collector(2)], speed=9, once=True)
    clip("hurt", [collector(1, hurt=1), collector(0.5, hurt=0.5)], speed=9, once=True)
    clip("kneel", [collector(kneel=k) for k in (0.3, 0.7, 1.0)], speed=5, once=True)
    return merge(frames, 6), clips
