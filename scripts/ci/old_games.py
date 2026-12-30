import hashlib
import json
import re
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from new_game import engine, surroundings

LEAST = 20
AT_ONCE = 4
MADE = ("cache", ".git")
ENGLISH = (0, 3)


def make(package, out):
    archive = next(package.glob("skald-*-windows-x86_64.zip"))
    wanted = {name.strip("*"): sum for sum, name in map(str.split, (package / "SHA256SUMS").read_text().splitlines())}
    if hashlib.sha256(archive.read_bytes()).hexdigest() != wanted[archive.name]:
        sys.exit(f"{archive.name} is not the published file")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as at:
        with zipfile.ZipFile(archive) as z:
            z.extractall(at)
        skald, games = next(Path(at).glob("*/skald.exe")), Path(at) / "games of players"
        games.mkdir()
        told = subprocess.run([skald, "new", "--help"], capture_output=True, check=True).stdout.decode("utf8")
        kinds = re.findall(r"^  (?!skald )([a-z][a-z0-9]+) +\S", told.partition("Kinds of games:")[2], re.M)
        if len(kinds) < LEAST:
            sys.exit(f"Only {len(kinds)} kinds of games found in:\n{told}")
        for kind in kinds:
            subprocess.run([skald, "new", kind, "--kind", kind], cwd=games, check=True)
        with tarfile.open(out, "w:gz", compresslevel=3) as z:
            z.add(games, "games")


class Game:
    def __init__(self, skald, at, env, log):
        self.skald, self.at, self.env, self.log, self.wrong = skald, at, env, log, []

    def say(self, text):
        with self.log.open("a", encoding="utf8") as out:
            out.write(text + "\n")

    def bad(self, text):
        self.wrong.append(text)
        self.say(f"WRONG: {text}")

    def run(self, *args, works=True):
        start = time.monotonic()
        try:
            quiet = {"stdin": subprocess.DEVNULL, "capture_output": True, "timeout": 900}
            done = subprocess.run([self.skald, *args], cwd=self.at, env=self.env, **quiet)
        except subprocess.TimeoutExpired:
            self.bad(f"skald {' '.join(args)} did not end")
            return "", False
        said, more = (b.decode("utf8", "replace") for b in (done.stdout, done.stderr))
        good = done.returncode == 0
        self.say(f"\n$ skald {' '.join(args)}\n{said}{more}-> {done.returncode}, {time.monotonic() - start:.0f} s")
        if works and not good:
            self.bad(f"skald {' '.join(args)} ended with {done.returncode}: {last(said + more)}")
        return said, good

    def upgrade(self, *args):
        said, good = self.run("upgrade", *args)
        return json.loads(said) if good else {}

    def files(self):
        rel = {f.relative_to(self.at): f for f in self.at.rglob("*") if f.is_file()}
        return {k.as_posix(): f.read_bytes() for k, f in rel.items() if k.parts[0] not in MADE}

    def same(self, before, when):
        now = self.files()
        for name in sorted(before.keys() | now.keys()):
            if before.get(name) != now.get(name):
                state = "is missing" if name not in now else "is new" if name not in before else "is different"
                self.bad(f"{name} {state} after {when}")

    def plays(self, when):
        for args in (("check",), ("test", "--jobs", "1")):
            before = len(self.wrong)
            self.run(*args)
            self.wrong[before:] = [f"{when}: {w}" for w in self.wrong[before:]]

    def suits(self):
        used = tomllib.loads((self.at / "game.toml").read_text("utf8")).get("engine", "0")
        return tuple(int(n) for n in re.findall(r"\d+", used)[:2]) >= ENGLISH

    def take_back(self, before, what):
        if self.files() != before:
            self.run("upgrade", "--undo")
        self.same(before, what)

    def back(self):
        for count in range(9):
            _, good = self.run("upgrade", "--undo", works=False)
            if not good:
                return count
        return 9


def last(text):
    lines = [line for line in text.splitlines() if line.strip()]
    return " / ".join(lines[-4:])[:600]


def life(game):
    old, suits = game.files(), game.suits()
    if suits:
        if "packages.lock" in old:
            game.run("package", "fetch")
        game.plays("Without an upgrade")
        game.same(old, "playing without an upgrade")
    else:
        game.run("check", works=False)
    game.upgrade("--dry", "--objects")
    game.same(old, "--dry")
    told = game.upgrade()
    if told.get("missing"):
        game.upgrade("--packages")
    game.plays("After the upgrade")
    between = game.files()
    changed = sorted(n for n in between.keys() | old.keys() if between.get(n) != old.get(n))
    if suits and changed not in ([], ["game.toml"]):
        game.bad(f"The upgrade changes a game that needs none: {', '.join(changed)}")
    game.upgrade("--objects")
    game.plays("As objects")
    game.take_back(between, "one --undo")
    steps = game.back()
    game.same(old, "every --undo")
    if changed and steps < 1:
        game.bad("There was nothing to take back")
    game.upgrade("--packages", "--objects")
    game.run("check")
    game.take_back(old, "--undo of --packages --objects")
    return told.get("missing", []), told.get("look_at", [])


def lift(program, archive, out):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as at:
        at = Path(at)
        skald, env = engine(program.resolve(), at / "engine"), surroundings(at / "user", True)
        with tarfile.open(archive) as z:
            z.extractall(at, filter="data")
        games = [Game(skald, g, env, out / f"{g.name}.txt") for g in sorted((at / "games").iterdir())]

        def one(game):
            start = time.monotonic()
            try:
                needs, look = life(game)
            except Exception as e:
                needs, look = [], []
                game.bad(f"{type(e).__name__}: {e}")
            state = "WRONG" if game.wrong else "good"
            about = f", needs {' and '.join(needs)}" if needs else ""
            print(f"{game.at.name}: {state}{about}, {len(look)} places to look at, {time.monotonic() - start:.0f} s")
            print("".join(f"    {w}\n" for w in game.wrong), end="", flush=True)

        with ThreadPoolExecutor(AT_ONCE) as pool:
            list(pool.map(one, games))
    wrong = [g.at.name for g in games if g.wrong]
    if wrong or len(games) < LEAST:
        sys.exit(f"{len(wrong)} of {len(games)} old games do not survive: {' '.join(wrong)}")
    print(f"All {len(games)} old games live on, and come back as they were.")


if __name__ == "__main__":
    what, *paths = sys.argv[1:]
    {"make": make, "lift": lift}[what](*map(Path, paths))
