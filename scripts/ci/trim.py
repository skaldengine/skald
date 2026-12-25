import argparse, json, re, shutil, subprocess
from collections import Counter
from pathlib import Path

HASH = re.compile(r"-([0-9a-f]{16})(?=$|[./])")


def artifacts(command):
    out = subprocess.run([*command, "--message-format=json"], check=True, stdout=subprocess.PIPE).stdout
    lines = (json.loads(line) for line in out.decode("utf8").splitlines() if line.startswith("{"))
    return [m for m in lines if m["reason"] == "compiler-artifact"]


def same_file(folder):
    return {f.stat().st_ino: f.name for f in folder.iterdir() if f.is_file()}


def needed(found, deps):
    known, hashes, unknown = same_file(deps), set(), set()
    for path in (Path(p) for m in found for p in m["filenames"]):
        name = path.name if path.parent == deps.resolve() else known.get(path.stat().st_ino, "")
        match = HASH.search(name)
        if match:
            hashes.add(match[1])
        elif "build" not in path.parts:
            unknown.add(path.stem.removeprefix("lib"))
    return hashes, unknown


def sweep(deps, hashes, unknown):
    for f in deps.iterdir():
        match = HASH.search(f.name)
        if match and match[1] not in hashes and f.name[: match.start()].removeprefix("lib") not in unknown:
            yield f


def outdated(folder, found):
    units = Counter(m["target"]["name"].replace("-", "_") for m in found)
    kept = {}
    for f in folder.iterdir() if folder.is_dir() else ():
        kept.setdefault(f.name.rpartition("-")[0], []).append(f)
    for name, all_of_it in kept.items():
        yield from sorted(all_of_it, key=lambda f: f.stat().st_mtime, reverse=True)[units[name] :]


def size(path):
    return sum(f.lstat().st_size for f in path.rglob("*")) if path.is_dir() else path.lstat().st_size


def main():
    ask = argparse.ArgumentParser(description="Removes what earlier builds left behind and the last one does not need")
    ask.add_argument("target", type=Path, help="folder of the profile, such as target/fast")
    ask.add_argument("packages", nargs="+", help="arguments of cargo check and cargo test")
    args = ask.parse_args()
    found = artifacts(["cargo", "check", "--tests", *args.packages])
    found += artifacts(["cargo", "test", "--no-run", *args.packages])
    deps = args.target / "deps"
    old = [*sweep(deps, *needed(found, deps)), *outdated(args.target / "incremental", found)]
    print(f"{len(old)} outdated files and folders, {sum(map(size, old)) / 1e6:.0f} MB")
    for path in old:
        shutil.rmtree(path) if path.is_dir() else path.unlink()


main()
