import ctypes, json, os, subprocess, sys, time
from ctypes import wintypes as w
from pathlib import Path

HOW, PROGRAM, GAME = sys.argv[1], Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve()
USER = GAME.parent / f"user {HOW}"
NOTE, LEFT = USER / "Skald/menus.txt", USER / "Skald/left-out.txt"
ENOUGH, FULL, CLOSE = "starting the game again is enough.", 1 << 16, 0x10
U = ctypes.WinDLL("user32", use_last_error=True)
EACH = ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
U.SendMessageTimeoutW.argtypes = [w.HWND, w.UINT, w.WPARAM, ctypes.c_void_p, w.UINT, w.UINT, ctypes.c_void_p]
U.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
U.EnumWindows.argtypes, U.EnumChildWindows.argtypes = [EACH, w.LPARAM], [w.HWND, EACH, w.LPARAM]
SAID = []


def say(text):
    print(text, flush=True)


def text_of(h):
    out = ctypes.create_unicode_buffer(FULL)
    U.SendMessageTimeoutW(h, 0x0D, FULL, out, 2, 2000, None)
    return out.value


def kind_of(h):
    out = ctypes.create_unicode_buffer(99)
    U.GetClassNameW(w.HWND(h), out, 99)
    return out.value


def owner(h):
    pid = w.DWORD()
    U.GetWindowThreadProcessId(w.HWND(h), ctypes.byref(pid))
    return pid.value


def every(ask, *of):
    found = []
    ask(*of, EACH(lambda h, _: found.append(h) or True), 0)
    return found


def windows(kind):
    return [h for h in every(U.EnumWindows) if U.IsWindowVisible(w.HWND(h)) and (kind_of(h) == "#32770") == kind]


def box():
    for h in windows(True):
        texts = [text_of(c) for c in every(U.EnumChildWindows, h) if kind_of(c) == "Static"]
        if text := "\n".join(t for t in texts if t):
            return h, text_of(h), text
    return None


def fail(why):
    say(f"FAILED: {why}")
    SAID.append(why)


def env(**more):
    kept = {k: v for k, v in os.environ.items() if not k.upper().startswith(("SKALD", "VK_", "CARGO", "RUST"))}
    return kept | {"APPDATA": str(USER), "SKALD_AS": "uhd"} | more


def note():
    return NOTE.read_text("utf8").strip() if NOTE.is_file() else ""


def left_out(*wanted):
    lines = LEFT.read_text("utf8").splitlines() if LEFT.is_file() else []
    say(f"  left out: {lines}")
    if len(lines) != len(wanted) or not all(l.startswith(f"{w} ") for l, w in zip(lines, wanted)):
        fail(f"{wanted} should be left out")


def start(name, *a, **more):
    USER.mkdir(exist_ok=True)
    log = (GAME.parent / f"{HOW} {name}.log").open("wb")
    return subprocess.Popen([PROGRAM, *a], cwd=GAME, env=env(**more), stdout=log, stderr=log)


def closed(p):
    h, title, text = box()
    say(f"  message box: {title}\n    " + text.replace("\n", "\n    "))
    if str(Path.home()).lower() in text.lower() or Path.home().name.lower() in text.lower():
        fail("the message names a folder of this computer")
    U.PostMessageW(h, CLOSE, 0, 0)
    try:
        say(f"  exit code {p.wait(60)}")
    except subprocess.TimeoutExpired:
        fail("the program does not end after its message")
        p.kill()
    return text


def goes(p, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end and p.poll() is None and not box():
        time.sleep(0.2)
    return "box" if box() else "ended" if p.poll() is not None else "runs"


def reports():
    texts = [f.read_text("utf8", "replace") for d in (USER, GAME) for f in sorted(d.rglob("crash.txt"))]
    if any(Path.home().name.lower() in t.lower() for t in texts):
        fail("crash.txt names the user of this computer")
    return texts


def round_of(name, wanted, before, after, **more):
    say(f"\n{name} ({', '.join(f'{k}={v}' for k, v in more.items()) or 'nothing lost'})\n  noted before: {note()!r}")
    if not note().startswith(before) or bool(before) != bool(note()):
        fail(f"{name}: '{before}' should be noted before")
    p = start(name, "--window", "--mute", **more)
    got = goes(p, 25 if wanted == "runs" else 90)
    text = closed(p) if got == "box" else ""
    if got == "runs":
        say("  runs for 25 s, stopped" if wanted == "runs" else "  still runs")
        p.kill()
        p.wait()
    say(f"  noted after: {note()!r}")
    if got != wanted or not note().startswith(after) or bool(after) != bool(note()):
        fail(f"{name}: {got} instead of {wanted}, noted {note()!r}")
    return text


def game():
    round_of("first start", "runs", "", "")
    text = round_of("lost in a menu", "box", "", "2 guess-20", SKALD_LOSE="menu 1")
    if ENOUGH not in text or "crash.txt" not in text or "%APPDATA%" not in text:
        fail("the message does not say what to do and where crash.txt is")
    round_of("again", "runs", "2 guess-20", "2 guess-19", SKALD_LOSE="menu 1")
    text = round_of("lost elsewhere", "box", "2 guess-19", "", SKALD_LOSE="sprites 3")
    if ENOUGH not in text or "sprites" not in text or "leaves out sparks" not in text or "menus of games" in text:
        fail("a loss in another step is blamed on the menus, not named, or nothing is left out")
    left_out("extras 20")
    round_of("the menu once more", "box", "", "2 known", SKALD_LOSE="menu 1")
    round_of("known", "runs", "2 known", "2 known", SKALD_LOSE="menu 1")
    round_of("lost again", "box", "2 known", "3 known", SKALD_LOSE="menu 2", SKALD_STEPS="1")
    round_of("the last way", "runs", "3 known", "3 known", SKALD_LOSE="menu 2")
    round_of("lost elsewhere, known", "box", "3 known", "3 known", SKALD_LOSE="sprites 3", SKALD_STEPS="1")
    left_out("extras 15", "quality 20")
    text = round_of("nothing simpler", "box", "3 known", "3 known", SKALD_LOSE="sprites 3", SKALD_STEPS="1")
    if ENOUGH in text or "sprites" not in text:
        fail("the message promises something simpler, or does not name the step")
    left_out("extras 14", "quality 19")
    NOTE.write_text("3 known Intel(R) UHD Graphics (an older driver)\n", "utf8")
    round_of("another driver", "runs", "3 known", "3 known")
    log = (GAME.parent / f"{HOW} another driver.log").read_text("utf8", "replace")
    if "simpler way" in log:
        fail("the note of another driver counts")


def state():
    a = [PROGRAM, "--game", GAME, "editor", "state"]
    try:
        r = subprocess.run(a, cwd=GAME, env=env(), capture_output=True, timeout=15)
    except subprocess.TimeoutExpired:
        return None
    return json.loads(r.stdout).get("playing") if r.returncode == 0 else None


def until(what, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if state() == what:
            return True
        time.sleep(1)
    return False


def press_play():
    for h in windows(False):
        for message, more in ((0x100, 1), (0x101, 0xC0000001)):
            U.PostMessageW(h, message, 0x74, more | 0x3F << 16)


def play(p, wanted):
    for n in range(3):
        press_play()
        end = time.monotonic() + 20
        while time.monotonic() < end:
            if box() or p and p.poll() is not None or state() == "yes":
                say(f"  Play begins after {n + 1} presses")
                return fail("the first press was lost") if n else None
            time.sleep(0.5)
    fail(f"{wanted}, windows: {[(kind_of(h), text_of(h)) for h in windows(False)]}")


def editor():
    p = start("first", "--game", GAME, "edit", "--alone", "--mute", SKALD_LOSE="menu 1")
    say(f"\nThe editor opens: {until('no', 120)}")
    play(p, "Play does not begin")
    if goes(p, 60) != "box":
        return fail(f"no message after the loss, playing: {state()}")
    old = {owner(h) for h in windows(False)}
    if ENOUGH not in closed(p):
        fail("the message does not say that Play is enough")
    say(f"  noted: {note()!r}")
    if not until("no", 120):
        return fail("the editor does not open again")
    new = {owner(h) for h in windows(False)}
    say(f"The editor is open again as another process: {bool(new - old)}")
    play(None, "Play does not begin again")
    time.sleep(25)
    if box() or state() != "yes":
        fail(f"Play does not go on: {box()}, {state()}")
    say(f"Play runs for 25 s in the next way\n  noted: {note()!r}")
    if not note().startswith("2 "):
        fail("the next way is not noted")
    for h in windows(False):
        U.PostMessageW(h, CLOSE, 0, 0)
    end = time.monotonic() + 30
    while windows(False) and time.monotonic() < end:
        time.sleep(0.5)
    if windows(False):
        fail("the editor does not close")
        [subprocess.run(["taskkill", "/F", "/PID", str(pid)], capture_output=True) for pid in new]


game() if HOW == "game" else editor()
for t in reports()[:1]:
    say(f"\ncrash.txt\n{t[:2500]}")
if SAID:
    for f in sorted(GAME.parent.glob(f"{HOW} *.log")):
        say(f"\n{f.name}\n" + f.read_text("utf8", "replace")[-1500:])
sys.exit("\n".join(["", *SAID]) if SAID else 0)
