"""Does every shader still compile to the same SPIR-V as in another commit? Needs slangc, no graphics card.
python scripts/compare_shaders.py [COMMIT] [--only TEXT]   Without a commit: where this branch left origin/main.
python scripts/compare_shaders.py --write FOLDER          Only writes the versions with a shader of a game built in
and lists them, for scripts/check_shaders.sh. Ends with 1 when an entry point differs."""

import argparse, collections, io, os, re, struct, subprocess, sys, tarfile, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ENTRY = re.compile(r'\[shader\("(\w+)"\)\](?:\s*\[[^\]]*\])*\s*\w+\s+(\w+)\s*\(')
OPTIONS = """-target spirv -profile spirv_1_6 -O2 -matrix-layout-column-major -fvk-use-scalar-layout
-fvk-use-entrypoint-name -default-image-format-unknown -warnings-disable 39001,41012,39029,30856,41017""".split()
NAMES = {3, 4, 5, 6, 7, 8, 317, 330}
GAME = """#include "noise.slang"
#include "own_api.slang"
#include "own_pool.slang"
namespace own { namespace s_sample {
struct Values { float3 rim; float size; Image cracks; };
Values load_values(Frame* f, uint at) {
    Values v;
    float4 r = f->own[at];
    v.rim = r.xyz;
    r = f->own[at + 1];
    v.size = r.x;
    r = f->own[at + 2];
    v.cracks.color_id = int(r.x);
    v.cracks.normal_id = int(r.y);
    v.cracks.orm_id = int(r.z);
    return v;
}
float map(float3 at) { return vnoise(at); }
void surface(inout Surface s, Point p, Values v) { s.glow = v.rim * map(p.world); }
float3 move(Point p, Values v) { return p.normal * map(p.world * v.size); }
bool hole(Point p, Values v) { return map(p.local) > v.size; }
void water(inout Water w, Point p, Values v) { w.glow = v.rim * map(p.world); }
} }
"""
CASE = "{ switch (nr) { case 1: %s own::s_sample::%s(%s own::s_sample::load_values(f, at)); break; } %s }\n"
HEAD = "Frame* f, uint nr, uint at"
for name in ("surface", "ground", "thing", "land", "decal"):
    GAME += f"void own_{name}_of({HEAD}, inout own::Surface s, own::Point p) " + CASE % ("", "surface", "s, p,", "")
GAME += f"void own_water_of({HEAD}, inout own::Water w, own::Point p) " + CASE % ("", "water", "w, p,", "")
GAME += f"float3 own_move_of({HEAD}, own::Point p) " + CASE % ("return", "move", "p,", "return 0;")
GAME += f"bool own_hole_of({HEAD}, own::Point p) " + CASE % ("return", "hole", "p,", "return false;")
GAME += "bool own_plain(uint nr) { return false; }\n"
OWN = """[shader("compute")] [numthreads(64, 1, 1)]
void resolve_own(uint3 g: SV_GroupID, uint t: SV_GroupIndex) { RICH = false; STUCK = false; own_pixel(g, t); }
[shader("compute")] [numthreads(64, 1, 1)]
void resolve_own_large(uint3 g: SV_GroupID, uint t: SV_GroupIndex) { RICH = true; STUCK = true; own_pixel(g, t); }
"""
STUCK = """[shader("compute")] [numthreads(64, 1, 1)]
void resolve_own_bare(uint3 g: SV_GroupID, uint t: SV_GroupIndex) { BARE = true; own_pixel(g, t); }
"""
BEND = """[shader("compute")] [numthreads(64, 1, 1)]
void own_bend(uint3 g: SV_GroupID, uint t: SV_GroupIndex) { bend(g, t); }
"""
LAND = """[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land_own(uint3 id: SV_DispatchThreadID) { STUCK = false; SNOWY = false; land_pixel(id); }
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land_own_stuck(uint3 id: SV_DispatchThreadID) { STUCK = true; SNOWY = false; land_pixel(id); }
[shader("compute")] [numthreads(8, 8, 1)]
void resolve_land_own_snow(uint3 id: SV_DispatchThreadID) { STUCK = false; SNOWY = true; land_pixel(id); }
"""
TWINS = [
    ("geometry", "ms mesh, ms_cut mesh, fs_cut fragment", ""),
    ("geometry", "resolve_own compute, resolve_own_large compute", OWN),
    ("land", "resolve_land_own compute, resolve_land_own_stuck compute, resolve_land_own_snow compute", LAND),
    ("own_bend", "own_bend compute", BEND),
    ("rt", "lighting compute", ""),
    ("water", "shade_water compute", ""),
]
STICKERS = [
    ("geometry", "resolve_own compute, resolve_own_large compute, resolve_own_bare compute", OWN + STUCK),
    ("land", "resolve_land_own compute, resolve_land_own_stuck compute, resolve_land_own_snow compute", LAND),
    ("rt", "lighting compute", ""),
    ("rt_mirror", "lighting_mirror compute", ""),
    ("cache_update", "cache_update compute", ""),
    ("glass", "find compute, shade_glass compute", ""),
    ("water", "shade_water compute", ""),
]
PAINTS = [
    ("geometry", "resolve_own compute, resolve_own_large compute, resolve_own_bare compute", OWN + STUCK),
    ("rt", "lighting compute", ""),
    ("glass", "shade_glass compute", ""),
]


def compiler():
    own = ROOT / "tools/slang/bin/slangc"
    found = [os.environ.get("SKALD_SLANGC"), own.with_suffix(".exe"), own]
    if path := next((str(p) for p in found if p and Path(p).is_file()), None):
        return path
    sys.exit("slangc is missing. Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux)")


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True).stdout


def twins(made):
    jobs = {}
    (made / "own_game.slang").write_text(GAME, "utf8")
    kinds = [("a shader", TWINS, ""), ("a sticker", STICKERS, "#define OWN_DECALS\n")]
    kinds.append(("a painter", PAINTS, "#define OWN_PAINTS\n"))
    for what, all_, more_head in kinds:
        for of, entries, more in all_:
            head = more_head + "#define OWN_MOVES\n#define OWN\n" + "#define OWN_WATER\n" * (of == "water")
            file = made / f"{of}_with_{what[2:]}.slang"
            file.write_text(f'{head}#include "{of}.slang"\n#include "own_game.slang"\n{more}', "utf8")
            for entry, stage in (e.split() for e in entries.split(", ")):
                jobs[f"{of} {entry} with {what} of a game"] = (file, stage, entry)
    return jobs


def prepare(folder):
    jobs = {}
    for p in sorted((folder / "shaders").glob("*.slang")):
        for stage, entry in ENTRY.findall(p.read_text("utf8")):
            jobs[f"{p.stem} {entry}"] = (p, stage, entry)
    (folder / "made").mkdir()
    return jobs | twins(folder / "made")


def build(slangc, folder, name, job):
    file, stage, entry = job
    out = folder / f"{name.replace(' ', '_')}.spv"
    call = [slangc, file, "-entry", entry, "-stage", stage, *OPTIONS, "-I", folder / "shaders", "-I", folder / "made"]
    r = subprocess.run([*call, "-o", out], capture_output=True, text=True, encoding="utf8", errors="replace")
    if r.returncode:
        at = r.stderr.find("error")
        return r.stderr[max(at, 0) :][:600]
    raw = out.read_bytes()
    words, code, at = struct.unpack(f"<{len(raw) // 4}I", raw), [], 5
    while at < len(words):
        size, op = words[at] >> 16, words[at] & 0xFFFF
        if op not in NAMES:
            code.append(words[at : at + size])
        at += size
    return code


def verdict(old, new):
    for when, code in (("before", old), ("now", new)):
        if isinstance(code, str):
            return f"does not compile {when}: {code}"
    if old == new:
        return None
    kinds = [collections.Counter((c[0] & 0xFFFF, len(c)) for c in code) for code in (old, new)]
    moved = "instructions of the same kinds, in another order or with other operands"
    what = moved if kinds[0] == kinds[1] else "other instructions"
    return f"{what}, {len(old)} before, {len(new)} now"


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("commit", nargs="?", help="compare with this commit")
    ask.add_argument("--write", type=Path, help="write the versions with a shader of a game there and list them")
    ask.add_argument("--only", default="", help="only entry points whose file and name contain this text")
    ask.add_argument("--jobs", type=int, default=os.cpu_count(), help="how many compile at the same time")
    args = ask.parse_args()
    if args.write:
        lines = {" ".join((file.name, entry, stage)) for file, stage, entry in twins(args.write).values()}
        return print("\n".join(sorted(lines)))
    slangc = compiler()
    commit = args.commit or git("merge-base", "origin/main", "HEAD").decode().strip()
    with tempfile.TemporaryDirectory() as t, ThreadPoolExecutor(args.jobs) as pool:
        sides = [Path(t) / "before", Path(t) / "now"]
        for side in sides:
            (side / "shaders").mkdir(parents=True)
        tarfile.open(fileobj=io.BytesIO(git("archive", commit, "shaders"))).extractall(sides[0], filter="data")
        for p in (ROOT / "shaders").glob("*.slang"):
            (sides[1] / "shaders" / p.name).write_bytes(p.read_bytes())
        jobs = [prepare(side) for side in sides]
        both = [n for n in jobs[0] if n in jobs[1] and args.only in n]
        runs = {n: [pool.submit(build, slangc, s, n, j[n]) for s, j in zip(sides, jobs)] for n in both}
        found = {n: verdict(*(r.result() for r in pair)) for n, pair in runs.items()}
    bad = {n: why for n, why in found.items() if why}
    for name, why in bad.items():
        print(f"DIFFERENT {name}: {why}")
    for what, a, b in (("GONE", *jobs), ("NEW", *jobs[::-1])):
        print("".join(f"{what} {n}\n" for n in a if n not in b and args.only in n), end="")
    print(f"{len(both)} entry points compared with {commit[:9]}, {len(bad)} compile to something else")
    sys.exit(bool(bad) or not both)


if __name__ == "__main__":
    main()
