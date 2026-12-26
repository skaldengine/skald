import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFileSync } from "node:fs";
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
const { needs, plain } = await import("./draw/page/needs.js");
const { lean, letters } = await import("./draw/page/thumbs.js");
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

test("a file that cannot be taken in changes nothing, and the game goes on saving", async () => {
  const saves = await Saves.open("tight");
  const [old, other] = [{ bytes: bytes(1), when: 1 }, { bytes: bytes(2), when: 2 }];
  saves.change("tight/a", old);
  await saves.work;
  const file = saves.file();
  const disk = disks.get("skald /mill/ tight");
  const [kind, game] = ["skald saves 1", "tight"];
  for (const files of [undefined, [7], [["a", null, "AQ=="]], [["a", 1, "?"]]]) {
    const bad = new Blob([JSON.stringify({ kind, game, files })]);
    await assert.rejects(saves.from_file(bad), /no saved games of this game/);
  }
  full = true;
  await assert.rejects(saves.from_file(file), /no room left.*still there/);
  full = false;
  assert.deepEqual([...disk], [["tight/a", old]]);
  saves.change("tight/b", other);
  await saves.work;
  assert.deepEqual([...disk], [["tight/a", old], ["tight/b", other]]);
  closed();
});

const sum = (b) => createHash("sha256").update(b).digest("hex");
const pack = (file, b) => ({ file, id: "0", from: `packs/${file}`, size: b.length, sum: sum(b) });
const served = new Map();
globalThis.crypto ??= webcrypto;
globalThis.fetch = async (url, { signal } = {}) => {
  const next = served.get(url.pathname.split("/page/")[1]);
  const b = Array.isArray(next) ? (next.length > 1 ? next.shift() : next[0]) : next;
  if (b === "silent") return new Promise((_, bad) => { signal.onabort = () => bad(signal.reason); });
  if (b === "offline") throw new TypeError("Failed to fetch");
  return b ? new Response(b) : new Response("", { status: 404 });
};
const files = { base: bytes(1, 2, 3), mill: bytes(4, 5), cave: bytes(6), top: bytes(7) };
const game = (packs) => new TextEncoder().encode(JSON.stringify({ game: "g", start: "mill", packs }));

test("the start scene comes first, the wanted one next, all with progress", async () => {
  const names = {
    "base.skp": files.base, "scene-cave.2.skp": files.cave, "scene-mill.skp": files.mill, "scene-top.skp": files.top,
  };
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
  globalThis.setTimeout = (act, ms) => real(act, ms < 20000 ? 0 : ms);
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
test("a pack that does not come is told and asked for again until it is there", async () => {
  const real = globalThis.setTimeout;
  globalThis.setTimeout = (act, ms) => real(act, ms / 1000);
  const list = [pack("base.skp", files.base), pack("scene-cave.skp", files.cave), pack("scene-top.skp", files.top)];
  served.set("game.json", game(list));
  served.set("packs/scene-top.skp", files.top);
  served.set("packs/scene-cave.skp", [null, "offline", "silent", bytes(9), files.cave]);
  const [got, told] = [[], []];
  const packs = await Packs.open("game.json");
  packs.want("cave");
  const rest = packs.later({ pack: (name, b) => got.push([name, ...b]) });
  while (packs.others.length || got.length < 2) {
    const now = packs.trouble("cave");
    if (now && told.at(-1) !== now) told.push(now);
    await new Promise((go) => real(go, 1));
  }
  await rest;
  const why = told.map((text) => text.match(/could not be loaded: ([^.]*)\. The game waits/)[1]);
  assert.deepEqual(why, [
    "the server answered 404", "the server cannot be reached", "the server sends nothing any more",
    "its content is not the right one",
  ]);
  assert.deepEqual([got, packs.trouble("cave")], [[["scene-cave.skp", 6], ["scene-top.skp", 7]], undefined]);
  globalThis.setTimeout = real;
});
test("a browser that cannot show the game says what to do", async () => {
  const said = async (secure, gpu) => {
    globalThis.isSecureContext = secure;
    navigator.gpu = gpu;
    return needs().then(() => "", (error) => error.message);
  };
  assert.match(await said(false), /https:\/\//);
  assert.match(await said(true), /no WebGPU\. Update the browser, or open this page in a current Chrome or Edge/);
  assert.match(await said(true, { requestAdapter: async () => null }), /graphics acceleration/);
  assert.equal(await said(true, { requestAdapter: async () => ({}) }), "");
  assert.match(plain(new WebAssembly.CompileError("x")), /cannot read the program of the game \(x\)\. Update/);
  assert.equal(plain(new Error("y")), "y");
});
test("a thumb leans the stick at most as far as it goes, and up is up", () => {
  assert.deepEqual(lean([100, 100], [150, 100], 100), [0.5, -0]);
  assert.deepEqual(lean([100, 100], [100, -200], 100), [0, 1]);
  assert.equal(Math.hypot(...lean([0, 0], [500, 500], 60)).toFixed(6), "1.000000");
  assert.ok(letters("Interact") < letters("Light attack") && letters("Up") === 0.26);
});
test("the page allows exactly the one script that stands in it", () => {
  const from = new URL("../../crates/skald-cli/src/tools/build/web/index.html", import.meta.url);
  const page = readFileSync(from, "utf8").replaceAll("\r\n", "\n");
  const [, own] = page.match(/<script>([^]*?)<\/script>/);
  const allowed = createHash("sha256").update(own).digest("base64");
  assert.deepEqual(page.match(/sha256-[^']*/g), [`sha256-${allowed}`]);
  assert.ok(own.includes("skald play --web"));
});
