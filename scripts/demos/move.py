"""Moves the demo games from games/ to examples/, together with the models, textures and sounds Git does not know:

python scripts/demos/move.py [--dry] [--root FOLDER]

Everything is renamed on the same drive, nothing is copied or deleted. Paths to the demos in scripts, docs and comments
follow. Close dev mode, editor and everything else that has a file of a demo open. If something stops the script, run it
again: it goes on where it stopped, also after a merge that brought new files into games/<demo>.
Nothing is committed. Links in this copy and in its worktrees that point into games/<demo> lead nowhere afterwards. The
script names each of them, but does not touch them: whoever works there makes them anew.

--dry   only say what would happen
--root  another copy of the repository, for a test"""

import os, re, subprocess, sys, tomllib
from pathlib import Path

DRY = "--dry" in sys.argv
ROOT = Path(__file__).resolve().parents[2]
if "--root" in sys.argv:
    ROOT = Path(sys.argv[sys.argv.index("--root") + 1]).resolve()
OLD, NEW = "games", "examples"
NAMES = [e["name"] for e in tomllib.loads((ROOT / "examples.toml").read_text("utf8"))["example"]]


def git(*a, given=""):
    r = subprocess.run(["git", *a], cwd=ROOT, check=True, capture_output=True, input=given.encode())
    return r.stdout.decode()


def linked(p):
    return p.is_symlink() or p.is_junction()


def lost():
    """Symbolic links and junctions here and in all worktrees that lead into a demo in its old place, by worktree"""
    old = [os.path.normcase(ROOT / OLD / n) for n in NAMES]
    found = {}
    for line in git("worktree", "list", "--porcelain").splitlines():
        tree = Path(line.removeprefix("worktree "))
        if not line.startswith("worktree ") or not tree.is_dir():
            continue
        # Links are looked for where games and generated files are, two folders deep. Never through a link
        todo = [(tree / d, 0) for d in (OLD, NEW, "cache")]
        while todo:
            d, deep = todo.pop()
            if linked(d):
                to = os.path.normcase(os.path.join(d.parent, os.readlink(d).removeprefix("\\\\?\\")))
                if any(to == o or to.startswith(o + os.sep) for o in old):
                    found.setdefault(tree, []).append(d.relative_to(tree).as_posix())
            elif deep < 3 and d.is_dir():
                todo += [(f, deep + 1) for f in d.iterdir()]
    return found


def merge(a, b):
    """Rename a to b. If b exists already, only what is missing there. Returns what exists on both sides"""
    if not os.path.lexists(b):
        if not DRY:
            b.parent.mkdir(parents=True, exist_ok=True)
            os.rename(a, b)
        return []
    if a.is_dir() and b.is_dir() and not linked(a) and not linked(b):
        twice = [p for f in sorted(a.iterdir()) for p in merge(f, b / f.name)]
        if not DRY and not twice:
            a.rmdir()  # works only for an empty folder
        return twice
    return [a]


def follow(names):
    """Paths in tracked texts. The generators in art/ put a path together from pieces and know only demos"""
    any_of = "|".join(map(re.escape, names))
    # games/demo, "games", "demo" and "games" / "demo"
    whole = re.compile(rf"\b{OLD}(?=(?:[/\\]|[\"']\s*[,/]\s*[\"'])(?:{any_of})\b)")
    art = re.compile(rf"(?<=[\"'/])\b{OLD}\b(?=[\"'/])|\b{OLD}(?=/)")
    changed = []
    for f in filter(None, git("ls-files", "-z").split("\0")):
        p = ROOT / f
        if not p.is_file():
            continue
        try:
            with open(p, encoding="utf8", newline="") as s:
                old = s.read()
        except UnicodeDecodeError:
            continue
        new = (art if f.startswith("art/") else whole).sub(NEW, old)
        if new != old:
            changed.append(f)
            if not DRY:
                with open(p, "w", encoding="utf8", newline="") as s:
                    s.write(new)
    return changed


def main():
    links = lost()
    twice, known = [], [f for f in git("ls-files", "-z", OLD).split("\0") if f]
    for n in NAMES:
        a, b = ROOT / OLD / n, ROOT / NEW / n
        if a.is_dir():
            print(f"{OLD}/{n} -> {NEW}/{n}" + (", which exists: only what is missing there" if b.exists() else ""))
            try:
                twice += merge(a, b)
            except PermissionError as e:
                sys.exit(f"{e.filename} is in use. Close the program that has it open and run this script again.")
        elif not b.is_dir():
            print(f"{n} is neither in {OLD}/ nor in {NEW}/")
    if not DRY:
        # The index follows first, so that the search below finds the files in their new place. Only what Git knew
        moved = [(f, NEW + f.removeprefix(OLD)) for f in known if not (ROOT / f).exists()]
        moved = [m for m in moved if (ROOT / m[1]).exists()]
        read = ("--pathspec-from-file=-", "--pathspec-file-nul")
        if moved:
            # Some files are in the repository although .gitignore names their folder
            git("add", "-f", *read, given="\0".join(m[1] for m in moved))
            git("rm", "-q", "--cached", *read, given="\0".join(m[0] for m in moved))
    changed = follow(NAMES)
    print(f"{len(changed)} files name the new place:", *changed, sep="\n  ")
    if links:
        print("These links point to the old place and lead nowhere once it is empty. Make them anew:")
        print(*(f"  {tree}: {', '.join(sorted(l))}" for tree, l in links.items()), sep="\n")
    if twice:
        print("These exist on both sides and stayed where they are. Compare them and move or remove them by hand:")
        print(*(f"  {p.relative_to(ROOT).as_posix()}" for p in twice), sep="\n")
        sys.exit(1)
    print("Dry run, nothing was changed." if DRY else "Done. Check it: skald --game NAME check, then commit.")


main()
