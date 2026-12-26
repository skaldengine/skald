import argparse, json, os, shutil, subprocess, sys, tempfile, time, tomllib
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SAME = {
    "NUMBA_CPU_NAME": "x86-64-v3",
    "NUMBA_CPU_FEATURES": "",
    "NPY_DISABLE_CPU_FEATURES": "X86_V4 AVX512F AVX512CD AVX512_SKX AVX512_CLX AVX512_CNL AVX512_ICL AVX512_SPR",
    "OPENBLAS_CORETYPE": "Haswell",
}


def made(since):
    places = [ROOT / "tests/lab", ROOT / "cache/art", ROOT / "cache/store"]
    return sum(f.stat().st_size for p in places if p.exists() for f in p.rglob("*") if f.stat().st_mtime > since)


def basics(skald):
    with tempfile.TemporaryDirectory() as folder:
        game = Path(folder) / "basics"
        make = [skald, "new", "basics", "--kind", "thirdperson"]
        subprocess.run(make, cwd=folder, check=True, stdout=subprocess.DEVNULL)
        for kind in ("models/*.skraw", "textures/*.png", "*.hgt"):
            for file in game.glob(kind):
                to = ROOT / "tests/lab" / file.relative_to(game)
                to.parent.mkdir(exist_ok=True)
                if not to.exists():
                    shutil.copy(file, to)


def one(name, command, skald, logs, limit):
    start = time.time()
    words = command.split()
    own = os.environ | {"NUMBA_CACHE_DIR": str(logs / "numba" / name)}
    words = words if words[0] == skald else [sys.executable, *words]
    with (logs / f"{name}.log").open("wb") as out:
        try:
            run = subprocess.run(words, cwd=ROOT, env=own, stdout=out, stderr=subprocess.STDOUT, timeout=limit)
            code = run.returncode
        except subprocess.TimeoutExpired:
            code = "too slow"
    return {"code": code, "seconds": round(time.time() - start)}


def main():
    ask = argparse.ArgumentParser(description="Makes the models of the laboratory with the scripts named in lab.toml")
    ask.add_argument("names", nargs="*", help="only these")
    ask.add_argument("--skald", required=True, type=lambda p: str(Path(p).resolve()))
    ask.add_argument("--jobs", type=int, default=os.cpu_count())
    ask.add_argument("--limit", type=int, default=600, help="seconds for each")
    ask.add_argument("--logs", type=Path, default=ROOT / "target/lab")
    args = ask.parse_args()
    args.logs.mkdir(parents=True, exist_ok=True)
    left = tomllib.loads((ROOT / "scripts/ci/lab.toml").read_text("utf8"))["make"]
    left = {n: d for n, d in left.items() if not args.names or n in args.names}
    os.environ.update(SAME, OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1")
    os.environ["PATH"] = f"{Path(args.skald).parent}{os.pathsep}{os.environ['PATH']}"
    (ROOT / "cache").mkdir(exist_ok=True)
    done, running, begin = {}, {}, time.time()
    basics(args.skald)
    with ThreadPoolExecutor(args.jobs) as pool:
        while left or running:
            ready = [n for n, d in left.items() if not (set(d.get("after", [])) & (set(left) | set(running.values())))]
            for name in ready[: args.jobs - len(running)]:
                command = left.pop(name)["run"].replace("SKALD", args.skald)
                running[pool.submit(one, name, command, args.skald, args.logs, args.limit)] = name
            for job in wait(running, return_when=FIRST_COMPLETED).done:
                name = running.pop(job)
                done[name] = job.result()
                print(f"{name:20} {done[name]['code']!s:>8} {done[name]['seconds']:5} s", flush=True)
    (args.logs / "made.json").write_text(json.dumps(done, indent=1), "utf8")
    print(f"{made(begin) / 1e6:.0f} MB in {time.time() - begin:.0f} s")


if __name__ == "__main__":
    main()
