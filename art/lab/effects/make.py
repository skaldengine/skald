import json, os, shutil, struct, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
sys.path[:0] = [os.path.join(ROOT, "art", "lab", "settings"), os.path.join(ROOT, "art")]
import woodgrain, skraw
from shapes import rotate, grid, smooth

TARGET = os.path.join(ROOT, "tests", "lab")
rng = np.random.default_rng(23)
woodgrain.OUTDOORS |= {"effects_ground", "effects_stab"}
MILL = np.array([-7.0, -13.0])


def river(x):
    return 1.5 + 4.5 * np.sin(x * 0.045 + 0.4)


def height(x, z):
    h = np.zeros_like(x)
    r = np.random.default_rng(4)
    for long, stark in ((60, 1.6), (23, 0.7), (9, 0.22), (3.7, 0.07), (1.3, 0.02)):
        for _ in range(5):
            w, ph = r.uniform(0, 2 * np.pi, 2)
            k = 2 * np.pi / long * r.uniform(0.8, 1.2)
            h += stark / 5**0.5 * np.sin((x * np.cos(w) + z * np.sin(w)) * k + ph)
    d = np.abs(z - river(x))
    shore = np.clip((d - 3.2) / 5.5, 0, 1)
    shore = shore * shore * (3 - 2 * shore)
    fern = np.clip((d - 14) / 60, 0, 1)
    h = -1.9 + shore * 2.7 + h * (0.15 + 0.85 * np.clip((d - 8) / 20, 0, 1)) + fern**1.5 * 13
    m = np.clip((np.hypot(x - MILL[0], z - MILL[1]) - 5) / 6, 0, 1)
    m = m * m * (3 - 2 * m)
    return h * m + 0.95 * (1 - m)


def land():
    n, step = 401, 0.5
    a = -(n // 2) * step
    x, z = np.meshgrid(a + np.arange(n) * step, a + np.arange(n) * step, indexing="ij")
    with open(os.path.join(TARGET, "effects.hgt.tmp"), "wb") as f:
        f.write(b"SKHF" + struct.pack("<Iff", n, a, step) + height(x, z).astype("<f4").tobytes())
    os.replace(os.path.join(TARGET, "effects.hgt.tmp"), os.path.join(TARGET, "effects.hgt"))
    e = np.concatenate([np.arange(-98, -34, 1.0), np.arange(-34, 34, 0.25), np.arange(34, 98.1, 1.0)])
    px, pz = np.meshgrid(e, e, indexing="ij")
    pos = np.stack([px, height(px, pz), pz], -1)
    t = grid(pos)[:, ::-1]
    pos = pos.reshape(-1, 3)
    c = np.tile(np.array([1, 0, 0, 0], float), (len(pos), 1))
    d = np.abs(pos[:, 2] - river(pos[:, 0]))
    c[:, 1] = np.clip(1.25 - (d - 3.6) / 3.2, 0, 1)
    m = np.hypot(pos[:, 0] - MILL[0], pos[:, 2] - MILL[1])
    c[:, 2] = np.clip(1.2 - (m - 3.2) / 3.5, 0, 1) * (1 - c[:, 1])
    part = skraw.Part("effects_ground", pos, smooth(pos, t), t, col=c)
    skraw.write(os.path.join(TARGET, "models", "effects_land.skraw"), [part])


def mill():
    new = {"scenery_snowcover": "effects_coal", "scenery_beam": "effects_beam"}
    target = os.path.join(TARGET, "models", "effects_mill.skraw")
    with open(os.path.join(TARGET, "models", "scenery_mill.skraw"), "rb") as f:
        mark = f.read(4)
        head = json.loads(f.read(struct.unpack("<I", f.read(4))[0]))
        head["materials"] = [new.get(m, m) for m in head["materials"]]
        b = json.dumps(head).encode()
        b += b" " * (-len(b) % 4)
        with open(target + ".tmp", "wb") as z:
            z.write(mark + struct.pack("<I", len(b)) + b)
            shutil.copyfileobj(f, z)
    os.replace(target + ".tmp", target)


def torch():
    stab = rotate([(0, 0), (0.022, 0), (0.026, 0.3), (0.024, 0.9), (0.03, 1.42), (0.0, 1.43)], 14)
    head = rotate([(0.03, 1.36), (0.058, 1.4), (0.066, 1.47), (0.06, 1.53), (0.068, 1.6), (0.05, 1.68), (0, 1.7)], 22)
    parts = []
    for textile, (p, n, t), rough in (("effects_stab", stab, 0.003), ("effects_coal", head, 0.012)):
        p = p + n * rng.normal(0, rough, (len(p), 1))
        parts.append(skraw.Part(textile, p, smooth(p, t), t, uv=p[:, [0, 1]]))
    skraw.write(os.path.join(TARGET, "models", "effects_torch.skraw"), parts)


def plants():
    lines = ["# Written by art/lab/effects/make.py\n"]

    def row(model, count, far, size, near, more=""):
        out = []
        while len(out) < count:
            x, z = rng.uniform(-far, far), rng.uniform(-far, far)
            d, m = abs(z - river(x)), np.hypot(x - MILL[0], z - MILL[1])
            if d < near or m < 5.4 or (abs(x - 5) < 3 and 6 < z < 30):
                continue
            s = rng.uniform(*size)
            out.append(f"{x:.2f} 0 {z:.2f} {rng.uniform(0, 360):.0f} 0 0 {s:.2f}")
        lines.append(f'[[place]]\nmodel = "{model}"\nground = true\n{more}rows = """\n' + "\n".join(out) + '\n"""\n')

    for i in range(4):
        row(f"quadruped_meadow{i}", 420, 26, (0.8, 1.5), 6.4)
    for i in range(2):
        row(f"story_pine{i}", 13, 70, (0.9, 1.7), 17)
    for i in range(3):
        row(f"story_rock{i}", 9, 34, (0.25, 0.8), 3.6)
    os.makedirs(os.path.join(TARGET, "scenes", "effects"), exist_ok=True)
    with open(os.path.join(TARGET, "scenes", "effects", "plants.toml"), "w", encoding="utf8", newline="\n") as f:
        f.write("".join(lines))


if __name__ == "__main__":
    for do in (land, mill, torch, plants):
        do()
        print(do.__name__, flush=True)
