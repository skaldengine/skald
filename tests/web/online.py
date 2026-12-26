import functools, http.server, json, os, re, sys, tempfile, threading, time
from pathlib import Path

import look
import watch
from kept import ICON, READ, READY, WRITE, asked, begin, licences
from trouble import MORE, Page
from watch import tell

OLD, NEW = (Path(p).resolve() for p in sys.argv[1:3])
PLAYER = re.search(r"player-[0-9a-f]+/start\.js", (NEW / "meadow/index.html").read_text("utf8"))[0]
IS_NEW = f"return document.scripts[1].src.endsWith('{PLAYER}')"
LIST = "const done = arguments[arguments.length - 1]; fetch(document.documentElement.dataset.game)" \
    ".then((a) => a.json()).then((g) => done(g.saves))"


class Server(look.Quiet):
    top = OLD
    missed = []

    def translate_path(self, path):
        self.directory = str(Server.top)
        return super().translate_path(path.removeprefix("/play"))

    def end_headers(self):
        self.send_header("Cache-Control", "max-age=600")
        super().end_headers()

    def send_error(self, code, *more):
        Server.missed.append(f"{code} {self.path}")
        super().send_error(code, *more)


def visitor(base, files):
    with Page(base, look.WAYS[0], files) as tab:
        seen = begin(tab)
        tell("The page that is online now plays", seen["pictures"] > 10 and not seen.get("error"), str(seen))
        asked(tab, WRITE)
        time.sleep(3)
        Server.top = NEW
        tab.ask("url", {"url": base})
        print("Console of the page that is online now:", tab.console(), flush=True)
        seen = begin(tab)
        fine = seen["pictures"] > 10 and not seen.get("error")
        tell("Who comes back at once plays, too", fine, f"the new page: {tab.run(IS_NEW)}, {seen.get('error')}")
        tab.ask("refresh", {})
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        tab.page("cover")
        keys = tab.run("return document.getElementById('keys').innerText")
        tell("The new page shows its keys", tab.run(IS_NEW) and "walk" in keys, " ".join(keys.split()))
        licences(tab)
        saves = tab.run(LIST, way="async")
        tell("Saved games have a name that stays", saves == "meadow-online", saves)
        begin(tab)
        now = asked(tab, READ)
        tell("What the page before has saved is there", "7 By the mill" in now, now)
        before = tab.hero()
        far = 0
        for key in "da":
            tab.key(key, True)
            now = tab.wait(tab.hero, lambda p: abs(p[0] - before[0]) + abs(p[1] - before[1]) > 1, 30)
            tab.key(key, False)
            far = max(far, abs(now[0] - before[0]) + abs(now[1] - before[1]))
        tab.page("played")
        tell("Keys move the hero", far > 1, f"{far:.1f} metres")
        tab.again()
        now = asked(tab, READ)
        tell("Saved games are there after a reload", "7 By the mill" in now, now)
        asked(tab, MORE)
        tab.ask("refresh", {})
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        file = tab.to_file("#keep")
        tell("They go into a file", bool(file), file and file.name)
        console = tab.console()
        tell("The console is empty", not console, str(console))
        return file


def other(base, files, file):
    with Page(base, look.WAYS[0], files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        tab.bring_and_begin(file)
        now = asked(tab, READ)
        tell("Another browser loads the file", "8 By the mill" in now, now)
        console = tab.console()
        tell("Its console is empty, too", not console, str(console))


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Server, directory=str(OLD)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://localhost:{server.server_port}/play/meadow/"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        if file := visitor(base, Path(files)):
            other(base, Path(files), file)
    missed = [m for m in Server.missed if m != f"404 {ICON}"]
    tell("No file was missing", not missed, json.dumps(missed))
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### The new page of Meadow", *(n[1] for n in watch.NOTES), ""]))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
