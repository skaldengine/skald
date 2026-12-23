"""Puts the texts of the next release into README, documentation and website, see next_release.toml:

python scripts/next_release.py --check   only see whether every text it would replace is still there
python scripts/next_release.py           replace them, and name the lines that still speak of the version before

Afterwards the entries that were used are gone from next_release.toml. Nothing is committed."""

import re, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIST = ROOT / "scripts/next_release.toml"
OLD = re.compile(r"(?<![\d.])0\.0\.1\b|next version", re.I)


def read(p):
    with open(p, encoding="utf8", newline="") as f:
        t = f.read()
    return t.replace("\r\n", "\n"), "\r\n" if "\r\n" in t else "\n"


def write(p, t, end):
    with open(p, "w", encoding="utf8", newline="") as f:
        f.write(t.replace("\n", end))


def main():
    raw, end = read(LIST)
    o = tomllib.loads(raw)
    files, wrong = {}, []
    for e in o.get("text", []):
        p = ROOT / e["file"]
        text, ending = files.get(p) or read(p)
        n = text.count(e["now"])
        if n != 1:
            wrong.append(f"{e['file']}: found {n} times instead of once: {e['now'].strip().splitlines()[0][:90]}")
        files[p] = text.replace(e["now"], e["then"].replace("VERSION", o["version"])), ending
    if wrong:
        sys.exit("Change scripts/next_release.toml together with these texts:\n  " + "\n  ".join(wrong))
    if "--check" in sys.argv:
        print(f"{len(o.get('text', []))} texts are ready for {o['version']}")
        return
    for p, (text, ending) in files.items():
        write(p, text, ending)
        print("changed", p.relative_to(ROOT).as_posix())
    write(LIST, raw.split("[[text]]")[0].rstrip() + "\n", end)
    # What a release changes besides, a person has to decide
    print("\nThese lines still speak of the version before. Look at each of them:")
    known = subprocess.run(["git", "ls-files", "*.md", "site", "examples.toml", "Cargo.toml"], cwd=ROOT, check=True,
                           capture_output=True, encoding="utf8").stdout.splitlines()
    for f in known:
        if f.startswith(("games/", "examples/", "art/")) or not (ROOT / f).is_file():
            continue
        try:
            lines = read(ROOT / f)[0].splitlines()
        except UnicodeDecodeError:
            continue
        for n, line in enumerate(lines, 1):
            if m := OLD.search(line):
                print(f"  {f}:{n}: {line[max(m.start() - 50, 0):m.end() + 50].strip()}")


main()
