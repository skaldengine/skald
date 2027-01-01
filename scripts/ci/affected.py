import argparse, json, os, re, subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = tuple(f"scripts/ci/{name}.py" for name in ("affected", "stamp", "step", "summary", "tests"))
EVERYTHING = ("Cargo.toml", "Cargo.lock", ".cargo/", ".github/workflows/fast.yml", "scripts/packages.", *TOOLS)
SHADERS = (
    "shaders/",
    "scripts/check_shaders.sh",
    "scripts/compare_shaders.py",
    "scripts/shader_far.py",
    "scripts/shader_hidden.py",
    "scripts/shader_mirrors.py",
    "scripts/shader_numbers.py",
    "scripts/numbers/",
    "scripts/shader_normals.py",
    "scripts/shader_veil.py",
    "scripts/setup.sh",
    ".github/workflows/fast.yml",
)
DATA = ("addons", "assets", "docs", "examples.toml", "games", "shaders", "skald.toml", "tests")
WHOLE = re.compile(r'"(?:/?\.\./\.\.|(?:\.\./){2,})"')
OUTSIDE = re.compile(r"(?:\.\./)+(" + "|".join(map(re.escape, DATA)) + r")(?=[/\"])")


def call(*args):
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf8").stdout


def workspace():
    meta = json.loads(call("cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"))
    names = {p["name"] for p in meta["packages"]}
    folders = {Path(p["manifest_path"]).parent.relative_to(ROOT).as_posix(): p["name"] for p in meta["packages"]}
    needs = {p["name"]: {d["name"] for d in p["dependencies"]} & names for p in meta["packages"]}
    special = {p["name"] for p in meta["packages"] for d in p["dependencies"] if d["kind"] == "dev" and d["features"]}
    return folders, needs, special


def readers(folders):
    found = {}
    for folder, name in folders.items():
        for file in (ROOT / folder).rglob("*.rs"):
            text = file.read_text("utf8")
            for top in DATA if WHOLE.search(text) else OUTSIDE.findall(text):
                found.setdefault(top, set()).add(name)
    return found


def dependents(names, needs):
    found, open_ = set(names), list(names)
    while open_:
        name = open_.pop()
        for other in (o for o, n in needs.items() if name in n and o not in found):
            found.add(other)
            open_.append(other)
    return found


def affected(files, folders, needs):
    if any(f.startswith(EVERYTHING) for f in files):
        return set(needs)
    changed, direct, reads = set(), set(), readers(folders)
    for file in files:
        parts = file.split("/")
        owner = folders.get("/".join(parts[:2]))
        if owner:
            changed.add(owner)
        elif parts[0] == "crates":
            return set(needs)
        else:
            direct |= reads.get(parts[0], set())
    return dependents(changed, needs) | direct


def main():
    ask = argparse.ArgumentParser(description="Which crates does a change concern? Answers for GitHub Actions")
    ask.add_argument("--base", default="origin/main", help="compare with the point where this branch left BASE")
    ask.add_argument("--files", nargs="*", help="take these files instead of asking git")
    ask.add_argument("--quiet", action="store_true", help="write nothing onto the page of the run")
    args = ask.parse_args()
    files = args.files
    if files is None:
        files = call("git", "diff", "--name-only", "--no-renames", f"{args.base}...HEAD").splitlines()
    folders, needs, special = workspace()
    names = affected(files, folders, needs)
    names = sorted(names | special if names else names)
    answer = {
        "crates": " ".join(names),
        "packages": " ".join(f"-p {n}" for n in names),
        "shaders": str(any(f.startswith(SHADERS) for f in files)).lower(),
        "browser": str("skald-core" in names or any(f.startswith("scripts/web/") for f in files)).lower(),
    }
    lines = "".join(f"{k}={v}\n" for k, v in answer.items())
    print(f"{len(files)} files changed, {len(names)} of {len(needs)} crates to test\n{lines}")
    if out := os.environ.get("GITHUB_OUTPUT"):
        Path(out).open("a", encoding="utf8").write(lines)
    if not args.quiet and (out := os.environ.get("GITHUB_STEP_SUMMARY")):
        text = f"{len(files)} changed files concern {len(names)} of {len(needs)} crates: {answer['crates'] or 'none'}\n"
        Path(out).open("a", encoding="utf8").write(text)


if __name__ == "__main__":
    main()
