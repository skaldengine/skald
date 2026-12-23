"""Puts texts that were written ahead into README, documentation and website.

python scripts/next_release.py [LIST] --check   only see whether every text it would replace is still there
python scripts/next_release.py [LIST]           replace them, and name lines that may be out of date now
python scripts/next_release.py LIST NAME=value  fills in a word of [words]. A - means no address: links to it go

LIST is next_release.toml for the next release, or demos/apart/list.toml for the day the demo games have repositories of
their own. Afterwards the entries that were used are gone from the list. Nothing is committed."""

import re, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIST = next((Path(a).resolve() for a in sys.argv[1:] if a.endswith(".toml")), ROOT / "scripts/next_release.toml")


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
    # Platzhalter in den neuen Texten: VERSION und was unter [words] steht
    given = dict(a.split("=", 1) for a in sys.argv[1:] if "=" in a)
    if unknown := given.keys() - o.get("words", {}).keys():
        sys.exit(f"{LIST.name} has no such word under [words]: {', '.join(sorted(unknown))}")
    words = {"VERSION": o.get("version", ""), **o.get("words", {}), **given}
    files, wrong = {}, []
    check = "--check" in sys.argv
    if not check and (empty := [w for w in o.get("words", {}) if not words[w]]):
        sys.exit(f"Fill in first, under [words] in {LIST.name}: {', '.join(empty)}")

    def fill(t):
        for w, by in words.items():
            if by == "-":
                t = re.sub(rf"\[([^\]]+)\]\({w}\)", r"\1", t)
                by = "Its repository is not published yet."
            t = t.replace(w, by)
        return t

    for e in o.get("page", []):
        files[ROOT / e["file"]] = fill(read(LIST.parent / e["by"])[0]), read(ROOT / e["file"])[1]
    for e in o.get("text", []):
        p = ROOT / e["file"]
        text, ending = files.get(p) or read(p)
        n = text.count(e["now"])
        if n != 1:
            wrong.append(f"{e['file']}: found {n} times instead of once: {e['now'].strip().splitlines()[0][:90]}")
        files[p] = text.replace(e["now"], fill(e["then"])), ending
    if wrong:
        sys.exit(f"Change {LIST.name} together with these texts:\n  " + "\n  ".join(wrong))
    if check:
        print(f"{len(o.get('text', []) + o.get('page', []))} texts are ready for {o['what']}")
        return
    for p, (text, ending) in files.items():
        write(p, text, ending)
        print("changed", p.relative_to(ROOT).as_posix())
    write(LIST, re.split(r"\[\[(?:text|page)\]\]", raw)[0].rstrip() + "\n", end)
    old = re.compile(o["old"], re.I)
    # What a release changes besides, a person has to decide
    print("\nThese lines may still speak of what was before. Look at each of them:")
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
            if m := old.search(line):
                print(f"  {f}:{n}: {line[max(m.start() - 50, 0):m.end() + 50].strip()}")


main()
