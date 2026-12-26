import { Home, listed } from "./home.js";
import { needs, part, plain } from "./needs.js";
import { Speaker } from "./speaker.js";
import { Thumbs } from "./thumbs.js";

const LONGEST = 0.05;
const TAPE_RATE = 30;
const SIZES = [1, 0.75, 0.5, 0.35];
const HIGHEST = 1080;
const SLOW = 1000 / 40;
const [CALM, WARMEST] = [10, 20000];
const seen = (window.seen = { stage: "loading", pictures: 0 });
const [canvas, cover, note, play, keys] = ["canvas", "cover", "note", "play", "keys"].map((id) =>
  document.getElementById(id));
const [asked, bot] = ["picture", "bot"].map((n) => new URLSearchParams(location.search).get(n));
let stage, speaker, home, skald, size = 0, gone = false;
const thumbs = new Thumbs(canvas, () => stage?.resize(...wanted()));

const failed = (error) => {
  if (gone) return;
  const [bar, instead] = ["bar", "download"].map((id) => document.getElementById(id));
  if (bar) bar.hidden = true;
  if (instead?.getAttribute("href")) instead.hidden = false;
  const text = plain(error);
  seen.error = `${seen.stage}: ${text}`;
  [note.textContent, note.hidden, play.hidden, keys.hidden, cover.hidden] = [text, false, true, true, false];
  console.error(error);
};
const load = async (name) => {
  const answer = await fetch(new URL(name, import.meta.url));
  if (!answer.ok) throw new Error(`The file ${name} could not be loaded (${answer.status}). Load the page again.`);
  return answer;
};
const counted = (answer) => {
  let sum = 0;
  const transform = (part, out) => {
    sum += part.length;
    note.textContent = `Loading … ${Math.round(sum / 1e6)} MB`;
    out.enqueue(part);
  };
  const body = answer.body.pipeThrough(new TransformStream({ transform }));
  return new Response(body, { headers: { "content-type": "application/wasm" } });
};
const bytes = async (name) => new Uint8Array(await (await load(name)).arrayBuffer());
const wanted = () => {
  const [w, h] = [canvas.clientWidth * devicePixelRatio, canvas.clientHeight * devicePixelRatio];
  const k = SIZES[size] * Math.min(1, HIGHEST / h);
  return [Math.max(Math.round(w * k), 320), Math.max(Math.round(h * k), 180)];
};
const check = () => {
  const wrong = stage.errors();
  if (wrong.includes("The graphics card was lost.")) {
    console.error(wrong);
    throw new Error("The graphics card stopped answering. Load the page again. If that happens more than once, "
      + "install the newest driver of the graphics card.");
  }
  if (wrong) throw new Error(`The graphics card refused something: ${wrong}`);
};

const begin = async () => {
  await needs();
  const from = performance.now();
  const [made, { attach }] = await part(Promise.all([import("./web_draw.js"), import("wasi_snapshot_preview1")]));
  skald = made;
  if (listed) home = await Home.open();
  const [module, file, shaders] = await Promise.all(home ? [
    skald.default({ module_or_path: home.program() }),
    new Uint8Array(),
    home.shaders(),
  ] : [
    skald.default({ module_or_path: load("web_draw_bg.wasm").then(counted) }),
    bytes(asked === null ? "game.skp" : "scene.tape"),
    load("shaders.json").then((a) => a.text()),
  ]);
  attach(module.memory);
  skald.prepare();
  await home?.give(skald);
  seen.load_ms = performance.now() - from;
  seen.stage = "opening";
  note.textContent = "Starting …";
  stage = window.stage = await skald.open(canvas, file, shaders, ...wanted());
  seen.open_ms = performance.now() - from - seen.load_ms;
  seen.note = stage.note();
  check();
};

const warm = async () => {
  const from = performance.now();
  let [last, calm] = [from, 0];
  while (calm < CALM && last - from < WARMEST) {
    const now = await new Promise(requestAnimationFrame);
    calm = now - last < 250 ? calm + 1 : 0;
    last = now;
    stage.step(0.001);
    stage.draw(0);
    check();
  }
  seen.warm_ms = performance.now() - from;
};
const tape = () => {
  cover.hidden = true;
  const again = () => {
    stage.draw(Number(asked));
    check();
    seen.pictures += 1;
    if (seen.pictures === 5) seen.stage = "done";
    requestAnimationFrame(() => guarded(again));
  };
  again();
};
const guarded = (act) => {
  try { act(); } catch (error) { failed(error); }
};

const game = () => {
  const times = [];
  let last = performance.now();
  const again = (now) => {
    if (seen.error || gone) return;
    const past = now - last;
    last = now;
    const begun = performance.now();
    stage.step(Math.min(Math.max(past / 1000, 0.001), LONGEST));
    seen.step_ms = performance.now() - begun;
    if (stage.draw(0)) seen.pictures += 1;
    home?.tend(canvas);
    thumbs.tend();
    seen.draw_ms = performance.now() - begun - seen.step_ms;
    speaker?.feed(stage);
    seen.sound_ms = performance.now() - begun - seen.step_ms - seen.draw_ms;
    check();
    times.push(past);
    if (times.length === 60) {
      const middle = times.splice(0).sort((a, b) => a - b)[30];
      seen.per_second = 1000 / middle;
      if (middle > SLOW && size < SIZES.length - 1) {
        size += 1;
        stage.resize(...wanted());
      }
      seen.note = stage.note();
    }
    seen.heard = speaker?.heard;
    requestAnimationFrame((t) => guarded(() => again(t)));
  };
  requestAnimationFrame((t) => guarded(() => { last = t; again(t); }));
};
const listen = () => {
  const key = (e) => {
    const down = e.type === "keydown";
    if (down && (e.ctrlKey || e.metaKey || /^F\d+$/.test(e.code))) return;
    e.preventDefault();
    if (down) speaker?.rest(false);
    if (down && e.code) thumbs.show(false);
    if (!e.repeat) stage.key(e.code, down);
  };
  const names = ["MouseLeft", "MouseMiddle", "MouseRight", "MouseBack", "MouseForward"];
  const button = (e) => e.pointerType !== "touch" && names[e.button] && stage.key(names[e.button], e.type === "pointerdown");
  addEventListener("keydown", key);
  addEventListener("keyup", key);
  canvas.addEventListener("pointerdown", button);
  addEventListener("pointerup", button);
  canvas.addEventListener("contextmenu", (e) => e.preventDefault());
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerType === "touch") return;
    const k = 1080 / canvas.clientHeight;
    stage.point(e.clientX * k, e.clientY * k);
  });
  canvas.addEventListener("wheel", (e) => stage.scroll(-Math.sign(e.deltaY)), { passive: true });
  addEventListener("pointerdown", () => speaker?.rest(false));
  addEventListener("blur", () => { thumbs.free(); stage.let_go(); });
  addEventListener("resize", () => stage.resize(...wanted()));
  document.addEventListener("visibilitychange", () => speaker?.rest(document.hidden));
};
const start = async (e) => {
  if (e?.pointerType === "touch") thumbs.show(true);
  removeEventListener("keydown", start);
  play.onclick = null;
  cover.hidden = true;
  canvas.focus();
  if (thumbs.on) document.documentElement.requestFullscreen?.({ navigationUI: "hidden" }).catch(() => {});
  seen.stage = "playing";
  try {
    speaker = await Speaker.open();
  } catch (error) {
    seen.silent = String(error);
    console.warn("There is no sound:", error);
  }
  listen();
  thumbs.begin(stage);
  if (bot) stage.bot(bot);
  home?.begin(skald, stage);
  game();
};

addEventListener("pagehide", () => { gone = true; });
addEventListener("pageshow", (e) => { if (e.persisted) location.reload(); });
try {
  await begin();
  if (asked === null) {
    await warm();
    [play.hidden, keys.hidden] = [false, false];
    if (home) home.ready();
    else note.textContent = "Bring three crystals to the stone circle.";
    seen.stage = "ready";
    play.onclick = start;
    if (home) play.focus();
    else addEventListener("keydown", start);
  } else tape();
} catch (error) {
  failed(error);
}
