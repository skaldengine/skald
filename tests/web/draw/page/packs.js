const TRIES = 3;
const PAUSE = 1000;

const hex = (sum) => [...new Uint8Array(sum)].map((b) => b.toString(16).padStart(2, "0")).join("");
const rest = (ms) => new Promise((go) => setTimeout(go, ms));
const group = (file) => file.replace(/(\.\d+)?\.skp$/, "");

const fetched = async (address, size, more, cache) => {
  const answer = await fetch(address, { cache });
  if (!answer.ok) throw new Error(`the server answered ${answer.status}`);
  if (!size) return new Uint8Array(await answer.arrayBuffer());
  const [all, reader] = [new Uint8Array(size), answer.body.getReader()];
  let at = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (at + value.length > size) throw new Error("it is longer than it should be");
    all.set(value, at);
    at += value.length;
    more(value.length);
  }
  if (at !== size) throw new Error(`only ${at} of ${size} bytes arrived`);
  return all;
};

export class Packs {
  static async open(name, tell = () => {}) {
    const home = new URL(name, import.meta.url);
    const answer = await fetch(home, { cache: "no-cache" }).catch(() => null);
    if (!answer?.ok) throw new Error(`The file ${name} could not be loaded. Look at your connection and load the page again.`);
    return new Packs(await answer.json(), home, tell);
  }
  constructor(game, home, tell) {
    [this.game, this.home, this.tell, this.done] = [game, home, tell, 0];
    const now = (p) => !p.file.startsWith("scene-") || group(p.file) === `scene-${game.start}`;
    this.first = game.packs.filter(now);
    this.others = game.packs.filter((p) => !now(p));
    this.all = this.first.reduce((sum, p) => sum + p.size, 0);
  }
  async load(pack, more = () => {}) {
    for (let k = 1; ; k++) {
      let got = 0;
      try {
        const count = (n) => { got += n; more(n); };
        const bytes = await fetched(new URL(pack.from, this.home), pack.size, count, k === 1 ? "default" : "reload");
        const sum = crypto.subtle && hex(await crypto.subtle.digest("SHA-256", bytes));
        if (sum && sum !== pack.sum) throw new Error("its content is not the right one");
        return bytes;
      } catch (error) {
        more(-got);
        console.warn(`${pack.from}, attempt ${k}:`, error);
        if (k === TRIES) {
          const why = error?.message ?? error;
          throw new Error(`The file ${pack.file} could not be loaded: ${why}. Look at your connection and load the page again.`);
        }
        await rest(PAUSE * k);
      }
    }
  }
  async give(skald) {
    skald.mount(JSON.stringify(this.game));
    const more = (n) => { this.done += n; this.tell(this.done, this.all); };
    await Promise.all(this.first.map(async (p) => skald.pack(p.file, await this.load(p, more))));
  }
  want(scene) {
    const wanted = (p) => group(p.file) === `scene-${scene}`;
    this.others.sort((a, b) => wanted(b) - wanted(a));
  }
  async later(skald) {
    while (this.others.length) {
      const pack = this.others.shift();
      skald.pack(pack.file, await this.load(pack));
    }
  }
}
