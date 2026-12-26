"""Follows the guides of docs/en and the README to the letter: python scripts/check_guides.py [FOLDER] [--skald PROGRAM]

For each guide a new game is made in FOLDER, outside of the repository, with the commands and the files of the page, in
their order. Then `skald check` and `skald test` run in it. No graphics card is needed. At the end there is one line per
guide, OK, SKIPPED or FAILED with the reason. Exit code 1 if one of them failed.

FOLDER       default: a new temporary folder, which is deleted if every guide is right
--skald      default: target/release/skald, then the PATH
--only NAME  only guides with this in their name, for example first-3d
--keep       leave the temporary folder where it is

The first line of a block of code is a comment that says where the block belongs. In TOML and shell it begins with #, in
Luau with --, in Slang with //. Without such a line a block is an error:

  # game.toml                                        the whole file
  # materials.toml, add at the end
  # materials.toml, instead of the section [cube]
  # scenes/start.toml, change this line              the line with the same text before its =
  -- scripts/start.luau, above function tick(dt)
  -- scripts/start.luau, directly below function tick(dt)"""

import argparse, os, re, shlex, shutil, subprocess, sys, tempfile, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXE = ".exe" if os.name == "nt" else ""
GUIDES = [
    ("getting-started.md", "Your first game", "Where to go from here"),
    ("first-place.md", None, None),
    ("first-3d-game.md", None, None),
    ("first-character.md", None, None),
    ("first-story-game.md", None, None),
    ("first-online-game.md", None, None),
    ("first-shader.md", None, "Ready to take along"),
    ("first-screen.md", None, None),
    ("game-by-commands.md", None, "See it"),
    ("kinds-of-games.md", "A figure in an empty game", "factory"),
    ("2d.md", "Your first 2D game", "What to do next"),
    ("../../README.md", "What a game looks like", "Quick start"),
]
LEFT_OUT = {"play", "dev", "edit", "look", "change", "doctor", "build"}
MARK = {"toml": "#", "lua": "--", "c": "//"}
LIMIT = 1200


class Wrong(Exception):
    pass


class Elsewhere(Exception):
    pass


def blocks(page, first, last):
    """(line, language, text) of every block of code between the two headings"""
    out, inside, on = [], None, first is None
    for n, line in enumerate(page.read_text("utf8").splitlines(), 1):
        if inside is not None:
            if line.startswith("```"):
                out += [inside] if on else []
                inside = None
            else:
                inside[2].append(line)
        elif line.startswith("```"):
            inside = (n, line[3:].strip(), [])
        elif line.startswith("#"):
            title = line.lstrip("#").strip()
            if on and title == last:
                return out
            on = on or title == first
    if not on or last:
        raise Wrong(f"the page has no heading '{last if on else first}'")
    return out


def only(places, what):
    if len(places) != 1:
        raise Wrong(f"{what} is there {len(places)} times, it has to be there once")
    return places[0]


def put(game, kind, lines):
    """Writes a block to where its first line says"""
    form = re.escape(MARK[kind]) + r" ([\w./-]+\.(?:toml|luau|slang|talk))(?:, (.+))?"
    head = re.fullmatch(form, lines[0] if lines else "")
    if not head:
        raise Wrong(f"the first line has to say where the block belongs, like '{MARK[kind]} folder/file'")
    file, where, new = game / head[1], head[2], lines[1:]
    if not where:
        file.parent.mkdir(parents=True, exist_ok=True)
        old = lines
    else:
        if not file.is_file():
            raise Wrong(f"there is no {head[1]} yet")
        old = file.read_text("utf8").splitlines()
        if where == "add at the end":
            old += ["", *new]
        elif where == "change this line":
            key = only(new, "a line").split("=")[0].strip()
            at = only([i for i, l in enumerate(old) if "=" in l and l.split("=")[0].strip() == key], f"'{key} ='")
            old[at] = new[0]
        elif m := re.fullmatch(r"instead of the section (\[.+\])", where):
            at = only([i for i, l in enumerate(old) if l.split("#")[0].strip() == m[1]], m[1])
            end = next((i for i in range(at + 1, len(old)) if old[i].startswith("[")), len(old))
            old[at:end] = new
        elif m := re.fullmatch(r"(above|directly below) (.+)", where):
            at = only([i for i, l in enumerate(old) if l.strip() == m[2]], f"'{m[2]}'") + (m[1] != "above")
            old[at:at] = new
        else:
            raise Wrong(f"nobody knows where '{where}' is")
    file.write_text("\n".join(old) + "\n", "utf8", newline="\n")


def call(command, at):
    """Runs a program and shows what it says"""
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("SKALD")}
    try:
        r = subprocess.run(command, cwd=at, env=env, capture_output=True, stdin=subprocess.DEVNULL, timeout=LIMIT)
    except subprocess.TimeoutExpired:
        raise Wrong(f"not finished after {LIMIT} s") from None
    text = (r.stdout + r.stderr).decode("utf8", "replace").strip()
    print(text[-4000:], flush=True)
    if r.returncode:
        rows = [l.strip() for l in text.splitlines() if l.strip()] or ["no message"]
        why = next((l for l in rows if re.search(r"error|fail|\.(toml|luau|slang|talk)\b", l, re.I)), rows[-1])
        raise Wrong(f"exit code {r.returncode}: {why[:300]}")


def whole(lines):
    """A command goes on in the next line as long as a quote is open"""
    out, said = [], ""
    for line in lines:
        said = f"{said}\n{line}" if said else line
        try:
            shlex.split(said, comments=True)
        except ValueError:
            continue
        out.append(said)
        said = ""
    return out + [said] * bool(said)


class Reader:
    """Somebody who does what the page says"""

    def __init__(self, skald, at):
        self.skald, self.at, self.done = skald, at, []

    def command(self, line):
        words = shlex.split(line, comments=True)
        if not words:
            return
        if words[0] == "cd" and len(words) == 2 and (self.at / words[1]).is_dir():
            self.at = self.at / words[1]
            return
        if words[0] == "cp" and len(words) in (3, 4):
            return self.copy(*words[-2:])
        if words[0] != "skald" or len(words) < 2:
            raise Wrong(f"cannot do '{line}'")
        if words[1] in LEFT_OUT:
            print(f"  left out: {' '.join(words)}", flush=True)
            return
        t = time.monotonic()
        print(f"\n[{self.at.name}]$ {' '.join(words)}", flush=True)
        try:
            call([self.skald, *words[1:]], self.at)
        except Wrong as e:
            raise Wrong(f"{' '.join(words)}: {e}") from None
        print(f"-> {time.monotonic() - t:.0f} s", flush=True)
        self.done.append(words[1:])

    def copy(self, what, to):
        folder, name = (self.at / what).parent, Path(what).name
        found = sorted(folder.glob(name)) or [folder / name]
        for one in found:
            if one.is_dir():
                shutil.copytree(one, self.at / to / one.name, dirs_exist_ok=True)
            elif one.is_file() and (self.at / to).is_dir():
                shutil.copy(one, self.at / to)
            else:
                raise Wrong(f"cannot copy '{what}' to '{to}'")

    def block(self, kind, lines):
        if kind == "sh":
            for line in whole(lines):
                self.command(line)
        elif kind == "powershell":
            shell = shutil.which("powershell") if EXE else None
            if not shell:
                raise Elsewhere("this block needs Windows")
            text = "$ErrorActionPreference = 'Stop'\n" + "\n".join(lines)
            call([shell, "-NoProfile", "-NonInteractive", "-Command", text], self.at)
        elif kind in MARK:
            put(self.at, kind, lines)
            print(f"  {lines[0]}", flush=True)
        else:
            raise Wrong(f"cannot do anything with a block of the kind '{kind}'")


def follow(guide, skald, base):
    """Returns what was done, or raises Wrong"""
    name, first, last = guide
    page = ROOT / "docs/en" / name
    base = base / page.stem
    base.mkdir(parents=True)
    reader = Reader(skald, base)
    for line, kind, lines in blocks(page, first, last):
        try:
            reader.block(kind, lines)
        except (Wrong, Elsewhere) as e:
            raise type(e)(f"line {line}: {e}") from None
    for each in "check", "test":
        if [each] not in reader.done:
            reader.command(f"skald {each}")
    return f"{len(reader.done)} commands"


def program(given):
    if given:
        path = shutil.which(given)
    else:
        own = ROOT / "target/release" / f"skald{EXE}"
        path = own if own.is_file() else shutil.which("skald")
    return Path(path).resolve() if path else sys.exit("There is no such program. Name it: --skald path/to/skald")


def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf8", errors="replace")
    say, more = __doc__.split("\n", 1)
    ask = argparse.ArgumentParser(description=say, epilog=more, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("folder", nargs="?", type=Path)
    ask.add_argument("--skald")
    ask.add_argument("--only", default="")
    ask.add_argument("--keep", action="store_true")
    a = ask.parse_args()
    skald = program(a.skald)
    guides = [g for g in GUIDES if a.only in g[0]] or sys.exit(f"No guide has '{a.only}' in its name")
    base = a.folder.resolve() if a.folder else Path(tempfile.mkdtemp(prefix="skald guides ")).resolve()
    if base == ROOT or ROOT in base.parents:
        sys.exit("Take a folder outside of the repository, otherwise the games go to games/")
    if old := [g[0] for g in guides if (base / Path(g[0]).stem).exists()]:
        sys.exit(f"{base} already has a folder for {', '.join(old)}. Take an empty folder")
    print(f"{skald}\n{base}", flush=True)
    result, bad = [], False
    for g in guides:
        t = time.monotonic()
        print(f"\n===== {g[0]}", flush=True)
        try:
            state, text = "OK", follow(g, skald, base)
        except Elsewhere as e:
            state, text = "SKIPPED", f"the rest from {e}"
        except Wrong as e:
            state, text, bad = "FAILED", str(e), True
        result.append(f"{state:<7} {g[0]:<22} {text}, {time.monotonic() - t:.0f} s")
    if not (a.folder or a.keep or bad):
        shutil.rmtree(base, ignore_errors=True)
    elif not a.folder:
        print(f"\nThe games are in {base}")
    print("\n" + "\n".join(result))
    sys.exit(bad)


if __name__ == "__main__":
    main()
