import argparse, json, os, subprocess
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[2]
OLD = 1_577_836_800


def tracked():
    out = subprocess.run(["git", "ls-files", "-s", "-z"], cwd=ROOT, check=True, capture_output=True).stdout
    entries = (e.split("\t", 1) for e in out.decode("utf8").split("\0") if e)
    return {path: head.split()[1] for head, path in entries}


def folders(files):
    return {str(p) for f in files for p in PurePosixPath(f).parents}


def date(paths):
    for path in paths:
        if (ROOT / path).exists():
            os.utime(ROOT / path, (OLD, OLD))


def main():
    ask = argparse.ArgumentParser(description="Gives files the date Cargo has seen, unless their content changed")
    ask.add_argument("what", choices=("save", "restore"))
    ask.add_argument("--list", default="target/stamps.json", help="which content the kept target folder was built from")
    args = ask.parse_args()
    now, kept = tracked(), ROOT / args.list
    if args.what == "save":
        kept.parent.mkdir(parents=True, exist_ok=True)
        kept.write_text(json.dumps(now), "utf8")
        print(f"{len(now)} files noted")
        return
    if not kept.is_file():
        date(folders(now) | set(now))
        print("Nothing was kept, everything is compiled")
        return
    was = json.loads(kept.read_text("utf8"))
    moved = {f for f in was.keys() ^ now.keys()}
    changed = {f for f in now if was.get(f) != now[f]}
    fresh = folders(moved)
    date((set(now) - changed) | (folders(now) - fresh))
    print(f"{len(changed)} of {len(now)} files changed since the kept build")


main()
