import subprocess
import sys

import lexers
import names
import proof
import run
import strip

HELP = """Brings a branch over that began before the run. In the branch, with everything committed:

    git fetch origin
    git merge "$(git log origin/main --format=%H -1 --grep='^The code no longer has comments')^"
    git checkout origin/main -- scripts/plain && git commit -m "The newest tools"
    python scripts/plain/branch.py

The first merge brings the last main before the run and can have conflicts like every merge. The last step has none.
"""


def git(*args):
    return run.say("git", *args).strip()


def inside(old, new):
    return subprocess.run(["git", "merge-base", "--is-ancestor", old, new], cwd=strip.ROOT).returncode == 0


def said(name, text):
    if lexers.kind(name) not in lexers.LEXERS or strip.kept(name, text):
        return []
    return [text[a:b].strip() for kind, a, b in lexers.tokens(name, text) if kind in lexers.COMMENTS]


def farewell(before, ours):
    old = proof.before(before, ours)
    for name in ours:
        if (strip.ROOT / name).is_file():
            known = set(said(name, old.get(name, "")))
            for text in said(name, lexers.read(strip.ROOT / name)):
                if text not in known:
                    print(f"goes, keep it in docs/en/internals if it is worth it: {name}: {text}")


def main():
    main_line = sys.argv[1] if len(sys.argv) > 1 else "origin/main"
    if main_line in ("-h", "--help"):
        sys.exit(HELP)
    if git("status", "--porcelain"):
        sys.exit("Commit your changes first.")
    first, done = (git("log", main_line, "--format=%H", "-1", f"--grep=^{text}") for text in (run.COMMENTS, run.NAMES))
    if not first or not done:
        sys.exit(f"{main_line} does not have the run yet, so there is nothing to bring over.")
    before, here = git("rev-parse", f"{first}^"), git("rev-parse", "HEAD")
    if inside(done, here):
        sys.exit("This branch has the run already.")
    if not inside(before, here):
        sys.exit(f"First: git merge {before}")
    ours = git("diff", "--name-only", "--no-renames", before, here).splitlines()
    farewell(before, ours)
    run.comments()
    run.names(must=False)
    title = "The changes of this branch, without comments and with English names"
    tree = git("rev-parse", "HEAD^{tree}")
    run.run("git", "reset", "-q", "--soft", git("commit-tree", tree, "-p", here, "-p", done, "-m", title + run.SIGN))
    known = {*ours, *map(names.moved, ours)}
    now = git("diff", "--name-only", "--no-renames", done, "HEAD").splitlines()
    print(f"{len(ours)} files changed before, {len(now)} now. The new commit has this branch and the run as parents.")
    for name in sorted(set(now) - known):
        print(f"look at this one, the branch did not change it before: {name}")


if __name__ == "__main__":
    main()
