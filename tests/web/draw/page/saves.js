const STORE = "files";
const PATIENCE = 1500;
const AGAIN = 5000;
const KIND = "skald saves 1";
const TWICE = "This game is open in another tab, and only that one keeps saved games. Close it and load this page again.";
const FULL = "The browser has no room left, so what you play now is not saved. Free some space on this computer, or keep "
  + "your saved games as a file. The game tries again by itself.";
const TIGHT = "The browser has no room left for the saved games of this file. Free some space on this computer and load "
  + "the file again. What was saved before is still there.";
const FULL_AT_ONCE = "The browser has no room left, so the game is not saved. Free some space on this computer and load "
  + "the page again.";
const NONE = "This browser keeps nothing for this page, so the game is not saved. Private windows often do that.";

const full = (error) => error?.name === "QuotaExceededError";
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
      saves.say(full(error) ? FULL_AT_ONCE : NONE);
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
    this.go_on();
  }
  go_on() {
    this.work ??= Promise.resolve().then(() => this.write());
  }
  async write() {
    if (!this.asked) this.asked = navigator.storage?.persist?.().catch(() => false) ?? true;
    while (this.waiting.size && !this.closed) {
      const now = this.waiting;
      this.waiting = new Map();
      try {
        const work = this.base.transaction(STORE, "readwrite", { durability: "strict" });
        const store = work.objectStore(STORE);
        for (const [name, file] of now) file ? store.put(file, name) : store.delete(name);
        work.commit?.();
        await finished(work);
        this.say(null);
      } catch (error) {
        console.warn("The saved game could not be written:", error);
        this.waiting = new Map([...now, ...this.waiting]);
        this.say(full(error) ? FULL : NONE);
        await new Promise((go) => {
          this.wake = go;
          setTimeout(go, AGAIN);
        });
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
    const files = await file.text().then((all) => this.read_file(JSON.parse(all))).catch(() => { throw strange(); });
    if (!this.mine) throw new Error(this.problem ?? TWICE);
    this.closed = true;
    this.wake?.();
    await this.work;
    try {
      const work = this.base.transaction(STORE, "readwrite", { durability: "strict" });
      const store = work.objectStore(STORE);
      store.clear();
      for (const [name, one] of files) store.put(one, name);
      await finished(work);
    } catch (error) {
      console.warn("The saved games of the file could not be written:", error);
      this.closed = false;
      if (this.waiting.size) this.go_on();
      throw new Error(full(error) ? TIGHT : NONE);
    }
  }
  read_file({ kind, game, files }) {
    if (kind !== KIND || game !== this.game) throw new Error("another game");
    return files.map(([name, when, from]) => {
      if (typeof name !== "string" || !Number.isFinite(when)) throw new Error("a strange file");
      return [name, { bytes: bytes(from), when }];
    });
  }
}
