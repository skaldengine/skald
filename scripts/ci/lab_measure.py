import argparse, json, struct
from pathlib import Path

import numpy as np

OUT = Path(__file__).resolve().parent / "lab_stand_ins.json"


def short(values):
    return [round(float(v), 4) for v in values]


def way(count):
    k = np.arange(count) + 0.5
    up, turn = 1 - 2 * k / count, np.pi * (1 + 5**0.5) * k
    flat = np.sqrt(1 - up * up)
    round_about = np.stack([flat * np.cos(turn), up, flat * np.sin(turn)], 1)
    return np.concatenate([np.eye(3), -np.eye(3), round_about])


def thick(bones, pos, joints, weights):
    at = []
    for b in bones:
        at.append(np.array(b["pos"]) + (at[b["parent"]] if b["parent"] >= 0 else 0))
    most = weights.argmax(1)
    row = np.arange(len(pos))
    bone, sure = joints[row, most], weights[row, most] > 150
    out = []
    for i in range(len(bones)):
        kids = [at[c] - at[i] for c in range(len(bones)) if bones[c]["parent"] == i]
        axis = max(kids, key=np.linalg.norm, default=np.array([0.0, 1, 0]))
        size = np.linalg.norm(axis)
        axis = axis / size if size > 1e-6 else np.array([0.0, 1, 0])
        d = pos[(bone == i) & sure] - at[i]
        far = np.sort(np.linalg.norm(d - np.outer(d @ axis, axis), axis=1))
        out.append(round(float(far[len(far) * 6 // 10]), 4) if len(far) > 30 else 0)
    return out


def measure(path, hull):
    with path.open("rb") as f:
        assert f.read(4) == b"SKRW"
        size = struct.unpack("<I", f.read(4))[0]
        head = json.loads(f.read(size))
    n, start = head["verts"], 8 + size
    pos = np.array(np.memmap(path, "<f4", "r", start, (n, 3)))
    d = {"min": short(pos.min(0)), "max": short(pos.max(0)), "materials": head["materials"]}
    if hull:
        best = sorted({int((pos @ w).argmax()) for w in way(60)})
        d["points"] = [short(pos[i]) for i in best]
    if head.get("bones"):
        start += n * (12 + 12 + 8 + 4)
        skin = np.array(np.memmap(path, "u1", "r", start, (2, n, 4)))
        girth = thick(head["bones"], pos, skin[0], skin[1])
        both = zip(head["bones"], girth)
        d["bones"] = [[b["name"], b["parent"], short(b["pos"]), short(b["rot"]), g] for b, g in both]
    return d


def main():
    ask = argparse.ArgumentParser(description="Measures models that a server cannot make, for lab_test.py")
    ask.add_argument("folder", type=Path, help="with the real models/*.skraw")
    ask.add_argument("names", nargs="+")
    ask.add_argument("--hull", nargs="*", default=[], help="those whose colliders are a hull")
    args = ask.parse_args()
    known = json.loads(OUT.read_text("utf8")) if OUT.exists() else {}
    known |= {n: measure(args.folder / f"{n}.skraw", n in args.hull) for n in args.names}
    lines = [f"{json.dumps(n)}: {json.dumps(d, separators=(',', ':'))}" for n, d in sorted(known.items())]
    OUT.write_text("{\n" + ",\n".join(lines) + "\n}\n", "utf8")
    print(f"{len(known)} models, {OUT.stat().st_size // 1024} kB")


if __name__ == "__main__":
    main()
