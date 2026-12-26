import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { test } from "node:test";

const later = (act) => setTimeout(act, 0);
const disks = new Map();
let full = false;
const request = (value) => {
  const r = { result: value };
  later(() => r.onsuccess?.());
  return r;
};
const base = (disk) => ({
  createObjectStore() {},
  transaction() {
    const [work, next] = [{}, new Map(disk)];
    const store = {
      getAllKeys: () => request([...disk.keys()]),
      getAll: () => request([...disk.values()]),
      put: (file, name) => next.set(name, structuredClone(file)),
      delete: (name) => next.delete(name),
      clear: () => next.clear(),
    };
    later(() => {
      if (full) {
        work.error = Object.assign(new Error("full"), { name: "QuotaExceededError" });
        return work.onabort?.();
      }
      disk.clear();
      next.forEach((file, name) => disk.set(name, file));
      work.oncomplete?.();
    });
    return Object.assign(work, { objectStore: () => store });
  },
});
const held = new Set();
const locks = {
  request: async (name, { signal }, hold) => {
    if (held.has(name)) return new Promise((_, bad) => { signal.onabort = () => bad(signal.reason); });
    held.add(name);
    return hold();
  },
};
Object.assign(globalThis, {
  location: { pathname: "/mill/index.html" },
  indexedDB: {
    open: (name) => {
      if (!disks.has(name)) disks.set(name, new Map());
      return request(base(disks.get(name)));
    },
  },
});
Object.defineProperty(globalThis, "navigator", { value: { locks }, configurable: true });
console.warn = () => {};

const { Saves } = await import("./draw/page/saves.js");
const { Packs } = await import("./draw/page/packs.js");
class Keep {
  static last;
  constructor() { this.files = []; Keep.last = this; }
  put(...file) { this.files.push(file); }
  begin(told) { this.told = told; }
}
const bytes = (...all) => Uint8Array.from(all);
const closed = () => held.clear();

test("what the game writes is there after the page was loaded again", async () => {
  const saves = await Saves.open("mill");
  saves.give({ Keep });
  Keep.last.told("mill/a.tmp", bytes(1, 2), 7);
  Keep.last.told("mill/a.save", bytes(1, 2), 7);
  Keep.last.told("mill/a.tmp", undefined, undefined);
  await saves.work;
  closed();
  const again = await Saves.open("mill");
  again.give({ Keep });
  assert.deepEqual(Keep.last.files, [["mill/a.save", bytes(1, 2), 7]]);
  assert.equal(again.problem, null);
  closed();
});
test("only one tab writes, and the other one says so", async () => {
  const [one, said] = [await Saves.open("two"), []];
  const two = await Saves.open("two", (text) => said.push(text));
  assert.ok(one.mine && !two.mine && said[0].includes("another tab"));
  two.change("two/a", { bytes: bytes(1), when: 1 });
  assert.equal(two.work, null);
  await assert.rejects(two.from_file(one.file()), /another tab/);
  closed();
});
test("a full browser is reported, and the save follows when there is room", async (t) => {
  t.mock.timers.enable({ apis: [] });
  const [said, real] = [[], globalThis.setTimeout];
  const saves = await Saves.open("full", (text) => said.push(text));
  globalThis.setTimeout = (act, ms) => real(act, Math.min(ms, 5));
  full = true;
  saves.change("full/a", { bytes: bytes(1), when: 1 });
  while (!said.length) await new Promise((go) => real(go, 2));
  assert.match(said[0], /no room/);
  saves.change("full/a", { bytes: bytes(2), when: 2 });
  full = false;
  await saves.work;
  globalThis.setTimeout = real;
  assert.equal(said.at(-1), null);
  assert.deepEqual([...disks.get("skald /mill/ full")], [["full/a", { bytes: bytes(2), when: 2 }]]);
  closed();
});
test("saves go into a file and come back, but not into another game", async () => {
  const saves = await Saves.open("move");
  const all = new Uint8Array(20000).map((_, k) => k);
  saves.change("move/a", { bytes: all, when: 3 });
  await saves.work;
  const file = saves.file();
  saves.change("move/a");
  await saves.from_file(file);
  closed();
  const again = await Saves.open("move");
  assert.deepEqual(again.files.get("move/a"), { bytes: all, when: 3 });
  closed();
  const other = await Saves.open("other");
  await assert.rejects(other.from_file(file), /no saved games of this game/);
  await assert.rejects(other.from_file(new Blob(["x"])), /no saved games of this game/);
  closed();
});

const sum = (b) => createHash("sha256").update(b).digest("hex");
const pack = (file, b) => ({ file, id: "0", from: `packs/${file}`, size: b.length, sum: sum(b) });
const served = new Map();
globalThis.crypto ??= webcrypto;
globalThis.fetch = async (url) => {
  const next = served.get(url.pathname.split("/page/")[1]);
  const b = Array.isArray(next) ? (next.length > 1 ? next.shift() : next[0]) : next;
  return b ? new Response(b) : new Response("", { status: 404 });
};
const files = { base: bytes(1, 2, 3), mill: bytes(4, 5), cave: bytes(6), top: bytes(7) };
const game = (packs) => new TextEncoder().encode(JSON.stringify({ game: "g", start: "mill", packs }));

test("the start scene comes first, the wanted one next, all with progress", async () => {
  const names = { "base.skp": files.base, "scene-cave.2.skp": files.cave, "scene-mill.skp": files.mill, "scene-top.skp": files.top };
  for (const [name, b] of Object.entries(names)) served.set(`packs/${name}`, b);
  served.set("game.json", game(Object.entries(names).map(([name, b]) => pack(name, b))));
  const [got, told] = [[], []];
  const skald = { mount: (text) => got.push(JSON.parse(text).game), pack: (name) => got.push(name) };
  const packs = await Packs.open("game.json", (done, all) => told.push([done, all]));
  await packs.give(skald);
  assert.deepEqual([got[0], got.slice(1).sort()], ["g", ["base.skp", "scene-mill.skp"]]);
  assert.deepEqual(told.at(-1), [5, 5]);
  packs.want("top");
  await packs.later(skald);
  assert.deepEqual(got.slice(3), ["scene-top.skp", "scene-cave.2.skp"]);
});
test("a damaged file is loaded again, and a sentence comes if it stays so", async () => {
  const real = globalThis.setTimeout;
  globalThis.setTimeout = (act) => real(act, 0);
  served.set("game.json", game([pack("base.skp", files.base)]));
  const skald = { mount() {}, pack: (_, b) => { skald.got = b; } };
  let done;
  served.set("packs/base.skp", [bytes(1, 2), bytes(1, 2, 9), files.base]);
  await (await Packs.open("game.json", (n) => { done = n; })).give(skald);
  assert.deepEqual([skald.got, done], [files.base, 3]);
  served.set("packs/base.skp", bytes(1, 2, 9));
  await assert.rejects((await Packs.open("game.json")).give(skald), /base.skp could not be loaded: its content/);
  globalThis.setTimeout = real;
});
