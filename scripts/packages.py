import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOME = ROOT / "packages"
SOURCE = "https://github.com/skaldengine/packages"
MARK = "loaded.txt"


def git(at, *args):
    subprocess.run(["git", "-C", str(at), *args], check=True)


def load(commit, at):
    git(at, "init", "-q")
    git(at, "fetch", "-q", "--depth", "1", SOURCE, commit)
    git(at, "-c", "core.autocrlf=false", "checkout", "-q", "FETCH_HEAD")
    return sorted(p for p in (at / "packages").iterdir() if (p / "package.toml").is_file() and p.name != "test_package")


def main():
    commit = (ROOT / "scripts/packages.txt").read_text("utf8").strip()
    mark = HOME / MARK
    had, *ours = mark.read_text("utf8").split() if mark.is_file() else [""]
    if had == commit:
        return print(f"The packages are there: {', '.join(ours)}")
    HOME.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as at:
        new = load(commit, Path(at))
        foreign = [p.name for p in new if (HOME / p.name).exists() and p.name not in ours]
        if foreign:
            sys.exit(f"packages/ has {', '.join(foreign)} already, which this script did not put there. Move it away.")
        mark.unlink(missing_ok=True)
        for name in ours:
            shutil.rmtree(HOME / name, ignore_errors=True)
        for p in new:
            shutil.copytree(p, HOME / p.name)
        mark.write_text("\n".join([commit, *(p.name for p in new)]) + "\n", "utf8")
    print(f"Loaded into packages/: {', '.join(p.name for p in new)}")


if __name__ == "__main__":
    main()
