import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

PACKAGES = "https://github.com/skaldengine/packages"


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout.strip()


def topic():
    here = os.environ.get("GITHUB_HEAD_REF") or os.environ.get("GITHUB_REF_NAME") or git("branch", "--show-current")
    return re.sub("^(ci|full)-", "", here)


def main():
    ask = argparse.ArgumentParser(description="Makes a game from every example of skaldengine/packages and plays it")
    ask.add_argument("--skald", type=Path, required=True, help="the program")
    ask.add_argument("--packages", type=Path, help="a folder with the repository instead of a fresh copy")
    args = ask.parse_args()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as there:
        packages = args.packages
        if not packages:
            branch = topic()
            known = branch and git("ls-remote", "--heads", PACKAGES, f"refs/heads/{branch}")
            branch, packages = branch if known else "main", Path(there, "packages")
            git("clone", "-q", "--depth", "1", "--branch", branch, PACKAGES, str(packages))
            print(f"The examples of the branch {branch}, {git('-C', str(packages), 'rev-parse', 'HEAD')}", flush=True)
        tool = [sys.executable, str(packages / "tools/examples.py"), "--examples"]
        sys.exit(subprocess.run([*tool, "--skald", str(args.skald.resolve())]).returncode)


if __name__ == "__main__":
    main()
