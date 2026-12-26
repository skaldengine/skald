import sys
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1])]
import numpy as np  # noqa: E402
from store import STORE, head  # noqa: E402
from skraw import Part, write  # noqa: E402

SHORT = [f"grass_medium_01_{a}" for a in ("mid_a", "mid_b", "mid_c", "small_a", "small_b", "tall_a", "tall_b")]
SHORT += [f"grass_medium_01_{a}" for a in ("tall_c", "large_a", "tiny_a")]
HIGH = [f"grass_medium_02_{a}" for a in "abcde"]
HERB = ["weed_plant_02_a", "weed_plant_02_b", "weed_plant_02_c", "celandine_01_a", "celandine_01_b", "celandine_01_e"]
HERB += ["dandelion_01_d", "shrub_sorrel_01_a", "shrub_sorrel_01_d", "shrub_sorrel_01_e"]
PARTS = {}


def load(name):
    p = STORE / "models" / f"{name}.skraw"
    if not p.exists():
        sys.exit(f"{p} is missing. First run: python art/lab/store.py --scans")
    h, b = head(p), p.read_bytes()
    v, t, k = h["verts"], h["tris"], 8 + int.from_bytes(b[4:8], "little")
    out, form = [], [("<f4", v, 3), ("<f4", v, 3), ("<f4", v, 2), ("u1", v, 4), ("<u4", t, 3), ("<u4", t, 1)]
    for art, lines, columns in form:
        out.append(np.frombuffer(b, art, lines * columns, k).reshape(lines, columns))
        k += out[-1].nbytes
    pos, nrm, uv, col, tris, mat = out
    return pos, nrm, uv, col / 255.0, tris, mat[:, 0], h["materials"]


def patch(r, name, n, pick, radius, size):
    je = {}
    for _ in range(n):
        m = pick[r.integers(len(pick))]
        if m not in PARTS:
            PARTS[m] = load(m)
        pos, nrm, uv, col, tris, mat, names = PARTS[m]
        a = r.uniform(0, 2 * np.pi)
        q = radius * np.sqrt(r.random())
        w = r.uniform(0, 2 * np.pi)
        s = r.uniform(*size) * (1.12 - 0.35 * q / radius)
        c, d = np.cos(a), np.sin(a)
        turn = np.array([[c, 0, d], [0, 1, 0], [-d, 0, c]])
        place = pos @ turn.T * s + [q * np.cos(w), -0.012, q * np.sin(w)]
        colour = col.copy()
        colour[:, 2] = r.random()
        colour[:, 0] *= 0.55 + 0.45 * np.clip(place[:, 1] / 0.12, 0, 1)
        for j, textile in enumerate(names):
            je.setdefault(textile, []).append((place, nrm @ turn.T, tris[mat == j], uv, colour))
    parts = []
    for textile, pieces in je.items():
        down = np.cumsum([0] + [len(s[0]) for s in pieces])
        place, nrm, _, uv, colour = (np.vstack([s[i] for s in pieces]) for i in range(5))
        parts.append(Part(textile, place, nrm, np.vstack([s[2] + o for s, o in zip(pieces, down)]), uv, colour))
    write(str(STORE / "models" / f"{name}.skraw"), parts)


if __name__ == "__main__":
    r = np.random.default_rng(3)
    for i in range(3):
        patch(r, f"meadow{i}", 34, SHORT + SHORT + HIGH + HERB[:3], 0.62, (1.1, 1.9))
    for i in range(2):
        patch(r, f"high{i}", 30, HIGH + SHORT[5:8] + SHORT[:1], 0.55, (1.6, 2.7))
    for i in range(2):
        small = SHORT[3:5] + ["grass_medium_01_tiny_a", "grass_medium_01_tiny_b"]
        patch(r, f"herb{i}", 30, HERB + small, 0.55, (1.1, 2.0))
