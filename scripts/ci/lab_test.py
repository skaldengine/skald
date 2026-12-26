import argparse, itertools, json, math, os, re, struct, subprocess, sys, time, tomllib, zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
BOX = [0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 5, 7, 1, 7, 3]
SET = re.compile(r'\b(?:set|[a-z_]*texture|[a-z_]*set) = "([^"]+)"')


def picture(path):
    def part(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    rows = b"".join(b"\0" + b"\x80\x80\xff" * 8 for _ in range(8))
    head = struct.pack(">IIBBBBB", 8, 8, 8, 2, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b"")
    )


def cross(a, b):
    c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    return [v / math.hypot(*c) for v in c]


def corners(d):
    if d.get("points"):
        return d["points"], []
    points = [[d[side][k] for k, side in enumerate(s)] for s in itertools.product(("min", "max"), repeat=3)]
    joints, at, bones = [], [], d.get("bones", [])
    for _, parent, pos, _, _ in bones:
        above = at[parent] if parent >= 0 else (0, 0, 0)
        at.append(tuple(a + p for a, p in zip(above, pos)))
    for i, (*_, girth) in enumerate(bones):
        kids = [b[2] for b in bones if b[1] == i]
        axis = max(kids, key=lambda p: math.hypot(*p), default=(0, 1, 0))
        axis = axis if math.hypot(*axis) > 1e-6 else (0, 1, 0)
        side = cross(axis, (1, 0, 0) if abs(axis[0]) < 0.5 * math.hypot(*axis) else (0, 0, 1))
        up = cross(axis, side)
        for k in range(36 if girth else 0):
            c, s = girth * math.cos(k * math.tau / 36), girth * math.sin(k * math.tau / 36)
            point = [p + c * a + s * b for p, a, b in zip(at[i], side, up)]
            points.append([min(max(p, a), b) for p, a, b in zip(point, d["min"], d["max"])])
            joints.append(i)
    return points, joints


def model(path, d):
    points, joints = corners(d)
    bones = [{"name": b[0], "parent": b[1], "pos": b[2], "rot": b[3]} for b in d.get("bones", [])]
    faces = BOX * math.ceil(len(d["materials"]) / 12) + list(range(8, 8 + len(joints)))
    if d.get("points"):
        faces = [i % len(points) for i in range(math.ceil(len(points) / 3) * 3)]
    more = [i % len(d["materials"]) for i in range(len(faces) // 3)]
    head = {"verts": len(points), "tris": len(more), "materials": d["materials"], "bones": bones}
    text = json.dumps(head | {"skinned": bool(bones), "tangents": False}).encode()
    text += b" " * (-len(text) % 4)
    data = b"SKRW" + struct.pack("<I", len(text)) + text
    data += b"".join(struct.pack("<3f", *p) for p in points)
    data += struct.pack("<3f", 0, 1, 0) * len(points) + bytes(8 * len(points)) + b"\xff\0\x80\0" * len(points)
    if bones:
        data += bytes(32) + b"".join(bytes([j, 0, 0, 0]) for j in joints)
        data += b"\x80\x7f\0\0" * 8 + b"\xff\0\0\0" * len(joints)
    path.write_bytes(data + struct.pack(f"<{len(faces)}I", *faces) + struct.pack(f"<{len(more)}I", *more))


def fill(game):
    (game / "models").mkdir(exist_ok=True)
    (game / "textures").mkdir(exist_ok=True)
    known = json.loads((HERE / "lab_stand_ins.json").read_text("utf8"))
    listed = game / "models/stand_ins.txt"
    before = set(listed.read_text("utf8").split()) if listed.exists() else set()
    new = {n: d for n, d in known.items() if n in before or not (game / f"models/{n}.skraw").exists()}
    for name, d in new.items():
        model(game / f"models/{name}.skraw", d)
    listed.write_text("\n".join(new), "utf8")
    texts = [p.read_text("utf8") for k in ("**/*.toml", "**/*.slang") for p in game.glob(k)]
    sets = {n for t in texts for n in SET.findall(t)}
    for name in sets:
        for kind in ("base", "norm", "orm", "height"):
            if not (path := game / f"textures/{name}_{kind}.png").exists():
                picture(path)
    return new


def shapes(node, found):
    if isinstance(node, dict):
        form = node.get("collider", {})
        form = form.get("shape") if isinstance(form, dict) else None
        form = "mesh" if node.get("breaks") else form
        if form in ("mesh", "hull"):
            names = node.get("models", []) if isinstance(node.get("models"), list) else []
            found |= {(m, form) for m in [node.get("model"), *names] if isinstance(m, str)}
        node = list(node.values())
    if isinstance(node, list):
        for value in node:
            shapes(value, found)


def lone(game, names):
    for name in names:
        for folder in ("characters", "moves", "anims"):
            (game / f"{folder}/{name}.toml").unlink(missing_ok=True)


def plain(game, names):
    for name in names:
        figure, anims = (game / f"{folder}/{name}.toml" for folder in ("characters", "anims"))
        figure.write_text(re.sub(r"(?m)^moves = .*\n", "", figure.read_text("utf8")), "utf8")
        text = re.sub(r"(?m)^(from|to) = .*\n", "", anims.read_text("utf8"))
        text = re.sub(r"(?m)^motion = .*$", 'base = "stand"\nkey = [{ t = 0 }, { t = 0.6 }]', text)
        anims.write_text(text, "utf8")


def files_of(game, scene):
    return [game / f"scenes/{scene}.toml", *(game / f"scenes/{scene}").glob("**/*.toml")]


def who(game, scene, gone):
    files = [f for f in (*files_of(game, scene), game / f"scripts/{scene}.luau") if f.exists()]
    text = "".join(f.read_text("utf8") for f in files)
    return [n for n in gone if re.search(rf'character = "{n}"', text)]


def wrong(game, scene, stand_ins):
    files = files_of(game, scene)
    text = "".join(f.read_text("utf8") for f in files if f.exists())
    files += [f for f in (game / "prefabs").glob("*.toml") if f'"{f.stem}"' in text]
    found = set()
    for file in files:
        if file.exists():
            shapes(tomllib.loads(file.read_text("utf8")), found)
    return sorted(m for m, form in found if m in stand_ins and not (form == "hull" and stand_ins[m].get("points")))


def scene_of(bot):
    head = "\n".join(bot.read_text("utf8").splitlines()[:8])
    return re.search(r"--\s*scene\s*:\s*(\w+)", head)[1]


def play(skald, root, game, bot, limit):
    start = time.time()
    try:
        run = subprocess.run(
            [skald, "--game", str(game), "test", bot, "--jobs", "1"],
            cwd=root, env=os.environ | {"SKALD_HOME": str(root)}, timeout=limit,
            capture_output=True, text=True, encoding="utf8", errors="replace",
        )  # fmt: skip
        code, text = run.returncode, run.stdout + run.stderr
    except subprocess.TimeoutExpired:
        code, text = 1, f"not finished after {limit} s"
    lines = [t.strip() for t in text.splitlines() if t.strip() and "Recording:" not in t]
    lines = [t for t in lines if "ui.toml: the font" not in t]
    told = [t for t in lines if t.startswith(("OK ", "FAILED "))] or lines[-6:]
    return {"ok": code == 0, "text": " ".join(told)[-700:], "seconds": round(time.time() - start)}


def report(result, known):
    kinds = {"passed": [], "failed": [], "known": [], "left out": []}
    for name, r in result.items():
        kind = "left out" if "left_out" in r else "passed" if r["ok"] else "known" if name in known else "failed"
        kinds[kind].append(name)
    print(", ".join(f"{len(names)} {kind}" for kind, names in kinds.items()))
    for name in kinds["left out"]:
        print(f"  left out {name}: {result[name]['left_out']}")
    for name in kinds["known"]:
        print(f"  known    {name}: {known[name]}")
    for name in sorted(set(kinds["passed"]) & set(known)):
        print(f"  {name} passes again. Take it out of [known] in scripts/ci/lab.toml")
    for name in kinds["failed"]:
        print(f"  FAILED   {name}, scene {result[name]['scene']}: {result[name]['text']}")
    return bool(kinds["failed"])


def main():
    ask = argparse.ArgumentParser(description="Lets the bots of the laboratory play without a picture")
    ask.add_argument("bots", nargs="*")
    ask.add_argument("--skald", required=True, type=lambda p: str(Path(p).resolve()))
    ask.add_argument("--root", type=Path, default=HERE.parents[1], help="the engine this program belongs to")
    ask.add_argument("--out", type=Path, required=True)
    ask.add_argument("--jobs", type=int, default=os.cpu_count())
    ask.add_argument("--limit", type=int, default=600, help="seconds for each bot")
    args = ask.parse_args()
    if not os.environ.get("CI"):
        sys.exit("This takes files out of tests/lab and puts stand-ins into it. Set CI=1 in a copy you can throw away")
    root = args.root.resolve()
    game = root / "tests/lab"
    plan = tomllib.loads((HERE / "lab.toml").read_text("utf8"))
    known, figures = plan["known"], plan["characters"]
    gone, boxes = figures["without"], plan["shapes"]["box"]
    stand_ins = fill(game)
    lone(game, gone)
    plain(game, figures["computed"])
    (game / "budget.toml").unlink(missing_ok=True)
    result, ready = {}, []
    for file in sorted((game / "bots").glob("*.luau")):
        name, scene = file.stem, scene_of(file)
        if args.bots and name not in args.bots:
            continue
        why = None
        if names := who(game, scene, gone):
            why = f"{', '.join(names)} moves with recordings that only exist as a download"
        if not why and (need := [m for m in wrong(game, scene, stand_ins) if m not in boxes]):
            why = f"needs the real shape of {', '.join(need)}"
        if why:
            result[name] = {"scene": scene, "left_out": why}
        else:
            ready.append((name, scene))
    first = play(args.skald, root, game, "nobody", 1500)
    print(f"{len(stand_ins)} stand-ins, all models prepared after {first['seconds']} s", flush=True)
    with ThreadPoolExecutor(args.jobs) as pool:
        jobs = {n: (s, pool.submit(play, args.skald, root, game, n, args.limit)) for n, s in ready}
        for name, (scene, job) in jobs.items():
            result[name] = {"scene": scene, **job.result()}
            print(f"{name:20} {result[name]['seconds']:4} s  {result[name]['text']}", flush=True)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(result, indent=1, sort_keys=True), "utf8")
    sys.exit(report(result, known))


if __name__ == "__main__":
    main()
