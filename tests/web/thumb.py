import time

import look
from trouble import Page

COUNT = """
window.contexts = 0;
const Own = window.AudioContext;
window.AudioContext = class extends Own { constructor(...a) { super(...a); window.contexts += 1; } };
"""
BOXES = """
const box = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; };
const all = [...document.querySelectorAll('#thumbs .push, #thumbs .base')];
const seen = (e) => getComputedStyle(e).visibility === 'visible' && e.getClientRects().length > 0;
return { canvas: box(document.getElementById('canvas')), window: [innerWidth, innerHeight],
  parts: Object.fromEntries(all.filter(seen).map((e) => [e.dataset.action ?? 'stick', box(e)])) };
"""
AGENT = "Mozilla/5.0 (Linux; Android 16; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 " \
    "Mobile Safari/537.36"
UPRIGHT, SIDEWAYS = (390, 780), (780, 360)


class Phone(Page):
    def __init__(self, url, files):
        self.points = {}
        super().__init__(url, look.WAYS[0], files, COUNT)

    def cdp(self, cmd, **params):
        if cmd == "Page.addScriptToEvaluateOnNewDocument":
            self.turn(UPRIGHT)
            super().cdp("Emulation.setTouchEmulationEnabled", enabled=True, maxTouchPoints=5)
            super().cdp("Emulation.setUserAgentOverride", userAgent=AGENT)
        return super().cdp(cmd, **params)

    def turn(self, size):
        way = {"type": "portraitPrimary", "angle": 0} if size == UPRIGHT else {"type": "landscapePrimary", "angle": 90}
        super().cdp("Emulation.setDeviceMetricsOverride", width=size[0], height=size[1], deviceScaleFactor=2,
                    mobile=True, screenWidth=size[0], screenHeight=size[1], screenOrientation=way)

    def send(self, kind):
        points = [{"id": n, "x": x, "y": y} for n, (x, y) in self.points.items()]
        self.cdp("Input.dispatchTouchEvent", type=kind, touchPoints=points)

    def put(self, finger, at):
        kind = "touchMove" if finger in self.points else "touchStart"
        self.points[finger] = at
        self.send(kind)

    def lift(self):
        self.points = {}
        self.send("touchEnd")

    def tap(self, at):
        self.put(0, at)
        time.sleep(0.15)
        self.lift()

    def tap_on(self, css):
        script = "const r = document.querySelector(arguments[0]).getBoundingClientRect(); " \
            "return [(r.left + r.right) / 2, (r.top + r.bottom) / 2]"
        self.tap(self.run(script, css))

    def boxes(self):
        return self.run(BOXES)

    def middle(self, name):
        left, top, right, bottom = self.boxes()["parts"][name]
        return (left + right) / 2, (top + bottom) / 2

    def in_menu(self):
        return self.run("return window.stage.in_menu()")

    def picture_at(self, x, y):
        left, top, right, bottom = self.boxes()["canvas"]
        return left + (right - left) * x, top + (bottom - top) * y / 1080
