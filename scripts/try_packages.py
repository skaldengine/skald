import ctypes
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

if os.name != "nt" or len(sys.argv) != 2:
    sys.exit("Usage, on Windows: python scripts/try_packages.py FOLDER_OF_THE_ENGINE")
SKALD = Path(sys.argv[1]).resolve() / "skald.exe"
READ, EXISTING = 0x80000000, 3
SHARE_READ, SHARE_WRITE = 1, 2
OLD = """format = 1

[[package]]
name = "effects"
version = "0.1.0"
from = "skald"
sum = "h1:8fda1aef24fd375b21eb71f5a234e7063176d4d924d64dd5e498bdb054c10b0f"
"""
NEW = "--untested"
wrong = []


def say(text):
    print(text, flush=True)


def expect(what, good, more=""):
    say(f"   {'ok   ' if good else 'WRONG'} {what}")
    if not good:
        wrong.append(what)
        say(f"         {more}")


def far(path):
    return Path("\\\\?\\" + str(path))


class Hold:
    def __init__(self, path, share=0):
        api = ctypes.WinDLL("kernel32", use_last_error=True)
        api.CreateFileW.restype = ctypes.c_void_p
        self.close = lambda h: api.CloseHandle(ctypes.c_void_p(h))
        self.handle = api.CreateFileW(str(far(path)), READ, share, None, EXISTING, 0x80, None)
        if self.handle in (None, ctypes.c_void_p(-1).value):
            raise ctypes.WinError(ctypes.get_last_error())

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close(self.handle)


class Scanner(threading.Thread):
    def __init__(self, store):
        super().__init__(daemon=True)
        self.store, self.runs, self.seen = store, True, set()

    def run(self):
        while self.runs:
            for path in [p for p in far(self.store).rglob("*") if p.is_file()]:
                if path in self.seen or len(self.seen) > 40:
                    continue
                try:
                    with Hold(str(path)[4:], SHARE_READ):
                        self.seen.add(path)
                        time.sleep(0.15)
                except OSError:
                    pass

    def stop(self):
        self.runs = False
        self.join()
        return len(self.seen)


class Place:
    def __init__(self, local, game):
        self.local, self.game = local, game
        self.store = local / "Skald" / "packages"
        self.env = {k: v for k, v in os.environ.items() if not k.upper().startswith("SKALD")}
        self.env |= {"LOCALAPPDATA": str(local), "APPDATA": str(local.parent / "roaming")}
        far(local).mkdir(parents=True, exist_ok=True)
        far(game).parent.mkdir(parents=True, exist_ok=True)

    def begin(self, *words, at=None):
        say(f"[{(at or self.game).name[:24]}]$ skald {' '.join(words)}")
        pipe = subprocess.PIPE
        return subprocess.Popen([SKALD, *words], cwd=at or self.game, env=self.env, stdout=pipe, stderr=pipe)

    def end(self, program, limit=300):
        out, err = program.communicate(timeout=limit)
        text = (out + err).decode("utf8", "replace").strip()
        return program.returncode, "\n".join(l for l in text.splitlines() if "] Model " not in l)

    def ask(self, *words, at=None):
        return self.end(self.begin(*words, at=at))

    def works(self, *words, at=None):
        code, text = self.ask(*words, at=at)
        expect("skald " + " ".join(words[:3]), code == 0, text[-1500:])
        return text

    def refuses(self, *words, says):
        code, text = self.ask(*words)
        last = text.splitlines()[-1] if text else ""
        expect(f"it is refused and names {says}", code != 0 and says in text, f"exit code {code}: {text[-1500:]}")
        say(f"         {last[:400]}")

    def texts(self):
        files = [self.game / f for f in ["game.toml", "packages.lock"]]
        return [f.read_bytes() if f.exists() else None for f in files]

    def shelf(self):
        there = far(self.store)
        return sorted(p.name for p in there.iterdir() if not p.name.startswith(".")) if there.exists() else []

    def leftovers(self):
        work = far(self.store) / ".work"
        return sorted(p.name for p in work.iterdir() if p.suffix != ".lock") if work.exists() else []

    def new(self):
        self.works("new", self.game.name, "--kind", "empty", at=self.game.parent)

    def old(self):
        info = self.game / "game.toml"
        info.write_text(info.read_text("utf8") + '\n[packages]\neffects = "0.1"\n', "utf8")
        (self.game / "packages.lock").write_text(OLD, "utf8")

    def longest(self):
        return max((len(str(p)) - 4 for p in far(self.store).rglob("*") if p.is_file()), default=0)


def there_and_back(p):
    p.new()
    before = p.texts()
    p.works("package", "add", "platformer", NEW)
    p.works("check")
    p.works("package", "add", "effects", NEW)
    shelf = p.shelf()
    expect("both lie in the shared folder", len(shelf) == 2, shelf)
    say(f"         the longest path there has {p.longest()} characters")
    p.works("package", "list")
    p.works("package", "remove", "effects")
    p.works("package", "remove", "platformer")
    same = [a and a.split() for a in p.texts()][0] == before[0].split()
    expect("game.toml is as before", same, p.texts()[0].decode("utf8", "replace"))
    p.works("check")


def updated(p):
    p.new()
    p.old()
    p.works("package", "fetch", NEW)
    expect("the lock keeps 0.1.0", b'"0.1.0"' in p.texts()[1])
    p.works("package", "update", NEW)
    expect("the lock has 0.1.1", b'"0.1.1"' in p.texts()[1])
    expect("both versions lie side by side", len(p.shelf()) == 2, p.shelf())


def owned(p):
    p.works("package", "own", "effects")
    mine = far(p.game / "packages" / "effects")
    expect("the copy is there", (mine / "package.toml").is_file())
    longest = max(len(str(f)) - 4 for f in mine.rglob("*"))
    say(f"         the longest path of the copy has {longest} characters")
    text = mine / "README.md"
    published = text.read_bytes()
    text.write_text("mine\n", "utf8")
    p.works("package", "list")
    p.refuses("package", "own", "effects", "--back", says="would lose your changes")
    expect("the changed copy is still there", text.read_text("utf8") == "mine\n")
    text.write_bytes(published)
    p.works("package", "own", "effects", "--back")
    expect("the unchanged copy is gone", not mine.exists())
    p.works("check")


def locked(p):
    p.new()
    before = p.texts()
    say("--- another program has game.toml for itself")
    with Hold(p.game / "game.toml"):
        p.refuses("package", "add", "platformer", NEW, says="game.toml cannot be read")
    expect("nothing was changed", p.texts() == before)
    say("--- another program reads game.toml and does not let it be replaced")
    with Hold(p.game / "game.toml", SHARE_READ):
        p.refuses("package", "add", "platformer", NEW, says="Saved: nothing")
    expect("nothing was changed", p.texts() == before, p.texts())
    say("--- game.toml is write-protected")
    os.chmod(p.game / "game.toml", stat.S_IREAD)
    p.refuses("package", "add", "platformer", NEW, says="game.toml")
    os.chmod(p.game / "game.toml", stat.S_IREAD | stat.S_IWRITE)
    expect("nothing was changed", p.texts() == before, p.texts())
    p.works("package", "add", "platformer", NEW)
    say("--- a program that has a file of the package open does not stop its removal from the game")
    (folder,) = p.shelf()
    used = p.store / folder / "package.toml"
    with Hold(used, SHARE_READ):
        p.works("package", "remove", "platformer")
        text = p.works("package", "clean", "--apply")
        expect("clean says who is in the way", "another program uses it" in text and p.shelf() == [folder], text)
    p.works("package", "clean", "--apply")
    expect("and deletes it afterwards", p.shelf() == [] and p.leftovers() == [], (p.shelf(), p.leftovers()))


def scanned(p):
    p.new()
    scanner = Scanner(p.store)
    scanner.start()
    p.works("package", "add", "platformer", NEW)
    p.works("package", "add", "effects", NEW)
    seen = scanner.stop()
    expect("a virus scanner looked into new files", seen > 0)
    say(f"         {seen} files were held for a moment")
    expect("nothing is left over", p.leftovers() == [], p.leftovers())
    p.works("package", "fetch", NEW)


def edited(p):
    p.new()
    steps = p.game.parent / "steps.json"
    steps.write_text(json.dumps([{"settle": 60}, {"wait": 100_000_000}]), "utf8")
    editor = p.begin("edit", "--no-gpu", "--script", str(steps))
    end = time.monotonic() + 120
    while not (p.game / "cache/dev.json").exists() and editor.poll() is None and time.monotonic() < end:
        time.sleep(0.1)
    try:
        expect("the editor is open", editor.poll() is None)
        before = p.texts()
        code, said = p.ask("package", "add", "platformer", NEW)
        asked = code == 3 and '"waiting"' in said and p.texts() == before
        expect("without a terminal it asks in the editor first and ends with 3", asked, f"exit code {code}: {said}")
        p.env["SKALD_ASKED"] = "1"
        p.works("package", "add", "platformer", NEW)
        expect("after a yes it is added", p.texts() != before)
        time.sleep(3)
        p.works("package", "remove", "platformer")
        expect("the editor still runs", editor.poll() is None)
    finally:
        editor.kill()
        editor.wait()


def at_once(p):
    others = [Place(p.local, p.game.with_name(f"together_{n}")) for n in range(3)]
    for o in others:
        o.new()
        o.old()
    running = [(o, o.begin("package", "fetch", NEW)) for o in others]
    for o, program in running:
        code, text = o.end(program)
        expect(f"{o.game.name} has its package", code == 0, text[-1500:])
    expect("it was put there once", len(p.shelf()) == 1 and p.leftovers() == [], (p.shelf(), p.leftovers()))


def padded(path, length):
    more = length - len(str(path)) - 1
    while more > 100:
        path /= "a folder with a long name ".ljust(80, "o")
        more = length - len(str(path)) - 1
    return path / ("l" * max(more, 1))


def main():
    sys.stdout.reconfigure(encoding="utf8")
    base = Path(tempfile.mkdtemp(prefix="skald "))
    plain = lambda name: Place(base / name / "Jürgen Groß" / "Local", base / name / "My games äöü" / "Village")
    long = Place(padded(base / "long", 200), padded(base / "games", 225))
    say(f"the program: {SKALD}\n{subprocess.run([SKALD, '--version'], capture_output=True, text=True).stdout}")
    trials = [
        ("add and remove, with spaces and umlauts", there_and_back, plain("a")),
        ("update", updated, plain("b")),
        ("own copy", owned, None),
        ("long names: add and remove", there_and_back, long),
        ("long names: update", updated, Place(long.local.with_name("m" * 40), long.game.with_name("n" * 40))),
        ("long names: own copy", owned, None),
        ("locked files", locked, plain("c")),
        ("a virus scanner", scanned, plain("d")),
        ("the editor is open", edited, plain("e")),
        ("three games at once", at_once, plain("f")),
    ]
    last = None
    for name, trial, place in trials:
        say(f"\n=== {name}")
        last = place or last
        try:
            trial(last)
        except Exception as e:
            expect(name, False, f"{type(e).__name__}: {e}")
    shutil.rmtree(far(base), ignore_errors=True)
    say(f"\n{len(wrong)} wrong" + "".join(f"\n- {w}" for w in wrong))
    sys.exit(bool(wrong))


main()
