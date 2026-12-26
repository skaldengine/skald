import argparse, json, os, re, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from forgive import red, verdict

SLOWEST_FIRST = ("skald", "netz", "skald_land", "skald_props", "skald_tones", "skald_matter", "skald_asset")
TIMED = re.compile(r"^test (.+?)(?: - should panic)? \.\.\. \w+.* <([\d.]+)s>$", re.M)
MOST = 10


def programs(cargo):
    build = subprocess.run([*cargo, "--no-run", "--message-format=json-render-diagnostics"], stdout=subprocess.PIPE)
    if build.returncode:
        sys.exit(build.returncode)
    found = []
    for line in build.stdout.decode("utf8").splitlines():
        note = json.loads(line) if line.startswith("{") else {}
        if note.get("reason") != "compiler-artifact" or not note["profile"]["test"] or not note["executable"]:
            continue
        home, target = Path(note["manifest_path"]).parent, note["target"]
        kind = target["kind"][0]
        which = f"--{kind} {target['name']}" if kind in ("bin", "test", "example", "bench") else "--lib"
        found.append((target["name"], home, f"-p {home.name} {which}", note["executable"]))
    order = {name: i for i, name in enumerate(SLOWEST_FIRST)}
    return sorted(found, key=lambda p: order.get(p[0], len(order)))


def main():
    sys.stdout.reconfigure(encoding="utf8")
    ask = argparse.ArgumentParser(description="Runs the test programs of cargo test, several at the same time")
    ask.add_argument("--at-once", type=int, default=os.cpu_count(), help="how many programs")
    ask.add_argument("--threads", type=int, default=os.cpu_count(), help="how many tests at once in each program")
    ask.add_argument("--only", nargs="+", metavar="CRATE", help="only the programs of these crates")
    ask.epilog = "The cargo test command follows after --"
    split = sys.argv.index("--")
    args, cargo = ask.parse_args(sys.argv[1:split]), sys.argv[split + 1 :]
    talk, slow, bad, failed = threading.Lock(), [], [], []
    env = os.environ | {"RUSTC_BOOTSTRAP": "1", "RUST_TEST_THREADS": str(args.threads)}

    def run(program):
        name, home, which, exe = program
        start = time.monotonic()
        call = [exe, "-Zunstable-options", "--report-time"]
        done = subprocess.run(
            call,
            cwd=home,
            env=env | {"CARGO_MANIFEST_DIR": str(home)},
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
        text = done.stdout.decode("utf8", "replace")
        with talk:
            print(f"     Running {which} ({time.monotonic() - start:.1f} s)\n{text}")
            slow.extend((float(seconds), which, test) for test, seconds in TIMED.findall(text))
            if done.returncode:
                bad.append(which)
                failed.extend(red(which, done.returncode, text))
                print(f"error: test failed, to rerun pass `{which}`\n")
            sys.stdout.flush()

    with ThreadPoolExecutor(args.at_once) as pool:
        list(pool.map(run, [p for p in programs(cargo) if not args.only or p[1].name in args.only]))
    for seconds, which, test in sorted(slow, reverse=True)[:MOST]:
        print(f"SLOW {seconds:.1f} s `{which} {test}`")
    sys.stdout.flush()
    docs = 0 if args.only else subprocess.run([*cargo, "--doc"]).returncode
    print(verdict(failed, docs))
    sys.exit(1 if bad or docs else 0)


main()
