import subprocess
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import lexers
import strip

HERE = Path(__file__).resolve().parent
SIGN = "\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
CALL = 'sys.path.insert(0, str(Path(__file__).resolve().parent / "plain"))\n\nimport guard  # noqa: E402\n\n'

PROOF = '[ $? = 0 ] || exit 1\n[ "$(uname)" != Linux ] || python3 scripts/plain/strong.py {}\n'


def run(*args, **more):
    began = time.time()
    print("$", *args, flush=True)
    code = subprocess.run(args, cwd=strip.ROOT, **more).returncode
    if code:
        sys.exit(f"stopped: {' '.join(args)} ended with {code}")
    print(f"  {time.time() - began:.0f} s", flush=True)


def say(*args):
    return subprocess.run(args, cwd=strip.ROOT, check=True, capture_output=True, text=True, encoding="utf8").stdout


def clean(name):
    if name.startswith("scripts/plain/"):
        return 0
    path = strip.ROOT / name
    old = lexers.read(path)
    new = strip.plain(name, old)
    if new != old:
        path.write_text(new, "utf8", newline="\n")
    return old.count("\n") - new.count("\n")


def rules(pairs):
    for name, old, new in pairs:
        path = strip.ROOT / name
        text = lexers.read(path)
        if old not in text:
            print(f"by hand: {name} no longer says {old[:60]!r}")
        path.write_text(text.replace(old, new), "utf8", newline="\n")


def commit(text):
    run("git", "add", "-A")
    run("git", "commit", "-q", "-m", text + SIGN)


def comments():
    base = say("git", "rev-parse", "HEAD").strip()
    with ProcessPoolExecutor(4) as pool:
        lines = sum(pool.map(clean, strip.files(), chunksize=40))
    print(f"{lines} lines less")
    run(sys.executable, "scripts/plain/proof.py", base)
    run("cargo", "fmt", "--all")
    run(sys.executable, "scripts/plain/proof.py", base, ".rs", "--order")
    rules(RULES)
    commit("The code no longer has comments: what one has to know stands in docs/en/internals")


def names():
    run(sys.executable, "scripts/plain/names.py")
    run("cargo", "fmt", "--all")
    size = lexers.read(strip.ROOT / "scripts/check_size.py")
    if "import guard" not in size:
        size = size.replace("\nLINES, WIDTH", "\n" + CALL + "LINES, WIDTH", 1)
        size = size.replace("    sys.exit(bool(bad))", "    sys.exit(bool(bad) | bool(guard.main()))")
        (strip.ROOT / "scripts/check_size.py").write_text(size, "utf8", newline="\n")
    run(sys.executable, "scripts/check_size.py")
    run(sys.executable, "scripts/next_release.py", "--check")
    if APART.is_file():
        print("by hand: scripts/demos/apart/list.toml, which goes with the branch that moves the demos out")
    commit("Every name in the engine and in its file formats is English")


def trial(base):
    (strip.ROOT / "crates/skald-cli/src/cli/told.rs").write_text(lexers.read(HERE / "told.rs"), "utf8", newline="\n")
    for name, more in (
        ("crates/skald-cli/src/cli/mod.rs", "#[cfg(test)]\nmod told;\n"),
        ("scripts/check_shaders.sh", PROOF.format(base)),
    ):
        path = strip.ROOT / name
        text = lexers.read(path).rstrip("\n") + "\n"
        path.write_text(text + more, "utf8", newline="\n")
    if APART.is_file():
        APART.write_text(lexers.read(APART).split("\n[[")[0] + "\n", "utf8", newline="\n")
    commit("Trial only: the help texts and the compiled shaders and modules are compared")


APART = strip.ROOT / "scripts/demos/apart/list.toml"
RULES = [
    ("AGENTS.md", "are English, source comments are German.", "are English, and so is the code. It has no comments."),
    (
        "CONTRIBUTING.md",
        "- **Program output and documentation are English, comments in the source are German.** "
        "English comments are fine if you do not speak German.",
        "- **Everything is English, and the code has no comments.** Say it with names. What the code cannot show, "
        "a measured value or a reason, belongs into `docs/en/internals/`. `scripts/check_size.py` checks both.",
    ),
]


def main():
    if say("git", "status", "--porcelain").strip():
        sys.exit("Commit your changes first.")
    if say("git", "branch", "--show-current").strip() == "main" and "--on-main" not in sys.argv:
        sys.exit("This is main. Make a branch, or say --on-main.")
    base = say("git", "merge-base", "HEAD", "origin/main").strip()
    part = [a for a in sys.argv[1:] if a in ("comments", "names")]
    if part in ([], ["comments"]):
        comments()
    if part in ([], ["names"]):
        names()
    if "--trial" in sys.argv:
        trial(base)


if __name__ == "__main__":
    main()
