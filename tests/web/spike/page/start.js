import init, * as spike from "./web_spike.js";
import { attach } from "./wasi.js";

const seen = (window.seen = { stage: "loading" });
try {
  const from = performance.now();
  const module = await init();
  attach(module.memory);
  seen.load_ms = performance.now() - from;
  seen.stage = "constructors";
  spike.prepare();
  seen.stage = "computing";
  seen.work = JSON.parse(spike.compute());
  seen.memory_mb = module.memory.buffer.byteLength / 1048576;
  seen.stage = "drawing";
  seen.card = await spike.draw(document.getElementById("canvas"));
  seen.stage = "done";
} catch (error) {
  seen.error = `${seen.stage}: ${error?.stack ?? error}`;
  console.error(seen.error);
}
