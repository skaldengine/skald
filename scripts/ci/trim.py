import argparse, json, shutil, subprocess, sys
from collections import Counter
from pathlib import Path


def messages(command):
    out = subprocess.run([*command, "--message-format=json"], check=True, stdout=subprocess.PIPE).stdout
    return [json.loads(line) for line in out.decode("utf8").splitlines() if line.startswith("{")]


def unit(path, build):
    inside = path.relative_to(build).parts
    return build.joinpath(*inside[:2])


def needed(found, build):
    known = {f.stat().st_ino: f for f in build.rglob("*") if f.is_file()}
    units = {unit(Path(m["out_dir"]), build) for m in found if m["reason"] == "build-script-executed"}
    for path in (Path(p) for m in found for p in m.get("filenames", ())):
        path = path if path.is_relative_to(build) else known.get(path.stat().st_ino)
        if path is None:
            sys.exit("Cargo names a file that is in no folder of a unit, so nothing is removed")
        units.add(unit(path, build))
    return units


def outdated(folder, found):
    units = Counter(m["target"]["name"].replace("-", "_") for m in found if m["reason"] == "compiler-artifact")
    kept = {}
    for f in folder.iterdir() if folder.is_dir() else ():
        kept.setdefault(f.name.rpartition("-")[0], []).append(f)
    for name, all_of_it in kept.items():
        yield from sorted(all_of_it, key=lambda f: f.stat().st_mtime, reverse=True)[units[name] :]


def size(folder):
    return sum(f.lstat().st_size for f in folder.rglob("*"))


def main():
    ask = argparse.ArgumentParser(description="Removes what earlier builds left behind and the last one does not need")
    ask.add_argument("target", type=Path, help="folder of the profile, such as target/fast")
    ask.add_argument("packages", nargs="+", help="arguments of cargo check and cargo test")
    args = ask.parse_args()
    found = messages(["cargo", "check", "--tests", *args.packages])
    found += messages(["cargo", "test", "--no-run", *args.packages])
    target = args.target.resolve()
    units = needed(found, target / "build")
    old = [f for f in (target / "build").glob("*/*") if f.is_dir() and f not in units]
    old += outdated(target / "incremental", found)
    print(f"{len(old)} outdated folders, {sum(map(size, old)) / 1e6:.0f} MB, {len(units)} units stay")
    for folder in old:
        shutil.rmtree(folder)


main()
