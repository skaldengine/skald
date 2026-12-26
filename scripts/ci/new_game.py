import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KIND, PACKAGE = "platformer2d", "platformer"
NOWHERE = "http://127.0.0.1:9"
WAY = "skald package fetch"


def surroundings(user, network):
    env = {k: v for k, v in os.environ.items() if not k.startswith("SKALD")}
    env |= {name: str(user) for name in ("APPDATA", "LOCALAPPDATA", "XDG_DATA_HOME", "XDG_CACHE_HOME")}
    if not network:
        env |= {name: NOWHERE for name in ("ALL_PROXY", "HTTPS_PROXY", "https_proxy", "HTTP_PROXY")}
    return env


def run(skald, *args, at, env, works=True):
    print(f"\n[{at.name}]$ skald {' '.join(args)}", flush=True)
    done = subprocess.run(
        [str(skald), *args], cwd=at, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=300
    )
    said = done.stdout.decode("utf8", "replace")
    print(said, flush=True)
    if (done.returncode == 0) != works:
        sys.exit(f"skald {args[0]} ended with {done.returncode}")
    return said


def engine(program, at):
    at.mkdir()
    for folder in ("shaders", "assets"):
        shutil.copytree(ROOT / folder, at / folder)
    return Path(shutil.copy2(program, at / program.name))


def loaded(game):
    return tomllib.loads((game / "packages.lock").read_text("utf8")) if (game / "packages.lock").is_file() else {}


def main():
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as base:
        base = Path(base)
        skald = engine(Path(sys.argv[1]).resolve(), base / "engine")
        online, offline = surroundings(base / "user", True), surroundings(base / "other user", False)

        run(skald, "new", "jumper", "--kind", KIND, at=base, env=online)
        if PACKAGE not in str(loaded(base / "jumper")):
            sys.exit(f"packages.lock does not name {PACKAGE}")
        run(skald, "check", at=base / "jumper", env=online)
        run(skald, "check", at=base / "jumper", env=surroundings(base / "user", False))

        said = run(skald, "new", "alone", "--kind", KIND, at=base, env=offline, works=False)
        missing = [part for part in (PACKAGE, WAY, "internet") if part not in said]
        if missing or "panicked" in said:
            sys.exit(f"Without a network the message does not say {', '.join(missing) or 'it calmly'}")
        run(skald, "new", "plain", "--kind", "empty", at=base, env=offline)
        run(skald, "package", "fetch", at=base / "alone", env=online)
        run(skald, "check", at=base / "alone", env=online)
    print("A new game loads its package from the list, and without a network it says what to do.")


if __name__ == "__main__":
    main()
