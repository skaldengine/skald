"""Translates the shaders of a 2D scene for a browser: python scripts/web/wgsl.py FOLDER
Writes FILE_ENTRY.wgsl for every entry point and all of them into shaders.json. Needs slangc, no graphics card."""

import json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ENTRY = re.compile(r'\[shader\("(\w+)"\)\](?:\s*\[[^\]]*\])*\s*\w+\s+(\w+)\s*\(')
FILES = "flat_light flat_glow flat_paint flat_pool flat_spark flat_air flat_post ui post_display".split()
OPTIONS = """-target wgsl -DWEB -O2 -matrix-layout-column-major
-warnings-disable 39001,41012,39029,30856,41017""".split()
LOOSE = re.compile(r"@interpolate\(\w+\)(?!\s*@location)")
HEAD = "diagnostic(off, derivative_uniformity);\n"


def compiler():
    own = ROOT / "tools/slang/bin/slangc"
    found = [os.environ.get("SKALD_SLANGC"), own.with_suffix(".exe"), own]
    if path := next((str(p) for p in found if p and Path(p).is_file()), None):
        return path
    sys.exit("slangc is missing. Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux)")


def translate(slangc, to, name, stage, entry):
    file = ROOT / f"shaders/{name}.slang"
    call = [slangc, file, "-entry", entry, "-stage", stage, *OPTIONS, "-I", ROOT / "shaders"]
    made = subprocess.run(call, capture_output=True, text=True, encoding="utf8", errors="replace")
    if made.returncode or not made.stdout:
        return f"{name}.slang [{entry}]\n{made.stdout[:300]}{made.stderr[:3000]}"
    text = made.stdout if "derivative_uniformity" in made.stdout else HEAD + made.stdout
    text = LOOSE.sub("", re.sub(rf"\bfn {entry}\(", "fn main(", text))
    (to / f"{name}_{entry}.wgsl").write_text(text, "utf8", newline="\n")


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    to, slangc = Path(sys.argv[1]), compiler()
    to.mkdir(parents=True, exist_ok=True)
    text = {n: (ROOT / f"shaders/{n}.slang").read_text("utf8") for n in FILES}
    jobs = [(n, stage, entry) for n in FILES for stage, entry in ENTRY.findall(text[n])]
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        wrong = [w for w in pool.map(lambda job: translate(slangc, to, *job), jobs) if w]
    print("\n\n".join(wrong))
    done = [(f.stem, f.read_text("utf8")) for f in sorted(to.glob("*.wgsl"))]
    (to / "shaders.json").write_text(json.dumps(done), "utf8")
    print(f"{len(jobs) - len(wrong)} of {len(jobs)} entry points are translated")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main()
