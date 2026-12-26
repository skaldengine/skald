import base64, functools, http.server, io, json, os, re, shutil, sys, tempfile, threading, time
from pathlib import Path

import numpy
from PIL import Image

import look

OUT = Path("cache/web/chrome")
UNDER = "skald/play"
SIZE = (960, 540)
PATIENCE = 90
HERO = "local p = world:find('hero').pos return `{p.x} {p.y}`"
SHOT = """
const done = arguments[arguments.length - 1];
const canvas = document.getElementById("canvas");
requestAnimationFrame(() => canvas.toBlob((blob) => {
  const reader = new FileReader();
  reader.onload = () => done(reader.result.split(",")[1]);
  reader.readAsDataURL(blob);
}, "image/png"));
"""
NOTES = []


class Tab:
    def __init__(self, url, flags):
        args = ["--headless=new", "--no-sandbox", f"--window-size={SIZE[0]},{SIZE[1] + 160}", *flags]
        args += ["--force-color-profile=srgb"]
        caps = {"browserName": "chrome", "goog:chromeOptions": {"args": args}, "goog:loggingPrefs": {"browser": "ALL"}}
        session = look.ask("POST", "/session", {"capabilities": {"alwaysMatch": caps}})
        self.base = f"/session/{session['sessionId']}"
        self.ask("url", {"url": url})

    def __enter__(self):
        return self

    def __exit__(self, *_):
        look.ask("DELETE", self.base)

    def ask(self, path, body):
        return look.ask("POST", f"{self.base}/{path}", body)

    def run(self, script, *args, way="sync"):
        return self.ask(f"execute/{way}", {"script": script, "args": args})

    def seen(self):
        return self.run("return window.seen ?? {}")

    def until(self, right, secs=PATIENCE):
        end = time.time() + secs
        while time.time() < end:
            seen = self.seen()
            if seen.get("error") or right(seen):
                return seen
            time.sleep(0.3)
        return self.seen()

    def page(self, name):
        for last in (False, False, True):
            try:
                picture = look.ask("GET", f"{self.base}/screenshot")
                break
            except SystemExit:
                if last:
                    raise
        (OUT / f"{name}.png").write_bytes(base64.b64decode(picture))

    def canvas(self):
        return Image.open(io.BytesIO(base64.b64decode(self.run(SHOT, way="async")))).convert("RGB")

    def key(self, code, down):
        act = {"type": "keyDown" if down else "keyUp", "value": code}
        self.ask("actions", {"actions": [{"type": "key", "id": "keys", "actions": [act]}]})

    def click(self, css):
        found = self.ask("element", {"using": "css selector", "value": css})
        self.ask(f"element/{next(iter(found.values()))}/click", {})

    def opened(self, css):
        own = look.ask("GET", f"{self.base}/window")
        self.click(css)
        new = [w for w in look.ask("GET", f"{self.base}/window/handles") if w != own]
        if not new:
            return ""
        self.ask("window", {"handle": new[0]})
        text = self.run("return document.contentType + ' ' + document.body.innerText")
        look.ask("DELETE", f"{self.base}/window")
        self.ask("window", {"handle": own})
        return text

    def hero(self):
        said = self.run("return window.stage.ask(arguments[0])", HERO)
        return [float(n) for n in re.findall(r"-?\d+\.?\d*(?:e-?\d+)?", said)][:2]

    def console(self):
        return [f"{e['level']}: {e['message']}" for e in self.ask("se/log", {"type": "browser"})]


def tell(name, fine, text):
    NOTES.append((fine, f"- {name}: {'ok' if fine else 'FAILED'}, {text}"))
    print(NOTES[-1][1], flush=True)


def recorded(base, number, native):
    for way in list(look.WAYS):
        with Tab(f"{base}?picture={number}", way) as tab:
            seen = tab.until(lambda s: s.get("stage") == "done")
            print(json.dumps({"flags": way, "seen": seen, "console": tab.console()}, indent=1), flush=True)
            if seen.get("stage") != "done" or seen.get("error"):
                continue
            mine = tab.canvas()
            mine.save(OUT / f"picture_{number}.png")
            if mine.getcolors(1):
                print("The card in software drew nothing this way, on to the next.", flush=True)
                continue
            look.WAYS = [way]
            both = [numpy.asarray(i, dtype=int) for i in (mine, Image.open(native).convert("RGB"))]
            apart = abs(both[0] - both[1])
            other = 100 * (apart.max(2) > 8).mean()
            text = f"{other:.2f} % of the points differ from the native picture, by at most {apart.max()} of 255"
            return tell(f"Picture {number} in Chrome", other <= 0.5, f"{text}, {seen['note']}")
    tell(f"Picture {number} in Chrome", False, "no way to draw worked")


def played(base):
    with Tab(base, look.WAYS[0]) as tab:
        seen = tab.until(lambda s: s.get("stage") == "ready")
        tab.page("cover")
        if seen.get("stage") != "ready" or seen.get("error"):
            print(json.dumps({"seen": seen, "console": tab.console()}, indent=1))
            return tell("The game loads", False, str(seen))
        parts = ", ".join(f"{seen[k + '_ms']:.0f} ms {k}" for k in ("load", "open", "warm"))
        tell("The game loads", True, parts)
        tab.click("#play")
        tab.until(lambda s: s["pictures"] > 30)
        time.sleep(4)
        far = 0
        for key in "ad":
            before = tab.hero()
            tab.key(key, True)
            end = time.time() + 20
            while time.time() < end and far < 1:
                time.sleep(0.5)
                now = tab.hero()
                far = max(far, abs(now[0] - before[0]) + abs(now[1] - before[1]))
            tab.key(key, False)
        tell("Keys move the hero", far >= 1, f"{far:.2f} metres")
        tab.key(" ", True)
        tab.key(" ", False)
        time.sleep(1)
        tab.page("played")
        seen = tab.until(lambda s: s.get("heard", 0) > 0.001, 20)
        tell("There is sound after the click", seen.get("heard", 0) > 0.001, f"loudest {seen.get('heard')}")
        parts = {k: round(seen[k], 1) for k in ("step_ms", "draw_ms", "sound_ms", "per_second") if k in seen}
        console = tab.console()
        print(json.dumps({"seen": seen, "console": console}, indent=1), flush=True)
        bad = [c for c in console if c.startswith("SEVERE")] or seen.get("error")
        tell("No errors", not bad, f"{seen.get('note')}, {parts}, {bad or 'nothing on the console'}")
        colours = len(tab.canvas().getcolors(1 << 24))
        tell("There is a picture", colours > 1000, f"{colours} colours")


def refused(base):
    with Tab(base, ["--disable-features=WebGPU,WebGPUService", "--disable-blink-features=WebGPU"]) as tab:
        seen = tab.until(lambda s: s.get("stage") == "ready", 30)
        said = tab.run("return document.getElementById('note').textContent")
        tab.page("without_webgpu")
        tell("Without WebGPU", "WebGPU" in said and bool(seen.get("error")), f"the page says: {said}")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    natives = [Path(p) for p in sys.argv[2:]]
    with tempfile.TemporaryDirectory() as top:
        shutil.copytree(look.FOLDER, Path(top) / UNDER)
        serve = functools.partial(look.Quiet, directory=top)
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), serve)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = f"http://localhost:{server.server_port}/{UNDER}/"
        for p in natives:
            recorded(base, p.stem, p)
        played(base)
        refused(base)
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### In Chrome", *(n[1] for n in NOTES), ""]))
    sys.exit(not all(n[0] for n in NOTES))


if __name__ == "__main__":
    main()
