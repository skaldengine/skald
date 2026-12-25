"""Opens the page of the spike in Chrome without a window and looks at it: python3 tests/web/look.py FOLDER"""

import base64, functools, http.server, json, os, sys, threading, time, urllib.error, urllib.request
from pathlib import Path

FOLDER = Path(sys.argv[1]).resolve()
OUT = Path("cache/web")
DRIVER = "http://127.0.0.1:9515"
WANTED = [51, 153, 255]
ALWAYS = ["--headless=new", "--no-sandbox", "--window-size=640,480", "--force-color-profile=srgb"]
SOFT = ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-webgpu-adapter=swiftshader"]
VULKAN = ["--enable-features=Vulkan", "--use-vulkan=swiftshader"]
WAYS = [
    [*SOFT, *VULKAN, "--use-angle=swiftshader"],
    [*SOFT, *VULKAN, "--use-angle=vulkan", "--disable-vulkan-surface"],
    [*SOFT, *VULKAN, "--use-angle=vulkan"],
    [*SOFT, *VULKAN, "--disable-vulkan-surface"],
]
PIXEL = """
const [png, x, y, done] = arguments;
const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
createImageBitmap(new Blob([bytes], { type: "image/png" })).then((picture) => {
  const flat = new OffscreenCanvas(picture.width, picture.height).getContext("2d");
  flat.drawImage(picture, 0, 0);
  done([...flat.getImageData(x, y, 1, 1).data]);
}, (e) => done(String(e)));
"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


def ask(method, path, body=None):
    data = json.dumps(body or {}).encode() if method == "POST" else None
    head = {"Content-Type": "application/json"}
    request = urllib.request.Request(DRIVER + path, data, head, method=method)
    try:
        return json.load(urllib.request.urlopen(request, timeout=300))["value"]
    except urllib.error.HTTPError as e:
        sys.exit(f"{method} {path}: {e.read().decode()[:2000]}")


def visit(url, way):
    options = {"args": ALWAYS + way}
    caps = {"browserName": "chrome", "goog:chromeOptions": options, "goog:loggingPrefs": {"browser": "ALL"}}
    session = ask("POST", "/session", {"capabilities": {"alwaysMatch": caps}})
    base = f"/session/{session['sessionId']}"
    try:
        ask("POST", f"{base}/url", {"url": url})
        for _ in range(240):
            seen = ask("POST", f"{base}/execute/sync", {"script": "return window.seen ?? null", "args": []})
            if seen and (seen.get("error") or seen["stage"] == "done"):
                break
            time.sleep(0.5)
        time.sleep(0.5)
        png = ask("GET", f"{base}/screenshot")
        pixel = ask("POST", f"{base}/execute/async", {"script": PIXEL, "args": [png, 160, 100]})
        console = [f"{e['level']}: {e['message']}" for e in ask("POST", f"{base}/se/log", {"type": "browser"})]
        got = {"browser": session["capabilities"]["browserVersion"], "seen": seen, "pixel": pixel, "console": console}
        return got, png
    finally:
        ask("DELETE", base)


def like(pixel):
    return isinstance(pixel, list) and all(abs(a - b) <= 2 for a, b in zip(pixel, WANTED))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    serve = functools.partial(Quiet, directory=str(FOLDER))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), serve)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{server.server_port}/index.html"
    found = []
    for way in WAYS:
        got, png = visit(url, way)
        near = like(got["pixel"]) and like((got["seen"] or {}).get("read"))
        errors = [c for c in got["console"] if c.startswith("SEVERE")]
        got |= {"flags": way, "yes": bool(near and not errors and got["seen"] and got["seen"]["stage"] == "done")}
        found.append(got)
        (OUT / f"look{len(found)}.png").write_bytes(base64.b64decode(png))
        print(json.dumps(got, indent=1), flush=True)
        if got["yes"]:
            break
    (OUT / "look.json").write_text(json.dumps(found, indent=1), "utf8")
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("### In Chrome\n```json\n" + json.dumps(found[-1], indent=1) + "\n```\n")
    if not found[-1]["yes"]:
        sys.exit(f"The middle of the picture should be {WANTED}, or something else went wrong, see above")


main()
