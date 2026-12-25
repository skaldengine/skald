import io
import os
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import games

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


def shaders(before, folder):
    jobs = []
    for p in sorted(Path("shaders").glob("*.slang")):
        jobs += [(p.name, *m) for m in ENTRY.findall(p.read_text("utf8"))]

    def same(job):
        to = f"{folder}/{'_'.join(job)}"
        try:
            pair = [build(root, *job, Path(to + end)) for root, end in ((before, ".old"), (".", ".new"))]
        except subprocess.CalledProcessError as e:
            return f"{job}: {e.stderr.decode()[:300]}"
        return None if pair[0] == pair[1] else f"{job}: not the same SPIR-V"

    with ThreadPoolExecutor(os.cpu_count()) as pool:
        bad = [r for r in pool.map(same, jobs) if r]
    print("\n".join(bad))
    print(f"PROOF {len(jobs)} entry points, {len(bad)} with other SPIR-V")
    return bad


def modules(before, folder):
    zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(LUAU).read())).extractall(folder)
    tool = folder / "luau-compile"
    tool.chmod(0o755)

    def text(p):
        return subprocess.run([tool, "--text", "-O1", "-g0", p], check=True, capture_output=True).stdout

    names = sorted(Path("crates/skald-core/lua").rglob("*.luau"))
    bad = [p for p in names if text(p) != text(Path(before) / p)]
    more = []
    for p in bad:
        words = folder / "words.luau"
        words.write_text(games.convert(p.name, (Path(before) / p).read_text("utf8")), "utf8")
        more += [str(p)] if text(p) != text(words) else []
    print(f"PROOF {len(names)} Luau modules, {len(bad)} with other bytecode because of the words in games.toml")
    print(f"PROOF {len(more)} of them differ by more than that: {' '.join(more)}")


with tempfile.TemporaryDirectory() as t:
    subprocess.run(["git", "fetch", "-q", "--depth", "1", "origin", BASE], check=True)
    old(f"{t}/before", BASE)
    modules(f"{t}/before", Path(t))
    sys.exit(bool(shaders(f"{t}/before", Path(t))))
