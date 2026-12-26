const STORE = "files";
const PATIENCE = 1500;
const AGAIN = 5000;
const KIND = "skald saves 1";
const TWICE = "This game is open in another tab, and only that one keeps saved games. Close it and load this page again.";
const FULL = "The browser has no room left, so the game is not saved. Free some space, or keep your saves as a file.";
const NONE = "This browser keeps nothing for this page, so the game is not saved. Private windows often do that.";

const answer = (request) => new Promise((good, bad) => {
  request.onsuccess = () => good(request.result);
  request.onerror = () => bad(request.error);
  request.onblocked = () => bad(new Error("Another tab holds the saved games."));
});
const finished = (work) => new Promise((good, bad) => {
  work.oncomplete = good;
  work.onabort = () => bad(work.error ?? new Error("The browser did not keep the saved game."));
});
const text = (bytes) => {
  let all = "";
  for (let k = 0; k < bytes.length; k += 8192) all += String.fromCharCode(...bytes.subarray(k, k + 8192));
  return btoa(all);
};
const bytes = (from) => Uint8Array.from(atob(from), (c) => c.charCodeAt(0));

export class Saves {
  static async open(game, tell = () => {}) {
    const place = location.pathname.replace(/[^/]*$/, "");
    const saves = new Saves(game, `skald ${place} ${game}`, tell);
    try {
      const request = indexedDB.open(saves.name, 1);
      request.onupgradeneeded = () => request.result.createObjectStore(STORE);
      saves.base = await answer(request);
      saves.mine = await saves.alone();
      await saves.read();
      if (!saves.mine) saves.say(TWICE);
    } catch (error) {
      console.warn("The browser keeps no saved games:", error);
      saves.mine = false;
      saves.say(NONE);
    }
    return saves;
  }
  constructor(game, name, tell) {
    [this.game, this.name, this.tell, this.mine, this.problem] = [game, name, tell, false, null];
    [this.files, this.waiting, this.work] = [new Map(), new Map(), null];
  }
  say(problem) {
    if (problem === this.problem) return;
    this.problem = problem;
    this.tell(problem);
  }
  alone() {
    if (!navigator.locks) return true;
    return new Promise((good) => {
      const hold = () => new Promise(() => good(true));
      navigator.locks.request(this.name, { signal: AbortSignal.timeout(PATIENCE) }, hold).catch(() => good(false));
    });
  }
  async read() {
    const store = this.base.transaction(STORE).objectStore(STORE);
    const [names, files] = await Promise.all([answer(store.getAllKeys()), answer(store.getAll())]);
    this.files = new Map(names.map((name, k) => [name, files[k]]));
  }
  give(skald) {
    const keep = new skald.Keep();
    for (const [name, file] of this.files) keep.put(name, file.bytes, file.when);
    keep.begin((name, kept, when) => this.change(name, kept && { bytes: kept, when }));
  }
  change(name, file) {
    if (this.closed) return;
    if (file) this.files.set(name, file);
    else this.files.delete(name);
    if (!this.mine) return;
    this.waiting.set(name, file);
    this.work ??= Promise.resolve().then(() => this.write());
  }
  async write() {
    if (!this.asked) this.asked = navigator.storage?.persist?.().catch(() => false) ?? true;
    while (this.waiting.size) {
      const now = this.waiting;
      this.waiting = new Map();
      try {
        const work = this.base.transaction(STORE, "readwrite", { durability: "strict" });
        const store = work.objectStore(STORE);
        for (const [name, file] of now) file ? store.put(file, name) : store.delete(name);
        await finished(work);
        this.say(null);
      } catch (error) {
        console.warn("The saved game could not be written:", error);
        this.waiting = new Map([...now, ...this.waiting]);
        this.say(error?.name === "QuotaExceededError" ? FULL : NONE);
        await new Promise((go) => setTimeout(go, AGAIN));
      }
    }
    this.work = null;
  }
  file() {
    const files = [...this.files].map(([name, { bytes: all, when }]) => [name, when, text(all)]);
    return new Blob([JSON.stringify({ kind: KIND, game: this.game, files })], { type: "application/json" });
  }
  to_file() {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(this.file());
    link.download = `${this.game}.saves.json`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60000);
  }
  async from_file(file) {
    const strange = () => new Error(`${file.name ?? "This file"} holds no saved games of this game.`);
    const all = await file.text().then(JSON.parse).catch(() => { throw strange(); });
    if (all?.kind !== KIND || all.game !== this.game || !Array.isArray(all.files)) throw strange();
    if (!this.mine) throw new Error(this.problem ?? TWICE);
    const files = all.files.map(([name, when, from]) => [String(name), { bytes: bytes(from), when: Number(when) }]);
    this.closed = true;
    this.waiting.clear();
    await this.work;
    const work = this.base.transaction(STORE, "readwrite", { durability: "strict" });
    const store = work.objectStore(STORE);
    store.clear();
    for (const [name, one] of files) store.put(one, name);
    await finished(work);
  }
}
