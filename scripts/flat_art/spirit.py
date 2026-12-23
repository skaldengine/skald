"""Gemalte Heldin: ein kleiner Geist im hellen Umhang mit Blattohren, dunklem Gesicht und einem leuchtenden Band."""

import numpy as np

from brush import Sheet, area, limb, melt, oval, stroke
from core import sheet, smooth

W, H = 176, 176
FOOT = (88, 168)
CLOTH = "f4ead8 c9b8c4 7f7ba6"
SHADE = "6a6596 3b3a68"
BAND = "ffb347"
DARK = "141226"


def pose(
    bob=0.0,
    lean=0.0,
    legs=((0, 0), (0, 0)),
    wind=0.0,
    phase=0.0,
    squash=0.0,
    hem=0.0,
    ears=0.0,
    blink=0.0,
    tuck=0.0,
    turn=0.0,
):
    """Maße in Punkten. lean: Kopf nach vorn, legs: Füße neben ihrer Ruhestelle, wind: wie weit das Band nach hinten
    weht, ears: Ohren nach hinten gelegt, turn: der ganze Körper gedreht, im Bogenmaß"""
    s = Sheet(W, H, 2)
    x, y = s.x, s.y
    if turn:
        c, n = np.cos(turn), np.sin(turn)
        mx, my = FOOT[0], FOOT[1] - 62
        x, y = mx + (x - mx) * c + (y - my) * n, my + (y - my) * c - (x - mx) * n
    base = FOOT[1] - 23 + tuck * 0.4 + bob * 0.4
    neck = np.array([FOOT[0] + lean * 0.7, base - 47 + squash + bob])
    head = np.array([FOOT[0] + lean + 2, neck[1] - 24 + squash * 0.3])
    mx = FOOT[0]
    # Band hinter allem: zwei Enden, die im Wind schlagen
    for k, (long, width, part) in enumerate(((66, 6.0, 0.0), (50, 4.6, 1.3))):
        pts = []
        for i in range(6):
            t = i / 5
            back = long * t * (0.35 + 0.65 * wind)
            down = long * t * (1 - wind) * 0.75
            wave = np.sin(phase * 2 * np.pi - t * 4.2 + part) * (3 + 8 * wind) * t
            pts.append((neck[0] - 6 - back + wave * (1 - wind), neck[1] + 6 + down - k * 5 * t + wave * wind))
        s.lay(
            stroke(x, y, pts, [3, width, width * 0.9, width * 0.6, 0.8]),
            "ff9a3c ffd27a" if k == 0 else "d96a2b f0a048",
            3,
            glow=0.9 if k == 0 else 0.5,
            dry=0.05,
        )
    # Beine
    for i, (fx, fy) in enumerate(legs):
        hip = (mx - 8 + i * 15, base - 6)
        foot = (mx - 9 + i * 17 + fx, FOOT[1] - 5 - fy - tuck)
        knee = ((hip[0] + foot[0]) / 2 + 3, (hip[1] + foot[1]) / 2)
        d = stroke(x, y, [hip, knee, foot], [6, 5, 4.4], 6)
        d = np.minimum(d, limb(x, y, (foot[0] - 1, foot[1] + 0.5), (foot[0] + 7, foot[1] + 1.5), 4.6, 3.4))
        s.lay(d, "4a4676 2c2a50" if i else "38355e 201e3e", 4)
    # Umhang mit wehendem Saum
    side = 27 + squash * 0.6
    h = [np.sin(phase * 2 * np.pi + k * 1.9) * (2.5 + abs(hem) * 0.25) for k in range(5)]
    cloak = [
        (neck[0] - 9, neck[1] - 6),
        (neck[0] + 9, neck[1] - 6),
        (neck[0] + 17, neck[1] + 14),
        (mx + side - hem * 0.35, base + 2 + h[0]),
        (mx + side * 0.45 - hem * 0.6, base + 8 + h[1]),
        (mx - side * 0.05 - hem * 0.8, base + 3 + h[2]),
        (mx - side * 0.5 - hem, base + 9 + h[3]),
        (mx - side - hem * 1.3, base + 2 + h[4] - abs(hem) * 0.3),
        (neck[0] - 17, neck[1] + 14),
    ]
    d = area(x, y, cloak, 8)
    s.lay(d, CLOTH, 13, 2, rim="fffaf0", rim_width=3)
    # Falten
    for k in (-0.55, -0.1, 0.4):
        a = (neck[0] + k * 14, neck[1] + 12)
        b = (mx + k * side - hem * 0.8, base + 2)
        s.lay(
            np.maximum(stroke(x, y, [a, ((a[0] + b[0]) / 2 - 2, (a[1] + b[1]) / 2), b], [0.4, 1.7, 3.2], 6), d + 1.5),
            SHADE,
            3,
            -1,
            alpha=0.35,
            dry=0,
            flat=True,
            soft=1.6,
        )
    # Knoten des Bands am Hals
    s.lay(
        limb(x, y, (neck[0] - 12, neck[1] - 1), (neck[0] + 13, neck[1] + 1), 5.4, 5.0),
        "ffc060 e88434",
        4,
        4,
        glow=0.75,
        dry=0.05,
    )
    # Ohren wie Blätter
    for i, k in enumerate((-1, 1)):
        root = head + (k * 13 - 3, -14)
        tip = root + (k * 9 - 12 - ears * 22, -40 + ears * 26 + (3 if k > 0 else 0))
        mid = (root + tip) / 2 + (k * 7 - ears * 3, 2 + ears * 2)
        ear = stroke(x, y, [root, mid, tip], [7, 9.5, 6.5, 0.6], 10)
        s.lay(ear, "e9dcd4 b7a9c4" if i else "b5a6c2 8a80ac", 6, 1, rim="fff6ea" if i else None)
        s.lay(ear + 5, "d98d7c 8a5a80", 3, 0, alpha=0.75, soft=1.2, dry=0)
    # Kapuze und dunkles Gesicht
    hood = melt(oval(x, y, head[0], head[1], 27, 25), oval(x, y, head[0] - 9, head[1] + 7, 21, 19), 8)
    s.lay(hood, "fbf3e4 e6d8d6 a79dc0", 17, 5, rim="ffffff", rim_width=3.5)
    face = oval(x, y, head[0] + 7, head[1] + 4, 17.5, 15.5)
    s.lay(np.maximum(face, hood + 3), "1d1838 0c0a1c", 5, 2, dry=0, soft=0.7)
    # Augen
    for k in (-1, 1):
        e = oval(x, y, head[0] + 9 + k * 7.2, head[1] + 4.5, 3.7, 5.6 * (1 - blink) + 0.5)
        s.lay(e, "fff2c0 ffc861", 2, 1, glow=1.0, dry=0)
    # Unten kühler und dunkler, damit er auf dem Boden steht
    s.tint("4b4a86", smooth(base - 26, FOOT[1] + 4, s.y) * 0.45 * (s.light.sum(-1) < 0.1))
    return s.out(1.0)


def frames():
    """Alle Bilder in der Reihenfolge des Bogens"""
    out = []
    for i in range(8):
        t = i / 8
        k = np.sin(t * 2 * np.pi)
        out.append(pose(bob=k * 1.6, phase=t, wind=0.12, squash=k * 0.8, blink=1.0 if i == 5 else 0.0, ears=0.04 * k))
    for i in range(10):
        t = i / 10 * 2 * np.pi
        legs = [(np.cos(t + a) * 19, max(np.sin(t + a), 0) * 15) for a in (0, np.pi)]
        out.append(
            pose(
                bob=-abs(np.sin(t)) * 5 + 2,
                lean=9,
                legs=[(a - 3, b) for a, b in legs],
                wind=0.9,
                phase=i / 10,
                hem=11 + 3 * np.sin(2 * t),
                ears=0.55 + 0.1 * np.sin(2 * t),
            )
        )
    # 18–19 hoch, 20–21 hinunter
    for i in range(2):
        out.append(pose(bob=-3, lean=5, legs=((-9, 7), (4, 15)), wind=0.55, phase=i * 0.4, hem=3, ears=0.7, tuck=3))
    for i in range(2):
        out.append(
            pose(bob=1, lean=2, legs=((-10, 4), (8, 9)), wind=0.35, phase=i * 0.4 + 0.2, hem=-6, ears=-0.25, tuck=2)
        )
    # 22–24 gelandet
    for q in (12, 7, 3):
        out.append(pose(bob=q * 0.7, lean=4, legs=((-6, 0), (6, 0)), wind=0.2, squash=q, phase=q / 12, ears=-0.1))
    # 25–26 Wand
    for i in range(2):
        out.append(pose(lean=-5, legs=((12, 9), (4, 2)), wind=0.15, phase=0.3 + i * 0.4, hem=5, ears=0.2))
    # 27–28 Stoß
    for i in range(2):
        out.append(
            pose(lean=15, legs=((-26, 13), (-20, 17)), wind=1.0, phase=i * 0.5, hem=22, ears=1.0, tuck=4, turn=0.25)
        )
    # 29–34 schwimmen
    for i in range(6):
        t = i / 6 * 2 * np.pi
        out.append(
            pose(
                lean=9,
                legs=((-20 + 5 * np.sin(t), 12 + 7 * np.sin(t)), (-18 - 5 * np.sin(t), 12 - 7 * np.sin(t))),
                wind=0.75,
                phase=i / 6,
                hem=14,
                ears=0.7,
                tuck=4,
                turn=0.75,
            )
        )
    return out


CLIPS = {
    "idle": {"frames": "0-7", "speed": 7},
    "run": {"frames": "8-17", "speed": 17, "events": {3: "step", 8: "step"}},
    "jump": {"frames": "18-19", "speed": 8},
    "fall": {"frames": "20-21", "speed": 8},
    "land": {"frames": "22-24", "speed": 18, "once": True, "next": "idle"},
    "wall": {"frames": "25-26", "speed": 5},
    "dash": {"frames": "27-28", "speed": 12},
    "swim": {"frames": "29-34", "speed": 8},
}


def sheets():
    all_ = frames()
    return tuple(sheet([f[i] for f in all_], 9) for i in range(3))
