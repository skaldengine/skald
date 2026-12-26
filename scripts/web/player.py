import gzip, json, re, shutil, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import licences

PAGE = Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "cache/web/page")
OUT = Path(sys.argv[2] if len(sys.argv) > 2 else ROOT / "cache/web/player")
PROGRAM = "web_draw_bg.wasm"
NEEDS = ["start.js", "web_draw.js", PROGRAM, "wasi.js", "shaders.json", "home.js", "packs.js", "saves.js",
         "needs.js", "thumbs.js"]
WASI = "wasi_snapshot_preview1"
HEAD = """This page runs with Skald, a game engine: https://github.com/skaldengine/skald
Skald is under the Apache License 2.0. This file holds its text and the licences of everything the engine for browsers
contains. The game itself belongs to the people who made it, they say what you may do with it.

It is made with Rust, whose standard library is under the Apache License 2.0 as well: https://github.com/rust-lang/rust

"""
TEXTS = {
    "Skald": "LICENSE",
    "The C library, wasi-libc": "docs/licences/wasi-libc.txt",
    "meshoptimizer": "docs/licences/meshoptimizer.txt",
    "The filters for headphones": "docs/licences/sadie.txt",
    "Inter, the font": "crates/skald-editor/assets/Inter-OFL.txt",
}


def script(path):
    text = path.read_text("utf8")
    return re.sub(rf"""(from |import\()(["']){WASI}\2""", r"\1\2./wasi.js\2", text).encode("utf8")


def texts():
    own = (licences.section([name], (ROOT / f).read_text("utf8").strip()) for name, f in TEXTS.items())
    crates = licences.crates(ROOT / "tests/web/draw", "web-draw", "wasm32-unknown-unknown", locked=False)
    return (HEAD + crates + "".join(own)).encode("utf-8-sig")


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
    files["licences.txt"] = texts()
    for name, data in files.items():
        (OUT / name).write_bytes(data)
        print(f"{len(data):>9} {name}")
    listed = {"skald": version, "files": sorted(files)}
    (OUT / "player.json").write_text(json.dumps(listed, indent=1) + "\n", "utf8", newline="\n")
    print(f"{OUT}: {sum(map(len, files.values())) / 1e6:.1f} MB")


main()
