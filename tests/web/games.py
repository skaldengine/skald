import functools, http.server, os, sys, tempfile, threading, time
from pathlib import Path

import look
import watch
from kept import READY, asked, begin
from thumb import Phone
from trouble import Page
from watch import tell

CARDS = "return [...document.querySelectorAll('.game')].map((a) => [a.querySelector('h2').textContent, " \
    "a.querySelector('.size').textContent, a.getAttribute('href'), a.querySelector('img').naturalWidth])"
WIDE = "return document.documentElement.scrollWidth <= innerWidth"
RUN = "for (let k = 0; k < 600; k++) window.stage.step(1 / 60)"
DONE = "return store._test and `{store._test.ok} {store._test.text or store._test.msg or ''}`"


def overview(base, files):
    with Page(base, look.WAYS[0], files) as tab:
        cards = tab.run(CARDS)
        fine = [c[0] for c in cards] == ["Meadow", "Jumper"] and all(c[3] > 0 and "MB" in c[1] for c in cards)
        tell("The overview shows every game with its picture and size", fine and tab.run(WIDE), str(cards))
        tab.page("overview")
        for title, _, link, _ in cards:
            tab.ask("url", {"url": base})
            tab.click(f'.game[href="{link}"]')
            now = tab.run("return [document.title, location.pathname]")
            tell(f"Its link opens {title}", now == [title, f"/{link}"], str(now))
        bad = [c for c in tab.console() if c.startswith("SEVERE") and "favicon" not in c]
        tell("No errors on the overview", not bad, str(bad))
    with Phone(base, files) as tab:
        time.sleep(1)
        tab.page("overview_phone")
        tell("The overview fits on a phone", tab.run(WIDE), "nothing sticks out")


def jumper(base, files):
    with Page(f"{base}jumper/", look.WAYS[0], files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        tab.page("jumper_cover")
        seen = begin(tab)
        tell("Jumper plays on a computer", seen["pictures"] > 10 and not seen.get("error"), str(seen))
        time.sleep(4)
        before = tab.hero()
        tab.key("d", True)
        now = tab.wait(tab.hero, lambda p: p[0] - before[0] > 3, 40)
        tab.page("jumper_computer")
        tab.key("d", False)
        time.sleep(1)
        here = tab.hero()
        tab.key(" ", True)
        up = tab.wait(tab.hero, lambda p: p[1] - here[1] > 0.6, 20)
        tab.key(" ", False)
        fine = now[0] - before[0] > 3 and up[1] - here[1] > 0.6
        tell("Its keys run and jump", fine, f"from {before} to {now}, up from {here} to {up}")
        seen = tab.until(lambda s: s.get("heard", 0) > 0.001, 20)
        tell("Jumper has sound", seen.get("heard", 0) > 0.001, f"loudest {seen.get('heard')}")
        thumbs = tab.run("return document.documentElement.classList.contains('thumbs')")
        tell("There are no buttons on a computer", not thumbs, str(thumbs))
        tab.run("window.stage.bot('finish')")
        said, end = "nil", time.time() + 240
        while said == "nil" and time.time() < end:
            tab.run(RUN)
            said = asked(tab, DONE)
        tell("The bot gets through Jumper in the browser", said.startswith("true"), said)
        bad = [c for c in tab.console() if c.startswith("SEVERE")] or tab.seen().get("error")
        tell("No errors in Jumper", not bad, f"{bad or 'nothing on the console'}")


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(look.Quiet, directory=look.FOLDER))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://localhost:{server.server_port}/"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        overview(base, Path(files))
        jumper(base, Path(files))
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### The overview, and Jumper on a computer", *(n[1] for n in watch.NOTES), ""]))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
