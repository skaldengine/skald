import functools, http.server, json, os, sys, tempfile, threading, time
from pathlib import Path

import look
import watch
from kept import READY
from thumb import SIDEWAYS, UPRIGHT, Phone
from watch import tell

GAMES = {"meadow": ["Strike", "Roll", "Use"], "jumper": ["Jump", "Dash", "Use"]}
SHOWN = "return [...document.querySelectorAll('#keys p')].filter((p) => p.getClientRects().length)" \
    ".map((p) => p.innerText).join(' ')"
LABELS = "return [...document.querySelectorAll('.pushes .push')].map((e) => e.textContent)"
DOWN = "return document.querySelectorAll('.push.down').length"
BY_HAND = "return document.documentElement.classList.contains('thumbs')"
ROW, FIRST = 24 * 1.45 * 2.35, 540 - 4 * 40 * 1.45 + 70


def meets(a, b):
    return a[0] < b[2] - 1 and b[0] < a[2] - 1 and a[1] < b[3] - 1 and b[1] < a[3] - 1


def fits(tab, name, size):
    seen = tab.boxes()
    (wide, high), parts, canvas = seen["window"], seen["parts"], seen["canvas"]
    inside = all(b[0] >= 0 and b[1] >= 0 and b[2] <= wide and b[3] <= high for b in parts.values())
    all_ = list(parts.items())
    met = [(m, n) for k, (m, a) in enumerate(all_) for n, b in all_[k + 1:] if meets(a, b)]
    over = [n for n, b in parts.items() if meets(b, canvas)] if size == UPRIGHT else []
    whole = size == UPRIGHT or canvas == [0, 0, wide, high]
    small = [n for n, b in parts.items() if min(b[2] - b[0], b[3] - b[1]) < 44]
    fine = inside and len(parts) == 5 and not met and not over and not small and whole and [wide, high] == [*size]
    way = "upright" if size == UPRIGHT else "sideways"
    tell(f"{name}, {way}: stick and buttons have room", fine, json.dumps({**seen, "met": met, "over": over}))


def far(tab, right, act=lambda: None, secs=40):
    before = tab.hero()
    end = time.time() + secs
    now = before
    while time.time() < end and not right([b - a for a, b in zip(before, now)]):
        act()
        time.sleep(0.2)
        now = tab.hero()
    return [round(b - a, 2) for a, b in zip(before, now)]


def walks(tab, name, way, side):
    x, y = tab.middle("stick")
    tab.put(1, (x, y))
    tab.put(1, (x + 80 * side, y))
    by = far(tab, lambda d: d[0] * side > 1)
    held = tab.run(DOWN)
    tab.put(2, tab.middle("dodge"))
    both = tab.run(DOWN)
    time.sleep(0.3)
    tab.page(f"{name}_phone_{way}")
    tab.lift()
    time.sleep(1.5)
    still = far(tab, lambda d: False, secs=1)
    fine = by[0] * side > 1 and held == 0 and both == 1 and tab.run(DOWN) == 0 and abs(still[0]) < 0.3
    tell(f"{name}, {way}: the stick walks while a button is held", fine, f"{by} metres, let go: {still} more")


def menu(tab, name):
    tab.tap_on(".rest")
    opened = tab.wait(tab.in_menu, bool, 20)
    time.sleep(1.5)
    tab.page(f"{name}_phone_pause")
    left = list(tab.boxes()["parts"])
    tab.tap(tab.picture_at(0.5, FIRST + 2 * ROW))
    time.sleep(2)
    x, y = tab.picture_at(0.3, 800)
    tab.put(0, (x, y))
    for k in range(1, 9):
        tab.put(0, (x, y - 14 * k))
        time.sleep(0.1)
    tab.lift()
    time.sleep(1.5)
    tab.page(f"{name}_phone_settings")
    tab.tap_on(".rest")
    time.sleep(1.5)
    still = tab.in_menu()
    tab.tap(tab.picture_at(0.5, FIRST))
    closed = not tab.wait(tab.in_menu, lambda on: not on, 20)
    fine = opened and left == ["pause"] and still and closed
    tell(f"{name}: a finger opens and closes the menu", fine, f"{opened}, {left}, after the settings {still}, {closed}")


def played(base, name, files):
    with Phone(f"{base}{name}/", files) as tab:
        tab.wait(lambda: tab.run(READY), bool, watch.PATIENCE)
        keys = tab.run(SHOWN)
        quiet = tab.run("return window.contexts")
        tab.page(f"{name}_phone_cover")
        tell(f"{name}: the cover speaks of buttons, not of keys", "stick" in keys and "Esc" not in keys, keys)
        tab.tap_on("#play")
        seen = tab.until(lambda s: s["pictures"] > 10)
        tell(f"{name} plays on a phone", seen["pictures"] > 10 and not seen.get("error"), str(seen))
        labels = tab.wait(lambda: tab.run(LABELS), bool, 10)
        tell(f"{name}: the buttons are those of the game", labels == GAMES[name], str(labels))
        fits(tab, name, UPRIGHT)
        time.sleep(3)
        walks(tab, name, "upright", 1)
        if name == "jumper":
            tab.put(0, tab.middle("jump"))
            by = far(tab, lambda d: d[1] > 0.6, secs=20)
            tab.lift()
            tell("jumper: the button jumps", by[1] > 0.6, f"{by} metres")
        menu(tab, name)
        tab.turn(SIDEWAYS)
        time.sleep(2)
        fits(tab, name, SIDEWAYS)
        walks(tab, name, "sideways", -1)
        seen = tab.until(lambda s: s.get("heard", 0) > 0.001, 20)
        loud = seen.get("heard", 0)
        fine = quiet == 0 and tab.run("return window.contexts") == 1 and loud > 0.001
        tell(f"{name}: sound begins with the first touch, not before", fine, f"{quiet} before, loudest {loud}")
        tab.key("d", True)
        tab.key("d", False)
        time.sleep(0.5)
        gone = not tab.run(BY_HAND)
        tab.tap(tab.picture_at(0.5, 500))
        time.sleep(0.5)
        tell(f"{name}: a key hides the buttons, a finger brings them back", gone and tab.run(BY_HAND), str(gone))
        console = tab.console()
        bad = [c for c in console if c.startswith("SEVERE")] or tab.seen().get("error")
        tell(f"{name}: no errors on the phone", not bad, f"{bad or 'nothing on the console'}, {tab.seen()}")


def main():
    watch.OUT.mkdir(parents=True, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(look.Quiet, directory=look.FOLDER))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as files:
        for name in sys.argv[2:] or GAMES:
            played(f"http://localhost:{server.server_port}/", name, Path(files))
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### On a phone", *(n[1] for n in watch.NOTES), ""]))
    sys.exit(not all(n[0] for n in watch.NOTES))


if __name__ == "__main__":
    main()
