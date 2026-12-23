"""Pixelheld: ein kleiner Wanderer mit Kapuze und langem Schal. Jede Haltung entsteht aus wenigen Zahlen."""

import numpy as np

from core import grid, image, normals, pick, ramp, rgb, rim, sheet

W, H = 32, 32
FOOT = (16, 31)
CLOAK = ramp("1a1836 2a2a5a 3f4a86 5f7bb0 9cc3dc")
SCARF = ramp("6b1230 b3253c e8573f ffa65a")
EDGE = "0b0a1c"


def inside(points, x, y):
    """Punkte innerhalb eines Vielecks"""
    on = np.zeros(x.shape, bool)
    j = len(points) - 1
    for i, (xi, yi) in enumerate(points):
        xj, yj = points[j]
        cross = (yi > y) != (yj > y)
        on ^= cross & (x < (xj - xi) * (y - yi) / ((yj - yi) or 1e-9) + xi)
        j = i
    return on


def line(out, p, q, wide, color):
    """Strich mit runden Enden"""
    x, y = grid(W, H)
    (ax, ay), (bx, by) = p, q
    dx, dy = bx - ax, by - ay
    t = np.clip(((x - ax) * dx + (y - ay) * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1)
    on = np.hypot(x - ax - dx * t, y - ay - dy * t) < wide
    out[on] = [*color, 1]


def pose(bob=0.0, lean=0.0, legs=((0, 0), (0, 0)), wind=0.0, phase=0.0, squash=0.0, hem=0.0, look=0.0, tuck=0.0):
    """lean: Neigung nach vorn in Punkten am Kopf. legs: Fuß neben seiner Ruhestelle, vorn und hinten.
    wind: wie waagerecht der Schal weht. squash: Stauchung. tuck: Beine angezogen"""
    x, y = grid(W, H)
    low = FOOT[1] - 4 + tuck * 0.5 + bob * 0.4
    tall = 10.5 - squash
    neck = low - tall + bob
    mx, hx = FOOT[0], FOOT[0] + lean
    out = np.zeros((H, W, 4))
    height = np.zeros((H, W))
    # Beine hinter dem Umhang
    for i, (fx, fy) in enumerate(legs):
        c = CLOAK[0] if i else CLOAK[1]
        hip = (mx - 1.8 + i * 3.4, low - 1)
        foot = (mx - 2.2 + i * 3.8 + fx, FOOT[1] - 0.8 - fy - tuck)
        line(out, hip, foot, 1.05, c)
        line(out, foot, (foot[0] + 1.0, foot[1]), 0.9, c)
    # Umhang: von den Schultern zum weiten Saum
    side = 4.7 + squash * 0.4
    body = [
        (hx - 3.0, neck),
        (hx + 3.0, neck),
        (mx + side - hem * 0.3, low + 0.6),
        (mx + 1.5, low + 1.4),
        (mx - 1.5, low + 0.5),
        (mx - side - hem, low + 1.2 - abs(hem) * 0.5),
    ]
    on = inside(body, x, y)
    t = (x - (mx + (hx - mx) * (low - y) / tall)) / side
    fold = np.sin((x - mx) * 1.5 + phase * 6.28 * 0.5) * 0.12 * np.clip((y - neck) / 6, 0, 1)
    out[on] = np.dstack([pick(CLOAK, 0.46 + t * 0.30 + fold - (y - neck) * 0.012), np.ones_like(x)])[on]
    height = np.where(on, 3 - (t * 2.2) ** 2, height)
    # Schal: weht nach hinten
    for k in range(15):
        s = k / 14
        ang = (1 - wind) * 1.25 + np.sin(phase * 6.28 - s * 4.2) * (0.35 + wind * 0.25)
        px = hx - 2.6 - np.cos(ang) * s * (9.5 + wind * 2)
        py = neck + 0.8 + np.sin(ang) * s * 9.5
        dot = np.hypot(x - px, (y - py) * 1.1) < 1.45 - s * 0.45
        out[dot] = [*pick(SCARF, 0.62 - s * 0.5 + 0.18 * np.sin(phase * 6.28 - s * 5)), 1]
        height = np.where(dot, 3.5, height)
    # Kapuze mit Zipfel
    cx, cy = hx + 0.3, neck - 3.4
    r = np.hypot((x - cx) / 4.9, (y - cy) / 4.5)
    tip = inside([(cx - 2.5, cy - 4.0), (cx - 4.7, cy + 0.5), (cx - 7.6 - wind, cy - 1.6 - wind)], x, y)
    on = (r < 1) | tip
    light = 0.62 - (y - cy) * 0.075 + (x - cx) * 0.02 - (r > 0.86) * 0.12
    out[on] = np.dstack([pick(CLOAK, light), np.ones_like(x)])[on]
    height = np.where(on, 5.5 * np.sqrt(np.clip(1 - r * r, 0.05, 1)), height)
    # Gesicht im Dunkeln, darin zwei Augen
    face = np.hypot((x - cx - 1.6) / 3.0, (y - cy - 0.7) / 2.9) < 1
    out[face] = [*rgb("0d0b1e"), 1]
    # Halstuch
    knot = (np.abs(y - neck - 0.3) < 1.3) & (np.abs(x - hx) < 3.7)
    out[knot] = np.dstack([pick(SCARF, 0.75 - (y - neck + 1) * 0.22 + (x - hx) * 0.03), np.ones_like(x)])[knot]
    height = np.where(knot, 4.2, height)
    glow = np.zeros((H, W, 4))
    ex, ey = int(cx + 1.0 + look), int(cy + 0.6)
    for dx in (0, 3):
        for dy in (0, 1):
            out[ey + dy, ex + dx] = [*rgb("fff3c0"), 1]
            glow[ey + dy, ex + dx] = [*rgb("ffd98a"), 1]
    out = rim(out, EDGE)
    return out, image(normals(height, 0.7), 1.0), glow


def run(n=8):
    out = []
    for i in range(n):
        p = i / n * 2 * np.pi
        legs = []
        for q in (p, p + np.pi):
            legs.append((np.cos(q) * 4.6, max(0, np.sin(q)) * 3.6))
        out.append(
            pose(bob=-abs(np.sin(p + 0.4)) * 1.5 + 0.4, lean=2.2, legs=legs, wind=0.85, phase=i / n * 2, hem=1.6)
        )
    return out


def all_poses():
    """Alle Bilder und die Bewegungen dazu"""
    f, clips = [], {}

    def put(name, frames, **more):
        first = len(f)
        f.extend(frames)
        clips[name] = {"frames": f"{first}-{len(f) - 1}" if len(frames) > 1 else f"{first}", **more}

    put("idle", [pose(bob=b, phase=i / 6, wind=0.12) for i, b in enumerate((0, 0, 0.6, 1, 1, 0.6))], speed=7)
    put("run", run(), speed=17)
    put("jump", [pose(lean=1, legs=((-1.5, 1), (1.5, 3)), wind=0.15, phase=0.3, tuck=1.5, hem=0.8, squash=-1.5)])
    put(
        "fall",
        [pose(lean=0.6, legs=((-1, 1), (2, 0)), wind=-0.55, phase=i / 2, hem=2, squash=-0.6) for i in (0, 1)],
        speed=8,
    )
    put(
        "land",
        [
            pose(squash=3.4, bob=0.5, legs=((-2, 0), (2, 0)), hem=1.4, phase=0.2),
            pose(squash=1.6, legs=((-1, 0), (1, 0)), hem=0.6, phase=0.35),
        ],
        speed=16,
        once=True,
        next="idle",
    )
    put(
        "dash",
        [pose(lean=4.2, legs=((-6, 3), (-3.5, 2)), wind=1.0, phase=i / 2, squash=1.8, hem=4) for i in (0, 1)],
        speed=16,
    )
    put("wall", [pose(lean=1.4, legs=((2.4, 1), (1.4, 5)), wind=-0.35, phase=i / 2, look=-3) for i in (0, 1)], speed=5)
    put("hurt", [pose(lean=-2.4, legs=((2, 1), (3, 2)), wind=0.4, phase=0.6, hem=-1.5)])
    return f, clips


def build():
    f, clips = all_poses()
    return [sheet([p[i] for p in f], 8) for i in range(3)], clips
