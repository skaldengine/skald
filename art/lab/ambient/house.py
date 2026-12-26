import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, "..", ".."), os.path.join(HERE, "..", "settings")]
import quiet
import numpy as np
import skraw
from shapes import cuboid, together

TARGET = os.path.join(HERE, "..", "..", "..", "tests", "lab", "models")
LONG, DEEP, HIGH, THICK = 6.4, 5.2, 2.7, 0.1
DOOR, DOOR_H = 1.15, 2.1
WINDOW = [1.3, 0.95, 2.05]


def part(textile, body, rng, moss=0.0):
    p, n, t = together(body)
    f = np.zeros((len(p), 4))
    f[:, 0] = 0.75 + 0.25 * np.clip(p[:, 1] / 0.8, 0, 1)
    k = rng.random(len(body)).repeat([len(q[0]) for q in body])
    f[:, 2] = k
    f[:, 3] = moss * np.clip(1 - p[:, 1] / 0.5, 0, 1)
    return skraw.Part(textile, p, n, t, col=f)


def planks(rng, a, b, firm, axis, bottom, upper):
    out, s = [], a
    while s < b - 1e-6:
        w = min(rng.uniform(0.2, 0.32), b - s)
        if b - s - w < 0.12:
            w = b - s
        d = THICK * rng.uniform(0.92, 1.0)
        m = [0, (bottom + upper) / 2, 0]
        h = [0, (upper - bottom) / 2, 0]
        m[axis], m[2 - axis] = s + w / 2, firm
        h[axis], h[2 - axis] = w / 2 + 0.02, d / 2
        out.append(cuboid(m, h, 0.008, rng, 0.004))
        s += w
    return out


def mit_window(rng, half, firm, axis):
    b, bottom, upper = WINDOW
    out = planks(rng, -half, -b / 2, firm, axis, 0, HIGH) + planks(rng, b / 2, half, firm, axis, 0, HIGH)
    return out + planks(rng, -b / 2, b / 2, firm, axis, 0, bottom) + planks(rng, -b / 2, b / 2, firm, axis, upper, HIGH)


def frame(rng, firm, axis, cross):
    b, bottom, upper = WINDOW
    m, h = (bottom + upper) / 2, (upper - bottom) / 2

    def wood(a, y, ha, hy, d):
        p, q = [0, y, 0], [0, hy, 0]
        p[axis], p[2 - axis], q[axis], q[2 - axis] = a, firm, ha, d
        return cuboid(p, q, 0.008, rng, 0.003)

    out = [wood(s * b / 2, m, 0.05, h + 0.05, 0.08) for s in (-1, 1)]
    out += [wood(0, bottom, b / 2 + 0.12, 0.05, 0.11), wood(0, upper, b / 2 + 0.05, 0.05, 0.08)]
    if cross:
        out += [wood(0, m, 0.02, h, 0.03), wood(0, m, b / 2, 0.02, 0.03)]
    return out


def house(name="ambient_house", wood="ambient_plank", parlour=False):
    rng = np.random.default_rng(5)
    x, z = LONG / 2, DEEP / 2
    smooth = lambda h, f, a: planks(rng, -h, h, f, a, 0, HIGH)
    side = (lambda h, f, a: mit_window(rng, h, f, a)) if parlour else smooth
    wall = side(x, -z, 0) + side(x, z, 0) + side(z, x, 2)
    wall += planks(rng, -z, -DOOR / 2, -x, 2, 0, HIGH) + planks(rng, DOOR / 2, z, -x, 2, 0, HIGH)
    wall += planks(rng, -DOOR / 2, DOOR / 2, -x, 2, DOOR_H, HIGH)
    for s in (-1, 1):
        for k in range(12):
            y = HIGH + k * 0.17
            half = z * (1 - k / 12) + 0.15
            wall.append(cuboid([s * x, y + 0.08, 0], [THICK / 2, 0.095, half], 0.006, rng, 0.003))
    beam = []
    for sx in (-1, 1):
        for sz in (-1, 1):
            beam.append(cuboid([sx * x, HIGH / 2, sz * z], [0.12, HIGH / 2 + 0.02, 0.12], 0.02, rng, 0.01))
    for sz in (-1, 1):
        beam.append(cuboid([0, HIGH, sz * z], [x + 0.35, 0.11, 0.11], 0.02, rng, 0.01))
    for bx in np.linspace(-x + 0.9, x - 0.9, 4):
        beam.append(cuboid([bx, HIGH + 0.05, 0], [0.09, 0.11, z + 0.1], 0.02, rng, 0.012))
    for sz in (-1, 1):
        beam.append(cuboid([-x, DOOR_H / 2, sz * (DOOR / 2 + 0.07)], [0.1, DOOR_H / 2, 0.08], 0.015, rng, 0.006))
    beam.append(cuboid([-x, DOOR_H + 0.07, 0], [0.11, 0.08, DOOR / 2 + 0.22], 0.015, rng, 0.008))
    if parlour:
        beam += frame(rng, -z, 0, True) + frame(rng, z, 0, True) + frame(rng, x, 2, False)
    roof, rows = [], 11
    high = 12 * 0.17 + 0.12
    length = np.hypot(z + 0.45, high)
    nick = np.arctan2(high, z + 0.45)
    for s in (-1, 1):
        for r in range(rows):
            a = -x - 0.4
            while a < x + 0.4:
                w = min(rng.uniform(0.3, 0.55), x + 0.4 - a)
                half = [w / 2 + 0.012, 0.022, length / rows / 2 + 0.06]
                p, n, t = cuboid([a + w / 2, 0, 0], half, 0.005, rng, 0.006)
                c, q = np.cos(nick + 0.06), np.sin(nick + 0.06)
                turn = np.array([[1, 0, 0], [0, c, -s * q], [0, s * q, c]])
                u = (r + 0.5) / rows
                place = np.array([0, HIGH + 0.12 + high * u, s * (z + 0.45) * (1 - u)])
                roof.append((p @ turn.T + place, n @ turn.T, t))
                a += w
    roof.append(cuboid([0, HIGH + high + 0.13, 0], [x + 0.45, 0.06, 0.14], 0.02, rng, 0.01))
    plank = [x, 0.035, DEEP / 40 - 0.003]
    floorboard = [cuboid([0, -0.03, -z + (k + 0.5) * DEEP / 20], plank, 0.004, rng, 0.002) for k in range(20)]
    plinth = [cuboid([0, -0.45, 0], [x + 0.14, 0.4, z + 0.14], 0.05)]
    plinth += [cuboid([-x - 0.45, -0.18 - 0.2, 0], [0.4, 0.22, 0.95], 0.03, rng, 0.01)]
    plinth += [cuboid([-x - 1.0, -0.36 - 0.2, 0], [0.4, 0.22, 1.1], 0.03, rng, 0.012)]
    b, bottom, upper = WINDOW
    glass = [cuboid([0, (bottom + upper) / 2, s * z], [b / 2, (upper - bottom) / 2, 0.004], 0.001) for s in (-1, 1)]
    skraw.write(
        os.path.join(TARGET, name + ".skraw"),
        [
            part(wood, wall, rng),
            part("ambient_beam", beam, rng),
            part("ambient_roof", roof, rng),
            part("ambient_floorboard", floorboard, rng),
            part("stone", plinth, rng, 0.8),
        ]
        + ([part("ambient_disc", glass, rng)] if parlour else []),
    )


def door():
    rng = np.random.default_rng(8)
    b = (DOOR - 0.02) / 4
    plank, across = [0.028, DOOR_H / 2 - 0.01, b / 2 + 0.004], [0.022, 0.07, DOOR / 2 - 0.06]
    leaf = [cuboid([0, DOOR_H / 2, (k + 0.5) * b], plank, 0.006, rng, 0.002) for k in range(4)]
    strip = [cuboid([-0.045, y, DOOR / 2], across, 0.008, rng, 0.002) for y in (0.35, 1.05, 1.75)]
    ring = [cuboid([-0.075, 1.02, DOOR - 0.12], [0.02, 0.06, 0.018], 0.008)]
    skraw.write(
        os.path.join(TARGET, "ambient_door.skraw"),
        [part("ambient_beam", leaf, rng), part("ambient_plank", strip, rng), part("ambient_iron", ring, rng)],
    )


def torch():
    rng = np.random.default_rng(3)
    stab = [cuboid([0, 0.16, 0], [0.018, 0.30, 0.018], 0.008, rng, 0.004)]
    thick = [0.036, 0.030, 0.024]
    head = [cuboid([0, 0.44 + 0.05 * k, 0], [d, 0.035, d], 0.01, rng, 0.006) for k, d in enumerate(thick)]
    skraw.write(
        os.path.join(TARGET, "ambient_torch.skraw"),
        [part("ambient_beam", stab, rng), part("ambient_iron", head, rng)],
    )


def fabric():
    rng = np.random.default_rng(4)
    skraw.write(
        os.path.join(TARGET, "ambient_fabric.skraw"),
        [part("ambient_red", [cuboid([0, 1.35, 0], [0.85, 0.85, 0.012], 0.01, rng, 0.01)], rng),
         part("ambient_beam", [cuboid([0, 2.22, 0], [0.95, 0.03, 0.03], 0.01, rng, 0.005)], rng)],
    )


if __name__ == "__main__":
    house()
    house("ambient_parlour", "ambient_lime", True)
    door()
    torch()
    fabric()
