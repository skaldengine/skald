import argparse, json, os, re, struct, subprocess, sys, time, tomllib, zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
SET = re.compile(r'\b(?:set|[a-z_]*texture|[a-z_]*set) = "([^"]+)"')


def picture(path):
    def part(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    rows = b"".join(b"\0" + b"\x80\x80\xff" * 8 for _ in range(8))
    head = struct.pack(">IIBBBBB", 8, 8, 8, 2, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b"")
    )


def model(path, d):
    points = d.get("points") or [d["min"], d["max"], [d["max"][0], d["min"][1], d["max"][2]]]
    bones, joints = d.get("bones", []), d.get("joints")
    corners = len(points) // 3 * 3
    faces = d.get("faces") or list(range(corners))
    more = [i % len(d["materials"]) for i in range(len(faces) // 3)]
    head = {"verts": len(points), "tris": len(more), "materials": d["materials"], "bones": bones}
    text = json.dumps(head | {"skinned": bool(bones)}).encode()
    text += b" " * (-len(text) % 4)
    data = b"SKRW" + struct.pack("<I", len(text)) + text
    data += b"".join(struct.pack("<3f", *p) for p in points)
    data += struct.pack("<3f", 0, 1, 0) * len(points) + bytes(8 * len(points)) + b"\xff\0\x80\0" * len(points)
    if bones:
        data += b"".join(bytes([j, 0, 0, 0]) for j in joints) + b"\xff\0\0\0" * len(points)
    path.write_bytes(data + struct.pack(f"<{len(faces)}I", *faces) + struct.pack(f"<{len(more)}I", *more))


def fill(game):
    (game / "models").mkdir(exist_ok=True)
    (game / "textures").mkdir(exist_ok=True)
    known = json.loads((HERE / "lab_stand_ins.json").read_text("utf8"))
    new = {n: d for n, d in known.items() if not (game / f"models/{n}.skraw").exists()}
    for name, d in new.items():
        model(game / f"models/{name}.skraw", d)
    texts = [p.read_text("utf8") for k in ("materials.toml", "materials/*.toml", "**/*.slang") for p in game.glob(k)]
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
        if form in ("mesh", "hull"):
            names = node.get("models", []) if isinstance(node.get("models"), list) else []
            found |= {(m, form) for m in [node.get("model"), *names] if isinstance(m, str)}
        node = list(node.values())
    if isinstance(node, list):
        for value in node:
            shapes(value, found)


def wrong(game, scene, stand_ins):
    files = [game / f"scenes/{scene}.toml", *(game / f"scenes/{scene}").glob("**/*.toml")]
    text = "".join(f.read_text("utf8") for f in files if f.exists())
    files += [f for f in (game / "prefabs").glob("*.toml") if f'"{f.stem}"' in text]
    found = set()
    for file in files:
        if file.exists():
            shapes(tomllib.loads(file.read_text("utf8")), found)
    return sorted(m for m, form in found if m in stand_ins and not (form == "hull" and stand_ins[m].get("points")))


def scene_of(bot):
    head = "\n".join(bot.read_text("utf8").splitlines()[:8])
    return re.search(r"--\s*(?:scene|szene)\s*:\s*(\w+)", head)[1]


def play(skald, root, game, bot, limit):
    start = time.time()
    try:
        run = subprocess.run(
            [skald, "--game", str(game), "test", bot, "--jobs", "1"],
            cwd=root, capture_output=True, text=True, encoding="utf8", errors="replace", timeout=limit,
        )  # fmt: skip
        code, text = run.returncode, run.stdout + run.stderr
    except subprocess.TimeoutExpired:
        code, text = 1, f"not finished after {limit} s"
    lines = [t.strip() for t in text.splitlines() if t.strip() and "Recording:" not in t]
    told = [t for t in lines if t.startswith(("OK ", "FAILED "))] or lines[-6:]
    return {"ok": code == 0, "text": " ".join(told)[-700:], "seconds": round(time.time() - start)}


def main():
    ask = argparse.ArgumentParser(description="Lets the bots of the laboratory play without a picture")
    ask.add_argument("bots", nargs="*")
    ask.add_argument("--skald", required=True, type=lambda p: str(Path(p).resolve()))
    ask.add_argument("--root", type=Path, default=HERE.parents[1], help="the engine this program belongs to")
    ask.add_argument("--out", type=Path, required=True)
    ask.add_argument("--jobs", type=int, default=os.cpu_count())
    ask.add_argument("--limit", type=int, default=900)
    args = ask.parse_args()
    root = args.root.resolve()
    game = root / "tests/lab"
    stand_ins = fill(game)
    out = tomllib.loads((HERE / "lab.toml").read_text("utf8")).get("left_out", {})
    result, ready = {}, []
    for file in sorted((game / "bots").glob("*.luau")):
        name, scene = file.stem, scene_of(file)
        if args.bots and name not in args.bots:
            continue
        why = out.get(name) or out.get(scene)
        if not why and (need := wrong(game, scene, stand_ins)):
            why = f"needs the real shape of {', '.join(need)}"
        if why:
            result[name] = {"scene": scene, "left_out": why}
        else:
            ready.append((name, scene))
    first = play(args.skald, root, game, "nobody", 1500)
    print(f"Models are prepared after {first['seconds']} s: {first['text']}", flush=True)
    with ThreadPoolExecutor(args.jobs) as pool:
        jobs = {n: (s, pool.submit(play, args.skald, root, game, n, args.limit)) for n, s in ready}
        for name, (scene, job) in jobs.items():
            result[name] = {"scene": scene, **job.result()}
            print(f"{name:20} {result[name]['seconds']:4} s  {result[name]['text']}", flush=True)
    args.out.write_text(json.dumps(result, indent=1, sort_keys=True), "utf8")
    bad = [n for n, r in result.items() if r.get("ok") is False]
    missing = [n for n, r in result.items() if "left_out" in r]
    print(f"{len(result) - len(bad) - len(missing)} bots passed, {len(bad)} failed: {', '.join(bad) or '-'}")
    print(f"{len(missing)} are left out:", *(f"\n  {n}: {result[n]['left_out']}" for n in missing))
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
