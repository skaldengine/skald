import functools, http.server, json, os, shutil, sys, tempfile, threading, time
from pathlib import Path

import kept
import look
import watch
from kept import READ, READY, TOLD, UNDER, WRITE, asked, begin
from watch import Tab, tell

NOTE = "return document.getElementById('note').textContent"
OFFERED = "const d = document.getElementById('download'); return d.hidden ? '' : d.href"
PLAY = "return !document.getElementById('play').hidden"
RESCUE = "return !document.getElementById('rescue').hidden"
MORE = "store.mark += 1 return store.mark"
LATER = "store.mark = 1000 require('skald/save').write('two', { name = 'In the storm' }) return store.mark"
SAVED = "local all = {} for _, s in require('skald/save').list() do table.insert(all, s.name) end " \
    "return `{store.mark} {table.concat(all, ', ')}`"
CAVE = "return `{store.caves or 0} {world.scene}`"
NO_CARD = ["--disable-features=WebGPU,WebGPUService", "--disable-blink-features=WebGPU"]
NO_WEBGPU = "delete Navigator.prototype.gpu"
ELSEWHERE = "game.test"


class Way:
    now = None
    free = threading.Event()

    @classmethod
    def go(cls, way):
        cls.free.set()
        cls.free = threading.Event()
        cls.now = way


class Server(look.Quiet):
    def do_GET(self):
        way, free = Way.now, Way.free
        cave, start = "/scene-cave" in self.path, self.path.endswith("/start.js")
        if (way == "missing" and cave) or (way == "no player" and start):
            return self.send_error(404)
        if way == "damaged" and self.path.endswith("/program.bin"):
            return self.answer(b"This is no program")
        if way == "silent" and cave:
            self.send_response(200)
            self.end_headers()
            self.wfile.flush()
            return free.wait(300)
        if way == "late" and cave:
            free.wait(300)
        try:
            super().do_GET()
        except ConnectionError:
            pass

    def answer(self, text):
        self.send_response(200)
        self.send_header("Content-Length", str(len(text)))
        self.end_headers()
        self.wfile.write(text)


class Page(Tab):
    def __init__(self, url, flags, files, before=""):
        super().__init__("about:blank", flags)
        self.files = Path(tempfile.mkdtemp(dir=files))
        self.cdp("Browser.setDownloadBehavior", behavior="allow", downloadPath=str(self.files))
        self.cdp("Page.addScriptToEvaluateOnNewDocument", source=before)
        self.ask("url", {"url": url})

    def cdp(self, cmd, **params):
        return self.ask("goog/cdp/execute", {"cmd": cmd, "params": params})

    def wait(self, act, right, secs=60):
        end = time.time() + secs
        while True:
            now = act()
            if right(now) or time.time() > end:
                return now
            time.sleep(0.5)

    def said(self, right, secs=60):
        return self.wait(lambda: self.run(TOLD), right, secs)

    def bring(self, path):
        found = self.ask("element", {"using": "css selector", "value": "#file"})
        self.ask(f"element/{next(iter(found.values()))}/value", {"text": str(path)})

    def bring_and_begin(self, path):
        self.run("window.before = true")
        self.bring(path)
        self.wait(lambda: self.run("return !window.before"), bool)
        return begin(self)

    def again(self):
        self.ask("refresh", {})
        return begin(self)

    def to_file(self, button):
        self.click(button)
        new = self.wait(lambda: list(self.files.glob("*.json")), bool, 30)
        return new[0] if new else None


def files_go_round(base, files):
    with Page(base, look.WAYS[0], files) as one:
        begin(one)
        asked(one, WRITE)
        time.sleep(3)
        one.ask("refresh", {})
        one.wait(lambda: one.run(READY), bool)
        file = one.to_file("#keep")
        tell("The saved games go into a file", file is not None, f"{file and (file.name, file.stat().st_size)}")
    if not file:
        return
    with Page(base, look.WAYS[0], files) as other:
        other.wait(lambda: other.run(READY), bool)
        before = other.run("return document.getElementById('keep').disabled")
        strange = files / "strange.json"
        strange.write_text('{"kind": "skald saves 1", "game": "another", "files": []}', "utf8")
        other.bring(strange)
        said = other.said(bool, 20)
        tell("A file of another game is refused", "no saved games of this game" in said, f"it says: {said}")
        other.bring_and_begin(file)
        now = asked(other, READ)
        fine = before and "7 By the mill" in now and "save:" in now
        tell("Another browser goes on from the file", fine, f"nothing there before: {before}, then: {now}")
        asked(other, MORE)
        other.again()
        now = asked(other, READ)
        tell("The last moment before a reload is saved, too", now.startswith("8 "), now)


def full(base, files):
    origin = base.split("/skald/")[0]
    with Page(base, look.WAYS[0], files) as tab:
        begin(tab)
        asked(tab, WRITE)
        time.sleep(3)
        tab.cdp("Storage.overrideQuotaForOrigin", origin=origin, quotaSize=1)
        said = tab.wait(lambda: asked(tab, MORE) and tab.run(TOLD), bool, 90)
        tell("Full storage is told", "no room left" in said and "file" in said, f"it says: {said}")
        asked(tab, LATER)
        time.sleep(2)
        tab.page("full_storage")
        before = tab.seen()["pictures"]
        file = tab.run(RESCUE) and tab.to_file("#rescue")
        time.sleep(2)
        seen = tab.seen()
        fine = file and seen["pictures"] > before and not seen.get("error")
        tell("The game goes on, and a button keeps the saves as a file", fine, f"{file and file.name}, {seen}")
        tab.again()
        old = asked(tab, SAVED)
        fine = "By the mill" in old and "storm" not in old and 7 <= float(old.split()[0]) < 1000
        tell("What was saved before is still there after a reload", fine, old)
        if not file:
            return
        tab.ask("refresh", {})
        tab.wait(lambda: tab.run(READY), bool)
        tab.bring(file)
        said = tab.said(bool, 30)
        tell("A file that does not fit in is refused", "no room left" in said, f"it says: {said}")
        tab.again()
        now = asked(tab, SAVED)
        tell("The refused file has changed nothing", now == old, now)
        asked(tab, LATER)
        said = tab.said(bool, 90)
        tab.cdp("Storage.overrideQuotaForOrigin", origin=origin)
        gone = tab.said(lambda text: not text, 90)
        tab.again()
        now = asked(tab, SAVED)
        fine = "no room left" in said and not gone and "1000" in now and "storm" in now
        tell("With room again everything is saved by itself", fine, f"the message is gone: {not gone}, then: {now}")
    with Page(base, look.WAYS[0], files) as other:
        other.wait(lambda: other.run(READY), bool)
        other.bring_and_begin(file)
        now = asked(other, SAVED)
        tell("The file from the full browser has everything", "1000" in now and "storm" in now, now)


def packs(base, files):
    Way.go("late")
    with Page(base, look.WAYS[0], files) as tab:
        begin(tab, 1)
        asked(tab, WRITE)
        asked(tab, "world:load('cave')")
        said = tab.said(bool, 20)
        time.sleep(2)
        still = asked(tab, CAVE)
        tab.page("late_scene")
        tell("A scene whose pack is late waits", said == "Loading …" and still == "0 start", f"{said}, {still}")
        Way.go("missing")
        for way, word in (("missing", "404"), ("silent", "sends nothing")):
            Way.go(way)
            tab.cdp("Network.clearBrowserCache")
            tab.ask("refresh", {})
            begin(tab)
            asked(tab, "world:load('cave')")
            said = tab.said(lambda text: word in text, 60)
            seen = tab.seen()
            fine = word in said and "tries again" in said and not seen.get("error")
            tab.page(f"{way}_scene")
            tell(f"A pack that does not come ({way})", fine, f"it says: {said}")
            Way.go(None)
            now = tab.wait(lambda: asked(tab, CAVE), lambda text: text.endswith("cave"), 60)
            gone = tab.said(lambda text: not text, 10)
            fine = now.endswith("cave") and not gone and asked(tab, "return store.mark") == "7"
            tell("The game goes on when it is there", fine, f"{now}, message: {gone or 'none'}")
        tab.run("window.seen.pictures = 0")
        seen = tab.until(lambda s: s["pictures"] > 5)
        tell("The late scene is drawn", seen["pictures"] > 5 and not seen.get("error"), str(seen))


def refused(name, url, flags, files, word, before=""):
    with Page(url, flags, files, before) as tab:
        said = tab.wait(lambda: tab.run(NOTE), lambda text: "…" not in text, 60)
        tab.page(name.replace(" ", "_"))
        play, offered = tab.run(PLAY), tab.run(OFFERED)
        fine = word in said and not play and offered.startswith("https://")
        tell(f"The page {name}", fine, f"it says: {said} Download: {offered}")


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as top, tempfile.TemporaryDirectory() as files:
        shutil.copytree(look.FOLDER, Path(top) / UNDER)
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Server, directory=top))
        server.daemon_threads = True
        threading.Thread(target=server.serve_forever, daemon=True).start()
        rest = f"{server.server_port}/{UNDER}/"
        base, files = f"http://localhost:{rest}", Path(files)
        if kept.works(base):
            for act in (files_go_round, full, packs):
                act(base, files)
        else:
            tell("The page of skald build --web plays", False, "no way to draw worked, see above")
        way = look.WAYS[0]
        Way.go(None)
        refused("without WebGPU", base, way, files, "no WebGPU. Update the browser", NO_WEBGPU)
        refused("without a graphics card", base, NO_CARD, files, "Turn on graphics acceleration")
        there = [f"--host-resolver-rules=MAP {ELSEWHERE} 127.0.0.1"]
        refused("without https", f"http://{ELSEWHERE}:{rest}", [*way, *there], files, "https://")
        refused("as a file", (Path(top) / UNDER / "index.html").as_uri(), way, files, "skald play --web")
        Way.go("no player")
        refused("without its player", base, way, files, "load the page again")
        Way.go("damaged")
        refused("with a damaged program", base, way, files, "cannot read the program of the game")
        Way.go(None)
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### When something goes wrong", *(n[1] for n in watch.NOTES), ""]))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
