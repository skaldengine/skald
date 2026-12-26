import functools, http.server, json, os, shutil, sys, tempfile, threading, time
from pathlib import Path

import look
import watch
from watch import Tab, tell

UNDER = "skald/kept"
READY = "return document.getElementById('note').hidden && !document.getElementById('play').hidden"
TOLD = "const t = document.getElementById('told'); return t.hidden ? '' : document.getElementById('said').textContent"
WRITE = "store.mark = 7 require('skald/save').write('one', { name = 'By the mill' }) return 1"
READ = "local save = require('skald/save') local s = save.list()[1] " \
    "return `{store.mark} {s and s.name} {s and s.scene} {s and save.picture(s.slot)}`"
LICENCES = "#licences a"
ICON = "/favicon.ico"
SCRIPTS = "return [document.scripts.length, document.title, document.querySelector('h1').textContent]"
SIZES = "return performance.getEntriesByType('resource').map((r) => [r.name.split('/').pop(), r.encodedBodySize])"


def asked(tab, code):
    return str(tab.run("return window.stage.ask(arguments[0])", code))


def begin(tab, pictures=10):
    seen = tab.until(lambda s: s.get("stage") == "ready")
    if seen.get("stage") != "ready" or seen.get("error"):
        return seen
    tab.click("#play")
    return tab.until(lambda s: s["pictures"] > pictures)


def licences(tab):
    text = tab.opened(LICENCES)
    said, end = tab.console(), time.time() + 5
    while not any(ICON in c for c in said) and time.time() < end:
        time.sleep(0.5)
        said += tab.console()
    bad = [c for c in said if c.startswith("SEVERE") and ICON not in c]
    fine = text.startswith("text/plain") and len(text) > 500_000 and "Sébastien Crozet" in text and not bad
    tell("The page links the licences of the engine", fine, f"{len(text)} letters, {text[:60]!r}, {bad}")


def works(base):
    for way in list(look.WAYS):
        with Tab(base, way) as tab:
            seen = begin(tab)
            good = seen.get("pictures", 0) > 10 and not seen.get("error")
            print(json.dumps({"flags": way, "seen": seen, "console": tab.console()}, indent=1), flush=True)
            if good:
                look.WAYS = [way]
                return True
    return False


def kept(base):
    with Tab(base, look.WAYS[0]) as tab:
        tab.until(lambda s: s.get("stage") == "ready")
        scripts, title, head = tab.run(SCRIPTS)
        text = f"{scripts} scripts on the page, both ours, the title is {title}"
        tell("A title with a script in it is only text", scripts == 2 and "<script>" in title and title == head, text)
        tell("The page is ready to play", tab.run(READY), "the button is there")
        sizes = dict(tab.run(SIZES))
        whole = sum(sizes.values())
        tell("The first picture needs less than 15 MB", 0 < whole < 15e6, f"{whole / 1e6:.1f} MB, {sizes}")
        tab.page("page_of_the_build")
        licences(tab)
        begin(tab)
        asked(tab, WRITE)
        time.sleep(3)
        before = asked(tab, READ)
        with_other(tab, base)
        tab.ask("refresh", {})
        begin(tab)
        after = asked(tab, READ)
        tell("The game is saved over a reload", "7 By the mill" in after, f"before {before}, after {after}")
        seen, console = tab.seen(), tab.console()
        bad = [c for c in console if c.startswith("SEVERE")] or seen.get("error")
        print(json.dumps({"seen": seen, "console": console}, indent=1), flush=True)
        tell("No errors on the finished page", not bad, f"{bad or 'nothing on the console'}")


def with_other(tab, base):
    own = look.ask("GET", f"{tab.base}/window")
    other = tab.ask("window/new", {"type": "tab"})["handle"]
    tab.ask("window", {"handle": other})
    tab.ask("url", {"url": base})
    tab.until(lambda s: s.get("stage") == "ready")
    said = tab.run(TOLD)
    tell("A second tab says that it saves nothing", "another tab" in said, f"it says: {said}")
    look.ask("DELETE", f"{tab.base}/window")
    tab.ask("window", {"handle": own})


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as top:
        shutil.copytree(look.FOLDER, Path(top) / UNDER)
        serve = functools.partial(look.Quiet, directory=top)
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), serve)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = f"http://localhost:{server.server_port}/{UNDER}/"
        if works(base):
            kept(base)
        else:
            tell("The page of skald build --web plays", False, "no way to draw worked, see above")
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### The page of `skald build --web`", *(n[1] for n in watch.NOTES), ""]))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
