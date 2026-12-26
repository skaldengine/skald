import hashlib, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
GAME, OUT, SKALD = HERE / "tests/lab", HERE / "out", str(HERE / "target/fast/skald")


def marks():
    names = sorted((GAME / "models").glob("climbing_*.skraw"))
    return {p.stem: hashlib.md5(p.read_bytes()).hexdigest()[:8] for p in names}


def play(job):
    bot, folder = job
    run = subprocess.run([SKALD, "--game", str(folder), "test", bot, "--jobs", "1"], cwd=HERE, timeout=900,
        env=os.environ | {"SKALD_HOME": str(HERE), "SKALD_SQ": "1"}, capture_output=True, text=True, encoding="utf8", errors="replace")
    text = run.stdout + run.stderr
    (OUT / f"{ROUND}-{bot}.txt").write_text(text, "utf8")
    told = [t.strip()[-300:] for t in text.splitlines() if re.search(r"OK  |FAILED  ", t)]
    print("PLAY", ROUND, bot, *(told or [text[-300:]]), flush=True)


def main():
    global ROUND
    OUT.mkdir(exist_ok=True)
    print("CPU", next(t for t in Path("/proc/cpuinfo").read_text().splitlines() if "model name" in t))
    all = hashlib.md5(repr(marks()).encode()).hexdigest()
    print("MARKS", all, flush=True)
    r = subprocess.run(["python3", "scripts/ci/lab_test.py", "sound", "pvp_last", "climbing", "--skald", SKALD, "--out", str(OUT / "bots.json")], cwd=HERE, capture_output=True, text=True)
    print(r.stdout[-1800:], r.stderr[-300:], flush=True)
    bots = GAME / "bots"
    crack = (bots / "climbing.luau").read_text("utf8")
    crack = crack.replace("if bad[k] > 3 and not EACH then", 'if k == "deep" and g[k] > 0.015 and m() == "squeeze" then print(`TOO {string.format("%.3f", g[k])} {limb} {hero.pos} {hero.yaw}`) end if false then')
    crack = crack.replace('if not squeezed then oops("the hero walked through the crack without squeezing") end', 'pass(`squeezed {squeezed}, deep {worst.deep} {where.deep}`)')
    crack = crack.replace('part("crack", v3(11, 2.6, -5.6), function()', 'part("crack", v3(11, 2.6, -5.6), function() worst.deep = 0')
    names = []
    for k in range(20):
        text = crack.replace("walk(10.8, -3.0)", f"walk({10.8 + (k - 10) * 0.018:.3f}, -3.0)")
        (bots / f"zc{k:02}.luau").write_text(text, "utf8")
        names.append(f"zc{k:02}")
    for ROUND in ("pinned", "plain"):
        if ROUND == "plain":
            text = (HERE / "scripts/ci/lab_make.py").read_text("utf8").replace("os.environ.update(SAME, ", "os.environ.update(")
            (HERE / "scripts/ci/lab_make_plain.py").write_text(text, "utf8")
            r = subprocess.run(["python3", "scripts/ci/lab_make_plain.py", "climbing_rock", "climbing_ground", "climbing_things", "--skald", SKALD, "--logs", str(OUT / "logs")], cwd=HERE, capture_output=True, text=True)
            print("PLAIN", r.returncode, r.stdout[-300:], hashlib.md5(repr(marks()).encode()).hexdigest(), flush=True)
        with ThreadPoolExecutor(4) as pool:
            list(pool.map(play, [(n, GAME) for n in names]))
    for p in (GAME / "models").glob("climbing_rock*"):
        pass


main()
