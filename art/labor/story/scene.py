"""Schreibt games/labor/scenes/story.toml: das Lager am Pass. Bäume und Steine werden gestreut, der Rest steht in
scene_head.toml.
python art/labor/story/scene.py"""
import math, random, struct, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import szenen

HERE = Path(__file__).resolve().parents[3] / "games/labor"
raw = (HERE / "story.hgt").read_bytes()
N, LOW, STEP = struct.unpack("<iff", raw[4:16])
def high(x, z):
    i, j = int((x - LOW) / STEP), int((z - LOW) / STEP)
    return struct.unpack_from("<f", raw, 16 + 4 * (i * N + j))[0]

random.seed(11)
out = [(Path(__file__).parent / "scene_head.toml").read_text(encoding="utf-8")]
FREE = [(3, 36, 8.6), (-9, 42, 3.2), (-6.4, 39.5, 3.4), (5, 44, 3.2), (3, 24, 5.0),
        (-7.6, 41, 3), (2, 12, 9), (-2, 48, 4)]
taken = []
def near(x, z, r): return any(math.dist((x, z), q[:2]) < q[2] + r for q in FREE + taken)
def put(model, x, z, yaw, scale, more=""):
    out.append(f'[[entity]]\nmodel = "{model}"\npos = [{x:.2f}, 0, {z:.2f}]\nrot = [{yaw}, 0, 0]\n'
               f'scale = {scale:.2f}\nground = true\n{more}')

out.append("# ---------------- Trees and rocks, scattered by art/labor/story/scene.py")
n = 0
while n < 74:
    a, r = random.uniform(0, math.tau), 11 + 34 * random.random() ** 0.8
    x, z = 3 + math.cos(a) * r, 34 + math.sin(a) * r
    if near(x, z, 0.9) or random.random() < 0.35 and z < 30: continue
    s = random.uniform(0.8, 1.25)
    taken.append((x, z, 1.3))
    solid = f'collider = {{ shape = "cylinder", size = [{0.26 * s:.2f}, 1.5], offset = [0, 1.4, 0] }}\n'
    put(f"story_pine{random.randrange(4)}", x, z, random.randrange(360), s,
        "wind = true\nsnow = 0.75\n" + (solid if r < 24 else ""))
    n += 1
n = 0
while n < 26:
    a, r = random.uniform(0, math.tau), random.uniform(8.8, 26)
    x, z = 3 + math.cos(a) * r, 35 + math.sin(a) * r
    if near(x, z, 0.4): continue
    taken.append((x, z, 0.8))
    put(f"story_rock{random.randrange(3)}", x, z, random.randrange(360), random.uniform(0.35, 1.1),
        'snow = 0.8\ncollider = { shape = "mesh" }\n')
    n += 1
for i in range(150):
    a, r = random.uniform(0, math.tau), 3.4 + 12 * random.random()
    x, z = 3 + math.cos(a) * r, 36 + math.sin(a) * r
    put("story_grass0", x, z, random.randrange(360), random.uniform(0.7, 1.3),
        "wind = true\nrt = false\nfar = 45\nsnow = 0.3\n")
szenen.schreibe(str(HERE), "story", "\n".join(out))
print(len(out) - 1, "Dinge")
