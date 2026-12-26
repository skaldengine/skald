import gzip, json, re, shutil, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "cache/web/page")
OUT = Path(sys.argv[2] if len(sys.argv) > 2 else ROOT / "cache/web/player")
PROGRAM = "web_draw_bg.wasm"
NEEDS = ["start.js", "web_draw.js", PROGRAM, "wasi.js", "shaders.json", "home.js", "packs.js", "saves.js",
         "needs.js"]
WASI = "wasi_snapshot_preview1"


def script(path):
    text = path.read_text("utf8")
    return re.sub(rf"""(from |import\()(["']){WASI}\2""", r"\1\2./wasi.js\2", text).encode("utf8")


def main():
    missing = [n for n in NEEDS if not (PAGE / n).is_file()]
    if missing:
        sys.exit(f"{PAGE} has no {', '.join(missing)}. Run tests/web/draw.sh and scripts/web/wgsl.py first.")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["workspace"]["package"]["version"]
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    files = {f.name: script(f) for f in sorted(PAGE.glob("*.js"))}
    for name, to in ((PROGRAM, "program.bin"), ("shaders.json", "shaders.bin")):
        files[to] = gzip.compress((PAGE / name).read_bytes(), 9, mtime=0)
    for name, data in files.items():
        (OUT / name).write_bytes(data)
        print(f"{len(data):>9} {name}")
    listed = {"skald": version, "files": sorted(files)}
    (OUT / "player.json").write_text(json.dumps(listed, indent=1) + "\n", "utf8", newline="\n")
    print(f"{OUT}: {sum(map(len, files.values())) / 1e6:.1f} MB")


main()
