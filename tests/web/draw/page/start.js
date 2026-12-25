import init, * as skald from "./web_draw.js";
import { attach } from "./wasi.js";

const PER_SECOND = 30;
const seen = (window.seen = { stage: "loading", pictures: 0 });
const [canvas, note] = ["canvas", "note"].map((id) => document.getElementById(id));

const load = async (name) => {
  const answer = await fetch(new URL(name, import.meta.url));
  if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
  return answer;
};
const unpacked = async (name) => {
  const packed = (await load(name)).body.pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(packed).arrayBuffer());
};

try {
  if (!navigator.gpu) throw new Error("This browser has no WebGPU. A current Chrome or Edge has it.");
  const from = performance.now();
  const [module, tape, shaders] = await Promise.all([
    init(),
    unpacked("scene.tape.gz"),
    load("shaders.json").then((a) => a.text()),
  ]);
  attach(module.memory);
  skald.prepare();
  seen.load_ms = performance.now() - from;
  seen.stage = "opening";
  const stage = await skald.open(canvas, tape, shaders);
  seen.note = stage.note();
  seen.open_ms = performance.now() - from - seen.load_ms;
  const count = stage.pictures();
  const fixed = new URLSearchParams(location.search).get("picture");
  const begun = performance.now();
  const again = () => {
    const past = Math.floor(((performance.now() - begun) / 1000) * PER_SECOND);
    try {
      stage.draw(fixed === null ? past % count : Number(fixed));
      const wrong = stage.errors();
      if (wrong) throw new Error(wrong);
    } catch (error) {
      return failed(error);
    }
    [canvas.hidden, note.hidden] = [false, true];
    seen.pictures += 1;
    seen.per_second = (seen.pictures * 1000) / (performance.now() - begun);
    if (seen.pictures === 30) seen.stage = "done";
    requestAnimationFrame(again);
  };
  seen.stage = "drawing";
  again();
} catch (error) {
  failed(error);
}
function failed(error) {
  seen.error = `${seen.stage}: ${error?.stack ?? error}`;
  note.textContent = `The scene cannot be shown. ${error?.message ?? error}`;
  [canvas.hidden, note.hidden] = [true, false];
  console.error(seen.error);
}
