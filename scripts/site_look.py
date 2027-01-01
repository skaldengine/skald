"""Looks at the website in real browsers: python scripts/site_look.py [ADDRESS or FOLDER] [--out DIR]

Without an address it takes site/dist. Needs playwright and its browsers.
Writes report.md and pictures to --out and exits with 1 when something is wrong."""

import argparse
import concurrent.futures
import functools
import http.server
import re
import sys
import threading
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MEASURE = Path(__file__).with_suffix(".js").read_text("utf8")
BROWSERS = ("chromium", "firefox", "webkit")
SIZES = {"desktop": (1440, 900), "phone": (390, 844)}
SHOWN = ("index", "docs/getting-started", "docs/first-game-editor", "docs/editor", "docs/browser", "404")
SPEEDS = {"fast": None, "phone on slow 4G": (1.6e6 / 8, 150)}
PUBLISHED = "https://skaldengine.dev/"
MOST_MOVED = 0.1
TALLEST = 15000
TIMES = """() => new Promise((done) => {
  const seen = { largest: 0, moved: 0, movers: [] };
  const tag = (n) => n?.tagName ?? n?.parentElement?.tagName ?? "?";
  const name = (n) => `${tag(n)} ${(n?.textContent ?? "").trim().slice(0, 30)}`;
  const watch = (type, act) =>
    new PerformanceObserver((list) => list.getEntries().forEach(act)).observe({ type, buffered: true });
  watch("largest-contentful-paint", (e) => (seen.largest = e.startTime));
  watch("layout-shift", (e) => {
    if (e.hadRecentInput) return;
    seen.moved += e.value;
    seen.movers.push(`${e.value.toFixed(3)} at ${e.startTime.toFixed(0)} ms: ${e.sources.map((s) => name(s.node))}`);
  });
  setTimeout(() => {
    const [page] = performance.getEntriesByType("navigation");
    const first = performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? 0;
    const files = performance.getEntriesByType("resource");
    const bytes = files.reduce((n, f) => n + f.transferSize, page.transferSize);
    done({ ...seen, first, loaded: page.loadEventEnd, files: files.length + 1, bytes });
  }, 500);
})"""

PLAYS = """(film) => new Promise((done) => {
  const end = Date.now() + 15000;
  const look = () => {
    if (film.currentTime > 0.2 || Date.now() > end) done(film.currentTime > 0.2);
    else setTimeout(look, 100);
  };
  look();
})"""


def serve(folder):
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *_):
            pass

    class Patient(http.server.ThreadingHTTPServer):
        request_queue_size = 512

    server = Patient(("127.0.0.1", 0), functools.partial(Quiet, directory=folder))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_port}/"


def read(address):
    request = urllib.request.Request(address, headers={"User-Agent": "Mozilla/5.0 (link check)"})
    with urllib.request.urlopen(request, timeout=30) as answer:
        return answer.read().decode("utf8", "replace")


def pages_of(home):
    first = read(home + "docs/getting-started.html")
    names = re.findall(r'<li><a href="([\w-]+)\.html"', first)
    return ["index", "404", *(f"docs/{n}" for n in dict.fromkeys(names))]


def listen(page, home, wrong):
    def answered(answer):
        if answer.status >= 400:
            wrong.append(f"{answer.status} {answer.url}")

    def failed(request):
        left = request.url.endswith(".mp4") and "cancel" in (request.failure or "").lower()
        if request.resource_type != "media" and not left:
            wrong.append(f"not loaded, {request.failure}: {request.url}")

    page.on("response", answered)
    page.on("requestfailed", failed)
    page.on("pageerror", lambda e: wrong.append(f"script: {e}"))
    page.on("console", lambda m: m.type == "error" and wrong.append(f"console: {m.text}"))
    own = (home, PUBLISHED, "data:")
    page.on("request", lambda r: r.url.startswith(own) or wrong.append(f"asks another server: {r.url}"))


def scroll(page):
    page.evaluate("""async () => {
      const pause = (ms) => new Promise((r) => setTimeout(r, ms));
      for (const picture of document.images) picture.decoding = "sync";
      for (const picture of document.images) {
        picture.scrollIntoView({ behavior: "instant" });
        await pause(40);
      }
      const late = [...document.images].filter((i) => !i.complete && i.checkVisibility());
      await Promise.race([Promise.all(late.map((i) => new Promise((r) => (i.onload = i.onerror = r)))), pause(20000)]);
      const shown = [...document.images].filter((i) => i.complete);
      await Promise.race([Promise.allSettled(shown.map((i) => i.decode())), pause(10000)]);
      scrollTo({ top: 0, behavior: "instant" });
    }""")


def films(page, wrong):
    told = []
    for film in page.locator(".film video").all():
        panel = film.evaluate("(v) => v.closest('[role=tabpanel]')?.id")
        if panel:
            page.locator(f'[aria-controls="{panel}"]').click()
        film.evaluate("(v) => v.scrollIntoView({ block: 'center', behavior: 'instant' })")
        moved = film.evaluate(PLAYS)
        file = film.evaluate("(v) => v.currentSrc").rsplit("/", 1)[-1]
        told.append(f"{file or 'no file'} {'plays' if moved else 'stands still'}")
        if not moved:
            wrong.append(f"film stands still: {file}")
    if told:
        page.locator("[data-pause]").first.click()
        page.wait_for_timeout(300)
        if page.evaluate("[...document.querySelectorAll('.film video')].some((v) => !v.paused)"):
            wrong.append("the button does not stop the films")
    return told


def choices(page):
    wrong = []
    for tab in page.locator("[role=tab]").all():
        tab.click()
        page.wait_for_timeout(600)
        panel = page.locator(f"#{tab.get_attribute('aria-controls')}")
        if not panel.is_visible() or tab.get_attribute("aria-selected") != "true":
            wrong.append(f"choosing {tab.inner_text()} shows nothing")
        elif not panel.locator("img").evaluate("(i) => i.decode().then(() => i.naturalWidth > 0, () => false)"):
            wrong.append(f"the picture of {tab.inner_text()} does not load")
    wrong += page.evaluate(MEASURE)
    return wrong


def search(page, home, wrong):
    page.goto(home + "docs/editor.html")
    page.fill("#q", "fog")
    page.wait_for_selector("#found a")
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    try:
        page.wait_for_url(lambda u: not u.endswith("docs/editor.html"), timeout=5000)
    except Exception:
        wrong.append("search: a hit does not open")
    if not page.locator("#main").inner_text().lower().count("fog"):
        wrong.append(f"search: no fog on {page.url}")


def times(browser, home):
    rows, wrong = [], []
    for name, limit in SPEEDS.items():
        size = SIZES["phone" if limit else "desktop"]
        for page_name in ("index", "docs/editor"):
            view = dict(zip(("width", "height"), size))
            room = browser.new_context(viewport=view, device_scale_factor=2 if limit else 1)
            page = room.new_page()
            if limit:
                line = room.new_cdp_session(page)
                line.send("Network.enable")
                how = dict(offline=False, latency=limit[1], downloadThroughput=limit[0], uploadThroughput=limit[0] / 2)
                line.send("Network.emulateNetworkConditions", how)
            page.goto(f"{home}{page_name}.html", wait_until="load", timeout=120000)
            t = page.evaluate(TIMES)
            rows.append(
                f"| {page_name} | {name} | {t['first'] / 1000:.2f} s | {t['largest'] / 1000:.2f} s "
                f"| {t['loaded'] / 1000:.2f} s | {t['bytes'] / 1000:.0f} kB in {t['files']} | {t['moved']:.3f} |"
            )
            if t["moved"] > MOST_MOVED:
                wrong.append(f"{page_name}, {name}: the page jumps while it loads, {t['moved']:.2f}")
                wrong.extend(f"{page_name}, {name}: {mover}" for mover in t["movers"])
            room.close()
    return rows, wrong


def look(name, scheme, size, pages, home, out):
    from playwright.sync_api import sync_playwright

    problems, told = [], []
    with sync_playwright() as p:
        browser = getattr(p, name).launch()
        view = dict(zip(("width", "height"), SIZES[size]))
        room = browser.new_context(viewport=view, color_scheme=scheme, has_touch=size == "phone")
        for path in pages:
            page, wrong = room.new_page(), []
            listen(page, home, wrong)
            page.goto(f"{home}{path}.html", wait_until="load", timeout=60000)
            scroll(page)
            wrong += page.evaluate(MEASURE)
            if path in SHOWN:
                shot = out / f"{path.rsplit('/', 1)[-1]}-{size}-{scheme}-{name}.jpg"
                tall = min(TALLEST, page.evaluate("document.documentElement.scrollHeight"))
                part = {"x": 0, "y": 0, "width": view["width"], "height": tall}
                page.screenshot(path=shot, full_page=True, clip=part, type="jpeg", quality=70)
            if path == "index":
                wrong += choices(page)
            if path == "index" and scheme == "light":
                seen = ", ".join(films(page, wrong)) or "no films"
                told.append(f"{name} {browser.version}, {size}: {seen}")
                search(page, home, wrong)
            problems += [f"{name}, {size}, {scheme}, {path}: {w}" for w in dict.fromkeys(wrong)]
            page.close()
        browser.close()
    return problems, told


def outcome(job):
    try:
        return job.result()
    except Exception as e:
        return [f"the look ended early: {str(e).splitlines()[0]}"], []


def measure(home):
    from playwright.sync_api import sync_playwright

    with sync_playwright() as p:
        browser = p.chromium.launch()
        measured = times(browser, home)
        browser.close()
    return measured


def rounds(browsers, pages):
    shown = [n for n in pages if n in SHOWN]
    rest = [n for n in pages if n not in SHOWN]
    for name in browsers:
        for part in range(3):
            yield name, "light", "phone", rest[part::3]
        for scheme in ("light", "dark"):
            for size in SIZES:
                yield name, scheme, size, shown


def ask(address):
    try:
        read(address)
    except urllib.error.HTTPError as e:
        return None if e.code in (403, 429) else f"{e.code} {address}"
    except OSError as e:
        return f"{e} {address}"


def outside(home, pages):
    own = re.search(r'rel="canonical" href="([^"]+?)docs/', read(home + "docs/getting-started.html"))[1]
    found = set()
    for path in pages:
        found |= set(re.findall(r'\shref="(https?://[^"#]+)', read(f"{home}{path}.html").replace("&amp;", "&")))
    found = sorted(u for u in found if not u.startswith(own) and "/blob/main/docs/" not in u and "example." not in u)
    with concurrent.futures.ThreadPoolExecutor(6) as many:
        return len(found), [f"link: {b}" for b in many.map(ask, found) if b]


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("where", nargs="?", default=str(ROOT / "site/dist"))
    a.add_argument("--out", type=Path, default=ROOT / "cache/site")
    a.add_argument("--browsers", nargs="+", default=BROWSERS, choices=BROWSERS)
    o = a.parse_args()
    o.out.mkdir(parents=True, exist_ok=True)
    home = o.where.rstrip("/") + "/" if re.match("https?:", o.where) else serve(o.where)
    pages = pages_of(home)
    with concurrent.futures.ProcessPoolExecutor() as many:
        jobs = [many.submit(look, *r, home, o.out) for r in rounds(o.browsers, pages)]
        count, problems = outside(home, pages)
        parts = [outcome(j) for j in jobs]
        rows, jumps = many.submit(measure, home).result() if "chromium" in o.browsers else ([], [])
        problems += jumps
    text = ["# The website in real browsers", "", f"{len(pages)} pages, {count} links to other sites.", ""]
    for bad, told in parts:
        problems += bad
        text += [f"- {t}" for t in told]
    if rows:
        head = "| Page | Line | First text | Largest part | Loaded | Size | Moved |"
        text += ["", head, "|---|---|---|---|---|---|---|", *rows]
    text += ["", f"## {len(problems)} things to look at", "", *(f"- {b}" for b in problems)]
    (o.out / "report.md").write_text("\n".join(text) + "\n", "utf8")
    print("\n".join(text))
    sys.exit(bool(problems))


if __name__ == "__main__":
    main()
