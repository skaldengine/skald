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
  const canvas = document.getElementById("canvas");
  const picture = await spike.draw(canvas);
  seen.card = picture.card();
  const flat = new OffscreenCanvas(canvas.width, canvas.height).getContext("2d");
  const again = () => {
    picture.fill();
    flat.drawImage(canvas, 0, 0);
    seen.read = [...flat.getImageData(canvas.width / 2, canvas.height / 2, 1, 1).data];
    seen.pictures = (seen.pictures ?? 0) + 1;
    if (seen.pictures === 30) seen.stage = "done";
    requestAnimationFrame(again);
  };
  again();
} catch (error) {
  seen.error = `${seen.stage}: ${error?.stack ?? error}`;
  console.error(seen.error);
}
