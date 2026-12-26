import os, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path[:0] = [os.path.join(ROOT, "art", "lab", "settings"), os.path.join(ROOT, "art")]
import woodgrain, skraw
from shapes import rotate, grid, smooth, tip, cuboid, together

TARGET = os.path.join(ROOT, "tests", "lab", "models")
rng = np.random.default_rng(5)
woodgrain.OUTDOORS |= {"effects_tar", "effects_field", "effects_concrete", "effects_batten", "effects_steel"}


def part(textile, t):
    return skraw.Part(textile, *t, uv=t[0][:, [0, 1]])


def emit(name, *parts):
    skraw.write(os.path.join(TARGET, f"effects_{name}.skraw"), list(parts))


def area(x0, x1, z0, z1, step, height):
    x, z = np.meshgrid(np.arange(x0, x1 + 1e-6, step), np.arange(z0, z1 + 1e-6, step), indexing="ij")
    p = np.stack([x, height(x, z), z], -1)
    t = grid(p)[:, ::-1]
    p = p.reshape(-1, 3)
    return p, smooth(p, t), t


def square():
    waves = lambda x, z: 0.012 * np.sin(x * 0.31 + z * 0.2) + 0.008 * np.sin(z * 0.9 - x * 0.13)
    rand = lambda z: np.clip((np.abs(z - 5) - 10.5) / 2, 0, 1)
    field = lambda x, z: waves(x, z) - 0.03 + 0.05 * np.sin(x * 1.7) * np.sin(z * 2.1) * rand(z) + 0.12 * rand(z)
    tar = lambda x, z: waves(x, z)
    emit(
        "square",
        part("effects_tar", area(-60, 60, -6, 7, 0.5, tar)),
        part("effects_field", area(-60, 60, 7, 60, 0.5, field)),
        part("effects_field", area(-60, 60, -60, -6, 0.5, field)),
    )


def targets():
    q = lambda m, h, f=0.012, w=0.0: cuboid(m, h, f, rng, w)
    foot = [q((s * 0.75, 0.05, 0), (0.12, 0.05, 0.34)) for s in (-1, 1)]
    stone = [q((0, 0.45, 0), (1.0, 0.45, 0.16), 0.02, 0.012), q((0.1, 1.31, 0.01), (0.9, 0.4, 0.15), 0.02, 0.02)]
    emit("target_stone", part("effects_concrete", together(stone)))
    battens = [q((0, 0.17 + i * 0.262, 0), (1.0, 0.125, 0.03), 0.006, 0.006) for i in range(6)]
    spars = [q((s * 0.8, 0.85, -0.06), (0.05, 0.85, 0.03), 0.006, 0.004) for s in (-1, 1)]
    emit("target_wood", part("effects_batten", together(battens + spars)))
    slab = [q((0, 0.92, 0), (0.95, 0.78, 0.012), 0.004)] + [
        q((s * 0.75, 0.5, -0.12), (0.04, 0.5, 0.04), 0.005) for s in (-1, 1)
    ]
    emit("target_steel", part("effects_steel", together(slab + foot)))
    frame = [q((s * 0.95, 0.9, 0), (0.05, 0.9, 0.05)) for s in (-1, 1)] + [
        q((0, y, 0), (0.9, 0.05, 0.05)) for y in (0.12, 1.75)
    ]
    disc = q((0, 0.93, 0), (0.9, 0.77, 0.006), 0.002)
    emit("target_glass", part("effects_batten", together(frame)), part("effects_disc", disc))
    sacks = []
    for row in range(5):
        for k in range(4):
            x = (k - 1.5) * 0.5 + (row % 2) * 0.22
            p, n, t = rotate([(0.0, -0.3), (0.12, -0.28), (0.17, -0.12), (0.18, 0.1), (0.13, 0.27), (0.0, 0.3)], 18)
            p = p * [1, 0.95, 1]
            p, n, t = tip((p, n, t), rng.uniform(-6, 6), 0, 90, (0, 0, 0))
            p = p * [1, 0.62, 1.25] + [x, 0.11 + row * 0.2, rng.uniform(-0.03, 0.03)]
            p = p + n * rng.normal(0, 0.004, (len(p), 1))
            sacks.append((p, smooth(p, t), t))
    emit("target_earth", part("effects_sack", together(sacks)))


def wagon():
    k = [
        cuboid((0, 0.52, 0), (0.86, 0.22, 2.05), 0.07),
        cuboid((0, 0.86, 0.25), (0.70, 0.22, 1.05), 0.12),
        cuboid((0, 0.40, -2.0), (0.80, 0.14, 0.12), 0.04),
        cuboid((0, 0.40, 2.0), (0.80, 0.14, 0.12), 0.04),
    ]
    wheels = []
    for x in (-0.80, 0.80):
        for z in (-1.3, 1.3):
            half = [(0, 0.11), (0.2, 0.11), (0.3, 0.11), (0.33, 0.08)]
            profile = [(r, -y) for r, y in half] + half[::-1]
            wheels.append(tip(rotate(profile, 40), 0, 0, 90, (x, 0.33, z)))
    emit("wagon", part("effects_lacquer", together(k)), part("effects_tyre", together(wheels)))


if __name__ == "__main__":
    for do in (square, targets, wagon):
        do()
        print(do.__name__, flush=True)
