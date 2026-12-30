import json
import os
import subprocess

import screen
from hub import drawn_hub
from lifting import is_old
from making import finished, opens
from over import nobody_waits
from screen import press
from tell import HERE, OUT

LIFT = "Bring the game up to date"


def card():
    file = next((HERE / "mesa").glob("lvp_icd*.json"))
    told = json.loads(file.read_text("utf8"))
    told["ICD"]["library_path"] = str(HERE / "mesa/vulkan_lvp.dll")
    file.write_text(json.dumps(told), "utf8")
    return {"VK_DRIVER_FILES": str(file), "VK_ICD_FILENAMES": str(file)}


def lift_in_a_window(t):
    r, new = t.r, t.plan["new"]
    game = t.games / "jumper im Fenster"
    for name, held in t.kept["jumper"].items():
        (game / name).parent.mkdir(parents=True, exist_ok=True)
        (game / name).write_bytes(held)
    with open(OUT / "window.txt", "wb") as log:
        call = [t.data / "versions" / new / "skald.exe", "edit", "--mute"]
        editor = subprocess.Popen(call, cwd=game, stdout=log, stderr=log, creationflags=0x08000000)
    if not is_old(t.plan["old"]):
        opened = press("  Scene", seconds=60)
        offered = press(LIFT, "-Look", seconds=10)
        screen.picture("window_older_game")
        r.check(opened.good, "The window of the editor opens the game", opened.last)
        r.check(not offered.good, f"It has no button {LIFT}, because the game needs none", offered.last)
        editor.kill()
        editor.wait()
        return t.plays(new, game, "jumper, opened in the window")
    offered = press(LIFT, "-Look", seconds=60)
    screen.picture("window_old_game")
    if not offered.good:
        r.check(False, "The window says at once that the game is old", "only on the tab Scene")
        press("  Scene", seconds=10)
        offered = press(LIFT, "-Look", seconds=30)
        screen.picture("window_old_game_scene")
    if r.check(offered.good, f"The window of the editor has the button {LIFT}", offered.last):
        done = press(LIFT, "-Then", "The game is up to date*")
        screen.picture("window_lifted")
        r.check(done.good, "It is pressed, and the window says that the game is up to date", done.last)
    editor.kill()
    editor.wait()
    if offered.good:
        t.plays(new, game, "jumper, lifted in the window")


def window_of_the_hub(t):
    with drawn_hub(t) as process:
        shown = press("New project", "-Look", seconds=40)
        screen.picture("hub_drawn")
        seen = [w.words()[:300] for w in screen.windows() if w.who == process.pid]
        more = f"{shown.last}. Its windows: {seen}. Its end: {process.poll()}"
        t.r.check(shown.good, "The window of the Hub shows the projects", more)


def windows(t):
    r, more = t.r, card()
    window_of_the_hub(t)
    os.environ.update(more)
    try:
        said = t.hub("doctor")
        r.find("What the Hub says with it", str(said.json().get("says")))
        nobody_waits(t, "meadow")
        opens(t, "meadow", "editor_new_2d")
        opens(t, "walk", "editor_new_3d")
        opens(t, "quest", "editor_old_3d")
        if "jumper" in t.kept:
            lift_in_a_window(t)
        finished(t)
    finally:
        [os.environ.pop(k) for k in more]
