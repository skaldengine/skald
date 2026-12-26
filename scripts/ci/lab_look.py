import json, os, re, struct, subprocess, sys, zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(HERE / "scripts/ci"))
import lab_test

GAME, OUT, SKALD = HERE / "tests/lab", HERE / "out", str(HERE / "target/fast/skald")
COLORS = [("meadow|grass|moss|leaves", (74, 110, 52)), ("asphalt|road", (58, 58, 62)), ("gravel|path|earth|dirt|mud|sand", (146, 124, 96)), ("", (128, 126, 120))]
VIEWS = [
    ("crossing_high", "vehicle_traffic", (0, 0), (-17, 7, 15)),
    ("crossing_low", "vehicle_traffic", (0, 0), (-10, 1.7, 7)),
    ("lane_east", "vehicle_traffic", (320, 45), (13, 4, 15)),
    ("lane_south", "vehicle_traffic", (60, 640), (15, 4, -12)),
    ("village_lane", "terrain", (-273, 262), (13, 4, 10)),
    ("trail", "terrain", (-222, -50), (11, 4, 10)),
]
CUTS = [
    ("vehicle_land", "-24,-3.4", "24,3.4"), ("vehicle_land", "2.4,-24", "-2.8,24"), ("vehicle_land", "0,-9", "0,9"),
    ("vehicle_land", "300,42", "340,42"), ("vehicle_land", "316,38", "345,66"), ("vehicle_land", "80,626", "40,654"),
    ("terrain", "-262,262", "-300,257"), ("terrain", "-232,-50", "-200,-66"),
]


def flat(path, color):
    part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\0" + bytes(color) * 8 for _ in range(8))
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", 8, 8, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b""))


def run(*args, old="", limit=900, **more):
    env = os.environ | {"SKALD_HOME": str(HERE)} | ({old: "1"} if old else {}) | more
    try:
        r = subprocess.run([SKALD, "--game", str(GAME), *args], cwd=HERE, env=env, timeout=limit, capture_output=True, text=True, encoding="utf8", errors="replace")
    except subprocess.TimeoutExpired:
        return 1, "too slow"
    return r.returncode, r.stdout + r.stderr


def height(land, x, z):
    code, text = run("land", "--land", land, "at", "--", str(x), str(z))
    found = re.search(r'"height":\s*(-?[\d.]+)', text)
    if not found:
        print("NO HEIGHT", land, x, z, text[-600:], flush=True)
        return 40.0
    return float(found[1])


def shot(job):
    name, scene, at, off, y, old = job
    x, z = at
    cam = f"{x + off[0]},{y[1]},{z + off[2]}"
    out = OUT / f"{name}_{'before' if old else 'after'}.png"
    args = ["shot", "--scene", scene, f"--cam={cam}", f"--target={x},{y[0]},{z}", "--fov", "55", "--size", "1120x630", "--quality", "low", "--frames", "6", "--eval", "store.still = true store.quiet = true", "-o", str(out)]
    code, text = run(*args, old="OLD_MEET" if old else "", limit=700, SKALD_AS="hd620")
    print("SHOT", out.name, code, cam, "" if code == 0 else text[-500:], flush=True)


def main():
    OUT.mkdir(exist_ok=True)
    before = {p.name for p in (GAME / "textures").glob("*.png")} if (GAME / "textures").exists() else set()
    lab_test.fill(GAME)
    for old in ("OLD_ECHO", "") if sys.argv[1] == "sound" else ():
        code, text = run("test", "sound", "--jobs", "1", old=old)
        (OUT / f"sound_{'before' if old else 'after'}.txt").write_text(text, "utf8")
        lines = [t for t in text.splitlines() if re.search(r"probe|expected|OK|FAILED|heard", t)]
        print("SOUND", old or "now", code, *lines, sep="\n  ", flush=True)
    if sys.argv[1] == "sound":
        return
    for p in (GAME / "textures").glob("*.png"):
        if p.name in before:
            continue
        kind = p.stem.rsplit("_", 1)[1]
        color = next(c for w, c in COLORS if re.search(w, p.stem))
        flat(p, {"base": color, "orm": (255, 215, 0), "norm": (128, 128, 255), "height": (128, 128, 128)}[kind])
    for land, a, b in CUTS:
        for old in ("OLD_MEET", ""):
            code, text = run("land", "--land", land, f"section", "--", a, b, old=old)
            try:
                rows = json.loads(text[text.index("{"):])["rows"]
                print("CUT", land, a, b, old or "now", " ".join(f"{r[0]:.0f}:{r[1]:.2f}" for r in rows), flush=True)
            except Exception as e:
                print("CUT", land, a, b, old, e, text[-400:], flush=True)
    jobs = []
    for name, scene, at, off in VIEWS:
        land = "vehicle_land" if scene == "vehicle_traffic" else "terrain"
        y, own = height(land, *at), height(land, at[0] + off[0], at[1] + off[2])
        jobs += [(name, scene, at, off, (y, max(y + off[1], own + 1.5)), old) for old in (True, False)]
    with ThreadPoolExecutor(2) as pool:
        list(pool.map(shot, jobs))


main()
