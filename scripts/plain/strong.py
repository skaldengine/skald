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
TRIES = 12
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

    def tries(job):
        made, to = ([], []), folder / "_".join(job)
        for n in range(TRIES):
            for root, results in zip((before, "."), made):
                try:
                    program = build(root, *job, to)
                except subprocess.CalledProcessError as e:
                    return job, 0, f"{e.stderr.decode()[:300]}"
                if program not in results:
                    results.append(program)
            if any(p in made[1] for p in made[0]):
                return job, n + 1, None
        return job, TRIES, f"{len(made[0])} results before, {len(made[1])} after, none the same"

    with ThreadPoolExecutor(os.cpu_count()) as pool:
        done = list(pool.map(tries, jobs))
    bad = [f"PROOF {job}: {why}" for job, _, why in done if why]
    again = [f"{job[0]} {job[2]} ({n})" for job, n, why in done if n > 1 and not why]
    print("\n".join(bad))
    print(f"PROOF {len(jobs)} entry points, {len(bad)} with other SPIR-V")
    print(f"PROOF {len(again)} were the same only after several tries: {', '.join(again)}")
    steady(before, folder, [job for job, n, _ in done if n > 1])
    return bad


def steady(root, folder, jobs):
    moves = 0
    for job in jobs:
        made = []
        for _ in range(TRIES):
            program = build(root, *job, folder / "steady")
            made += [program] if program not in made else []
        moves += len(made) > 1
    print(f"PROOF {moves} of these {len(jobs)} differ from themselves when the old source is compiled {TRIES} times")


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
