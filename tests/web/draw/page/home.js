import { Packs } from "./packs.js";
import { Saves } from "./saves.js";

const SMALL = [480, 270];
const LATE = 250;
const part = (id) => document.getElementById(id);
const unpacked = async (name, type) => {
  const answer = await fetch(new URL(name, import.meta.url)).catch(() => null);
  if (!answer?.ok) throw new Error(`The file ${name} could not be loaded. Look at your connection and load the page again.`);
  const all = new Uint8Array(await answer.arrayBuffer());
  const small = all[0] === 31 && all[1] === 139;
  const body = small ? new Blob([all]).stream().pipeThrough(new DecompressionStream("gzip")) : all;
  return new Response(body, { headers: { "Content-Type": type } });
};
const say = (text) => {
  const told = part("told");
  [told.textContent, told.hidden] = [text ?? "", !text];
};

export const listed = document.documentElement.dataset.game;

export class Home {
  static async open() {
    const bar = part("bar");
    const packs = await Packs.open(new URL(listed, document.baseURI), (done, all) => { bar.value = done / all; });
    return new Home(packs, await Saves.open(packs.game.saves, say));
  }
  constructor(packs, saves) {
    [this.packs, this.saves, this.scene, this.since] = [packs, saves, undefined, 0];
  }
  program() {
    return unpacked("program.bin", "application/wasm");
  }
  async shaders() {
    return (await unpacked("shaders.bin", "application/json")).text();
  }
  async give(skald) {
    this.saves.give(skald);
    await this.packs.give(skald);
    part("bar").hidden = true;
  }
  ready() {
    const [note, keep, bring, file] = ["note", "keep", "bring", "file"].map(part);
    note.hidden = true;
    part("saves").hidden = !this.saves.mine;
    keep.disabled = !this.saves.files.size;
    keep.onclick = () => this.saves.to_file();
    bring.onclick = () => file.click();
    file.onchange = async () => {
      try {
        await this.saves.from_file(file.files[0]);
        location.reload();
      } catch (error) {
        say(error.message);
      }
      file.value = "";
    };
  }
  begin(skald, stage) {
    this.stage = stage;
    this.packs.later(skald).catch((error) => { this.lost = error; });
    const keep = () => { if (document.hidden) stage.keep(); };
    document.addEventListener("visibilitychange", keep);
    addEventListener("pagehide", () => stage.keep());
  }
  tend(canvas) {
    const scene = this.stage.lacks();
    if (scene !== this.scene) {
      [this.scene, this.since] = [scene, performance.now()];
      if (scene) this.packs.want(scene);
      else if (this.shown) say(this.saves.problem);
      this.shown = false;
    }
    if (scene && this.lost) throw this.lost;
    if (this.stage.waits() && !this.shown && performance.now() - this.since > LATE) {
      this.shown = true;
      say("Loading …");
    }
    const slot = this.stage.wants_picture();
    if (slot !== undefined) this.stage.picture(slot, this.small(canvas));
  }
  small(canvas) {
    const own = new OffscreenCanvas(...SMALL).getContext("2d");
    own.drawImage(canvas, 0, 0, ...SMALL);
    return new Uint8Array(own.getImageData(0, 0, ...SMALL).data.buffer);
  }
}
