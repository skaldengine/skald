const TRIES = 3;
const PAUSE = 1000;
const AGAIN = 5000;
const QUIET = 20000;

const hex = (sum) => [...new Uint8Array(sum)].map((b) => b.toString(16).padStart(2, "0")).join("");
const rest = (ms) => new Promise((go) => setTimeout(go, ms));
const group = (file) => file.replace(/(\.\d+)?\.skp$/, "");

const guarded = async (act) => {
  const stop = new AbortController();
  let clock;
  const alive = () => {
    clearTimeout(clock);
    clock = setTimeout(() => stop.abort(), QUIET);
  };
  alive();
  try {
    return await act(stop.signal, alive);
  } catch (error) {
    if (stop.signal.aborted) throw new Error("the server sends nothing any more");
    if (error instanceof TypeError) throw new Error("the server cannot be reached");
    throw error;
  } finally {
    clearTimeout(clock);
  }
};
const fetched = (address, size, more, cache) => guarded(async (signal, alive) => {
  const answer = await fetch(address, { cache, signal });
  if (!answer.ok) throw new Error(`the server answered ${answer.status}`);
  if (!size) return new Uint8Array(await answer.arrayBuffer());
  const [all, reader] = [new Uint8Array(size), answer.body.getReader()];
  let at = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    alive();
    if (at + value.length > size) throw new Error("it is longer than it should be");
    all.set(value, at);
    at += value.length;
    more(value.length);
  }
  if (at !== size) throw new Error(`only ${at} of ${size} bytes arrived`);
  return all;
});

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
    this.missing = new Map();
  }
  async once(pack, more, again) {
    const bytes = await fetched(new URL(pack.from, this.home), pack.size, more, again ? "reload" : "default");
    const sum = crypto.subtle && hex(await crypto.subtle.digest("SHA-256", bytes));
    if (sum && sum !== pack.sum) throw new Error("its content is not the right one");
    return bytes;
  }
  async load(pack, more = () => {}) {
    for (let k = 1; ; k++) {
      let got = 0;
      try {
        return await this.once(pack, (n) => { got += n; more(n); }, k > 1);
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
    this.wanted = `scene-${scene}`;
    this.sort();
  }
  sort() {
    const wanted = (p) => group(p.file) === this.wanted;
    this.others.sort((a, b) => wanted(b) - wanted(a));
  }
  trouble(scene) {
    const why = this.missing.get(`scene-${scene}`);
    return why && `The next part of the game could not be loaded: ${why}. The game waits here and tries again by itself. `
      + "If that takes long, look at your connection, or load the page again.";
  }
  async later(skald) {
    while (this.others.length) {
      const pack = this.others.shift();
      const own = group(pack.file);
      let bytes;
      try {
        bytes = await this.once(pack, () => {}, this.missing.has(own));
      } catch (error) {
        console.warn(`${pack.from}:`, error);
        this.missing.set(own, error?.message ?? String(error));
        this.others.push(pack);
        this.sort();
        await rest(AGAIN);
        continue;
      }
      this.missing.delete(own);
      skald.pack(pack.file, bytes);
    }
  }
}
