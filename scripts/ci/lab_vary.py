import hashlib, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
GAME, OUT, SKALD = HERE / "tests/lab", HERE / "out", str(HERE / "target/fast/skald")


def marks():
    names = sorted((GAME / "models").glob("climbing_*.skraw"))
    return {p.stem: hashlib.md5(p.read_bytes()).hexdigest()[:8] for p in names}


def play(job):
    bot, k, folder = job
    run = subprocess.run([SKALD, "--game", str(folder), "test", bot, "--jobs", "1"], cwd=HERE, timeout=900,
        env=os.environ | {"SKALD_HOME": str(HERE)}, capture_output=True, text=True, encoding="utf8", errors="replace")
    text = run.stdout + run.stderr
    (OUT / f"{bot}-{k}.txt").write_text(text, "utf8")
    told = [t.strip()[-420:] for t in text.splitlines() if re.search(r"OK  |FAILED  |ROUTE|probe|expected|DEEP", t)]
    print("PLAY", bot, k, *(told or [text[-300:]]), sep="\n   ", flush=True)


def swap(file, a, b):
    text = file.read_text("utf8")
    assert a in text, (file, a)
    file.write_text(text.replace(a, b, 1), "utf8")


def main():
    OUT.mkdir(exist_ok=True)
    print("CPU", next(t for t in Path("/proc/cpuinfo").read_text().splitlines() if "model name" in t))
    first = marks()
    plain = {"NUMBA_CPU_NAME": "x86-64-v3", "NUMBA_CPU_FEATURES": "", "OPENBLAS_CORETYPE": "Haswell",
             "NPY_DISABLE_CPU_FEATURES": "AVX512F AVX512CD AVX512_SKX AVX512_CLX AVX512_CNL AVX512_ICL AVX512_SPR"}
    keep = OUT / "rock"
    keep.mkdir()
    for p in (GAME / "models").glob("climbing_*.skraw"):
        (keep / p.name).write_bytes(p.read_bytes())
    for env in ({}, plain):
        args = ["python3", "scripts/ci/lab_make.py", "climbing_rock", "climbing_ground", "climbing_things", "--skald", SKALD, "--logs", str(OUT / f"logs{len(env)}")]
        r = subprocess.run(args, cwd=HERE, env=os.environ | env, capture_output=True, text=True)
        now = marks()
        print("MADE", len(env), r.returncode, "other than first:", [n for n in now if now[n] != first.get(n)], flush=True)
        if r.returncode:
            print(r.stdout[-500:], r.stderr[-500:])
    print("MARKS", first)
    for p in keep.glob("*"):
        (GAME / "models" / p.name).write_bytes(p.read_bytes())
    r = subprocess.run(["python3", "scripts/ci/lab_test.py", "sound", "pvp_last", "climbing", "--skald", SKALD, "--out", str(OUT / "bots.json")], cwd=HERE, capture_output=True, text=True)
    print(r.stdout[-1500:], r.stderr[-300:], flush=True)
    bots, jobs = GAME / "bots", [("sound", 0, GAME)]
    circle = 'fail("the circle never closed")'
    swap(bots / "pvp_last.luau", circle, 'local z = "" for k, v in seen do z ..= ` {k} {v}` end fail(`no circle, clock {g.s.clock} since {since}:{z}`)')
    swap(bots / "climbing.luau", "            fail(`{stage}", '            print("DEEP", hero.pos, hero.yaw, g[k], limb) fail(`{stage}')
    crack, use = (bots / "climbing.luau").read_text("utf8"), (bots / "pvp_last.luau").read_text("utf8")
    for k in range(8):
        a = crack.replace("walk(10.8, -3.0)", f"walk({10.8 + (k - 4) * 0.012:.3f}, -3.0)").replace("-- scene: climbing", "-- scene: climbing")
        (bots / f"zc{k}.luau").write_text(a, "utf8")
        (bots / f"zp{k}.luau").write_text(use.replace("beat % 45 == 0", f"beat % 45 == {k * 5}"), "utf8")
        jobs += [(f"zc{k}", k, GAME), (f"zp{k}", k, GAME)]
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(play, jobs))


main()
