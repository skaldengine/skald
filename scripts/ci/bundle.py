import argparse, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAME = "bundled"
OWN_ROOT = re.compile(r"\bcrate::")


def programs(tests):
    single = {f.stem: f for f in tests.glob("*.rs")}
    return dict(sorted((single | {f.parent.name: f for f in tests.glob("*/main.rs")}).items()))


def rooted(files):
    return any(OWN_ROOT.search(f.read_text("utf8")) for f in files)


def parts(tests):
    found = programs(tests)
    own = {name: {f, *(tests / name).rglob("*.rs")} for name, f in found.items()}
    shared = set(tests.rglob("*.rs")) - set().union(*own.values())
    return found, [] if rooted(shared) else [name for name in found if not rooted(own[name])]


def manifest(text, found, joined):
    entries = {NAME: f"tests/{NAME}.rs"} | {n: f"tests/{n}" for n in found if n not in joined}
    for name, file in found.items():
        if name in entries:
            entries[name] = file
    tests = "".join(f'[[test]]\nname = "{name}"\npath = "{path}"\n' for name, path in entries.items())
    return text.replace("[package]\n", "[package]\nautotests = false\n", 1).rstrip("\n") + "\n" + tests


def bundle(crate):
    tests = crate / "tests"
    if (tests / f"{NAME}.rs").exists():
        sys.exit(f"{tests / NAME}.rs is there already. Give this test program another name.")
    found, joined = parts(tests) if tests.is_dir() else ({}, [])
    if len(joined) < 2:
        return 0
    inside = {name: file.relative_to(tests).as_posix() for name, file in found.items()}
    lines = (f'#[path = "{inside[name]}"]\nmod {name};\n' for name in joined)
    (tests / f"{NAME}.rs").write_text("".join(lines), "utf8", newline="\n")
    toml = crate / "Cargo.toml"
    toml.write_text(
        manifest(toml.read_text("utf8"), {n: f"tests/{p}" for n, p in inside.items()}, joined), "utf8", newline="\n"
    )
    return len(joined)


def main():
    argparse.ArgumentParser(
        description="Lets cargo build the test programs of a crate as one, tests.py still starts each by itself. "
        "Changes the files of the checkout, so it is only for GitHub"
    ).parse_args()
    for crate in sorted((ROOT / "crates").iterdir()):
        if joined := bundle(crate):
            print(f"{crate.name}: {joined} test programs are built as one")
    subprocess.run(["git", "diff", "--stat", "--", "crates"], cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
