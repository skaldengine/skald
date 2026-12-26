const STYLE = `
html:not(.thumbs) #thumbs, html:not(.thumbs) .by-thumb, html.thumbs .by-key { display: none !important }
html.playing.thumbs, html.playing.thumbs body { touch-action: none; overscroll-behavior: none }
#thumbs { --u: clamp(44px, 17vmin, 84px); position: fixed; inset: 0; pointer-events: none; touch-action: none;
  user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; color: #fff;
  font: 600 16px/1.05 system-ui, sans-serif; text-align: center; text-shadow: 0 1px 3px #000 }
#thumbs > *, #thumbs .push { position: absolute; pointer-events: auto; touch-action: none; box-sizing: border-box }
#thumbs .zone { left: 0; bottom: 0; width: 46%; height: 78% }
#thumbs .base { left: calc(var(--u) * .4); bottom: calc(var(--u) * .35); width: calc(var(--u) * 2.1);
  height: calc(var(--u) * 2.1); border: 2px solid #ffffff66; border-radius: 50%; background: #0c0c1059;
  pointer-events: none }
#thumbs .knob { position: absolute; inset: 27%; border-radius: 50%; background: #ffffff80 }
#thumbs .pushes { right: 0; bottom: 0; width: calc(var(--u) * 3.9); height: calc(var(--u) * 2.8);
  pointer-events: none }
#thumbs .push { display: grid; place-items: center; border: 2px solid #ffffff80; border-radius: 50%;
  background: #0c0c1073 }
#thumbs .push.down { background: #f0b45ae0; color: #1a1208; text-shadow: none }
#thumbs .rest { right: 12px; top: 12px; width: 46px; height: 46px; font-size: 15px; letter-spacing: 1px }
#thumbs.menu > :not(.rest) { visibility: hidden }
@media (orientation: portrait) {
  html.thumbs #canvas { height: min(100vw, 58vh); height: min(100vw, 58dvh) }
  #thumbs { top: min(100vw, 58vh); top: min(100vw, 58dvh) }
  #thumbs .zone { width: 50%; height: 100% }
  #thumbs .base { bottom: calc(50% - var(--u) * 1.05) }
  #thumbs .pushes { bottom: calc(50% - var(--u) * 1.4) }
  #thumbs .rest { right: calc(50% - 23px) }
}`;
const PLACES = [[0.9, 0.9, 1.35], [2.25, 0.72, 1.08], [0.95, 2.18, 1.08], [2.2, 1.95, 1], [3.35, 0.72, 0.95],
  [3.3, 1.85, 0.95]];
const BARE = "(hover: none) and (pointer: coarse)";

export const lean = (from, to, reach) => {
  const [x, y] = [(to[0] - from[0]) / reach, (to[1] - from[1]) / reach];
  const far = Math.max(1, Math.hypot(x, y));
  return [x / far, -y / far];
};
export const letters = (label) => Math.min(0.26, 1.25 / Math.max(...label.split(" ").map((word) => word.length), 1));

const made = (kind, text = "") => {
  const e = document.createElement("div");
  [e.className, e.textContent] = [kind, text];
  return e;
};

export class Thumbs {
  constructor(canvas, changed) {
    [this.canvas, this.changed, this.holds, this.on] = [canvas, changed, [], false];
    document.head.append(Object.assign(document.createElement("style"), { textContent: STYLE }));
    this.box = Object.assign(made(""), { id: "thumbs" });
    canvas.after(this.box);
    this.box.addEventListener("contextmenu", (e) => e.preventDefault());
    this.show(matchMedia(BARE).matches);
  }
  show(on) {
    if (on === this.on) return;
    this.on = on;
    document.documentElement.classList.toggle("thumbs", on);
    this.free();
    this.stage?.touch(on);
    this.changed();
  }
  begin(stage) {
    this.stage = stage;
    document.documentElement.classList.add("playing");
    stage.touch(this.on);
    this.fill();
    let finger;
    const at = (e) => {
      const { left, top, height } = this.canvas.getBoundingClientRect();
      const k = 1080 / height;
      stage.finger((e.clientX - left) * k, (e.clientY - top) * k);
    };
    this.canvas.addEventListener("pointerdown", (e) => {
      if (e.pointerType !== "touch") return;
      this.show(true);
      if (finger !== undefined) return;
      finger = e.pointerId;
      at(e);
    });
    this.canvas.addEventListener("pointermove", (e) => { if (e.pointerId === finger) at(e); });
    for (const name of ["pointerup", "pointercancel"]) {
      addEventListener(name, (e) => {
        if (e.pointerId !== finger) return;
        finger = undefined;
        stage.lift();
      });
    }
  }
  fill() {
    const { stick, buttons } = JSON.parse(this.stage.thumbs() || "{}");
    this.free();
    this.holds = [];
    const all = made("pushes");
    (buttons ?? []).forEach(({ action, label }, n) => {
      const [right, bottom, size] = PLACES[n];
      const push = made("push", label);
      push.dataset.action = action;
      const u = (by) => `calc(var(--u) * ${by.toFixed(3)})`;
      Object.assign(push.style, { right: u(right - size / 2), bottom: u(bottom - size / 2), width: u(size),
        height: u(size), fontSize: u(letters(label) * size) });
      this.hold(push, (down) => this.stage.press(action, down));
      all.append(push);
    });
    const rest = made("push rest", "II");
    rest.dataset.action = "pause";
    this.hold(rest, (down) => ["pause", "menu_back"].forEach((name) => this.stage.press(name, down)));
    this.box.replaceChildren(...(stick ? this.stick() : []), all, rest);
  }
  hold(e, act) {
    const fingers = new Set();
    const free = () => {
      if (!fingers.size) return;
      fingers.clear();
      e.classList.remove("down");
      act(false);
    };
    e.addEventListener("pointerdown", (p) => {
      p.preventDefault();
      e.setPointerCapture(p.pointerId);
      fingers.add(p.pointerId);
      e.classList.add("down");
      act(true);
    });
    const up = (p) => {
      if (fingers.size > 1) fingers.delete(p.pointerId);
      else if (fingers.has(p.pointerId)) free();
    };
    ["pointerup", "pointercancel", "lostpointercapture"].forEach((name) => e.addEventListener(name, up));
    this.holds.push(free);
  }
  stick() {
    const [zone, base, knob] = [made("zone"), made("base"), made("knob")];
    base.append(knob);
    let [finger, from] = [undefined, [0, 0]];
    const free = () => {
      if (finger === undefined) return;
      finger = undefined;
      [base.style.cssText, knob.style.transform] = ["", ""];
      this.stage.lean(0, 0);
    };
    const move = (p) => {
      if (p.pointerId !== finger) return;
      const reach = base.offsetWidth / 2;
      const [x, y] = lean(from, [p.clientX, p.clientY], reach);
      knob.style.transform = `translate(${x * reach * 0.7}px, ${-y * reach * 0.7}px)`;
      this.stage.lean(x, y);
    };
    zone.addEventListener("pointerdown", (p) => {
      if (finger !== undefined) return;
      p.preventDefault();
      zone.setPointerCapture(p.pointerId);
      const [box, half] = [this.box.getBoundingClientRect(), base.offsetWidth / 2];
      [finger, from] = [p.pointerId, [p.clientX, p.clientY]];
      Object.assign(base.style, { left: `${from[0] - box.left - half}px`, top: `${from[1] - box.top - half}px`,
        bottom: "auto" });
    });
    zone.addEventListener("pointermove", move);
    const up = (p) => { if (p.pointerId === finger) free(); };
    ["pointerup", "pointercancel", "lostpointercapture"].forEach((name) => zone.addEventListener(name, up));
    this.holds.push(free);
    return [zone, base];
  }
  free() {
    this.holds.forEach((free) => free());
  }
  tend() {
    const menu = this.stage.in_menu();
    if (menu === this.menu) return;
    this.menu = menu;
    this.box.classList.toggle("menu", menu);
    if (menu) this.free();
    else this.fill();
  }
}
