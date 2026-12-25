import io
import os
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

BASE = sys.argv[1]
ENTRY = re.compile(r'\[shader\("(\w+)"\)\](?:\s*\[[^\]]*\])*\s*\w+\s+(\w+)\s*\(')
NAMES = {3, 4, 5, 6, 7, 8, 317, 330}
LUAU = "https://github.com/luau-lang/luau/releases/latest/download/luau-ubuntu.zip"


def old(folder, commit):
    raw = subprocess.run(["git", "archive", commit, "shaders", "crates"], check=True, capture_output=True).stdout
    tarfile.open(fileobj=io.BytesIO(raw)).extractall(folder, filter="data")


def build(root, name, stage, entry, to):
    options = os.environ["O"].replace("-I shaders", f"-I {root}/shaders").split()
    cmd = [os.environ["SC"], f"{root}/shaders/{name}", "-entry", entry, "-stage", stage, *options, "-o", str(to)]
    subprocess.run(cmd, check=True, capture_output=True)
    words = struct.unpack(f"<{to.stat().st_size // 4}I", to.read_bytes())
    out, at = [words[3]], 5
    while at < len(words):
        size, op = words[at] >> 16, words[at] & 0xFFFF
        if op not in NAMES:
            out.append(words[at : at + size])
        at += size
    return out


def shape(program):
    return sorted((i[0] & 0xFFFF, len(i)) for i in program[1:])


def why(job, before, middle, folder):
    name = "_".join(job)
    shutil.copytree(f"{before}/shaders", folder / name / "shaders")
    roots = {"old": before, "old elsewhere": folder / name, "without comments": middle, "new": "."}
    made = {n: build(root, *job, folder / f"{name}.why") for n, root in roots.items() if root}
    old, new = made["old"], made["new"]
    same = ", ".join(n for n in made if n != "old" and made[n] == old) or "none"
    kinds = "the same instructions" if shape(old) == shape(new) else "other instructions"
    at = next((i for i, (a, b) in enumerate(zip(old, new)) if a != b), min(len(old), len(new)))
    return f"{job}: like old: {same}. {kinds}, {len(old)} and {len(new)}, first at {at}: {old[at]} {new[at]}"


def shaders(before, middle, folder):
    jobs = []
    for p in sorted(Path("shaders").glob("*.slang")):
        jobs += [(p.name, *m) for m in ENTRY.findall(p.read_text("utf8"))]

    def same(job):
        to = folder / "_".join(job)
        try:
            pair = [build(root, *job, to.with_suffix(end)) for root, end in ((before, ".old"), (".", ".new"))]
        except subprocess.CalledProcessError as e:
            return f"{job}: {e.stderr.decode()[:300]}"
        return None if pair[0] == pair[1] else f"{job}: not the same SPIR-V"

    with ThreadPoolExecutor(os.cpu_count()) as pool:
        bad = [r for r in pool.map(same, jobs) if r]
    print("\n".join(bad))
    print("\n".join(f"PROOF {why(j, before, middle, folder)}" for j in jobs if f"{j}: not the same SPIR-V" in bad))
    print(f"PROOF {len(jobs)} entry points, {len(bad)} with other SPIR-V")
    return bad


def modules(before, folder):
    zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(LUAU).read())).extractall(folder)
    tool = folder / "luau-compile"
    tool.chmod(0o755)

    def text(p):
        return subprocess.run([tool, "--text", "-O1", "-g0", p], check=True, capture_output=True).stdout

    names = sorted(Path("crates/skald-core/lua").rglob("*.luau"))
    bad = [str(p) for p in names if text(p) != text(Path(before) / p)]
    print(f"PROOF {len(names)} Luau modules, {len(bad)} with other bytecode: {' '.join(bad)}")


with tempfile.TemporaryDirectory() as t:
    subprocess.run(["git", "fetch", "-q", "--depth", "1", "origin", BASE], check=True)
    old(f"{t}/before", BASE)
    middle = None
    if subprocess.run(["git", "cat-file", "-e", "HEAD~2^{commit}"], capture_output=True).returncode == 0:
        middle = f"{t}/middle"
        old(middle, "HEAD~2")
    modules(f"{t}/before", Path(t))
    sys.exit(bool(shaders(f"{t}/before", middle, Path(t))))
