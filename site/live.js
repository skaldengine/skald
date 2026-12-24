// The two pictures that answer to the hand: the lantern in the temple and the sun over the valley.
// Each is a set of real pictures from Skald, one per place of the light. Between them, the nearest ones are blended.
// Without JavaScript, or without the pictures, a still stands there and everything can be read.
(() => {
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const thrifty = Boolean(navigator.connection?.saveData);
  const clamp = (v, a, b) => Math.min(b, Math.max(a, v));

  // Keeps the files as they came and only the last few unpacked, so that the memory stays small
  class Shelf {
    constructor(base, room, ready) {
      Object.assign(this, { base, room, ready, files: new Map(), open: new Map() });
    }
    file(name) {
      if (!this.files.has(name)) {
        const get = fetch(`${this.base}${name}.avif`).then((r) => (r.ok ? r.blob() : Promise.reject(r.status)));
        get.catch(() => this.files.delete(name));
        this.files.set(name, get);
      }
      return this.files.get(name);
    }
    // The picture, or nothing yet. Asking for it brings it
    take(name) {
      const has = this.open.get(name);
      if (has) {
        this.open.delete(name);
        this.open.set(name, has); // the last one used is the last one to go
        return has.width ? has : null;
      }
      this.open.set(name, {});
      this.file(name)
        .then((b) => createImageBitmap(b))
        .then((b) => {
          this.open.set(name, b);
          for (const [old, pic] of this.open) {
            if (this.open.size <= this.room) break;
            if (!pic.width) continue;
            pic.close();
            this.open.delete(old);
          }
          this.ready();
        })
        .catch(() => this.open.delete(name));
      return null;
    }
    // Fetches the rest in the background, a few at a time
    async fill(names) {
      const rest = [...names];
      const one = async () => {
        for (let n; (n = rest.shift()); ) await this.file(n).catch(() => {});
      };
      await Promise.all([one(), one(), one(), one()]);
    }
  }

  // Draws several pictures over each other so that each counts as much as its weight
  const blend = (canvas, parts) => {
    const g = canvas.getContext("2d");
    let sum = 0;
    for (const [pic, w] of parts) {
      if (!pic || w < 0.004) continue;
      sum += w;
      g.globalAlpha = w / sum;
      g.drawImage(pic, 0, 0, canvas.width, canvas.height);
    }
    if (sum) canvas.hidden = false;
    return sum > 0;
  };

  // Runs `step(seconds)` on every frame while the section can be seen
  const loop = (section, step) => {
    let on = false, last = 0;
    const run = (t) => {
      if (!on) return;
      step(Math.min((t - last) / 1000, 0.1));
      last = t;
      requestAnimationFrame(run);
    };
    new IntersectionObserver(([e]) => {
      if (e.isIntersecting && !on) requestAnimationFrame((t) => ((last = t), run(t)));
      on = e.isIntersecting;
    }).observe(section);
  };

  // ---- The lantern: 16 places across, 8 down, on a plane in front of the camera
  const hero = document.querySelector("#light[data-frames]");
  if (hero) {
    const [ACROSS, DOWN, TOP, HIGH] = [16, 8, 0.03, 0.7];
    const canvas = hero.querySelector("canvas"), glow = hero.querySelector(".lantern");
    let fresh = true;
    const shelf = new Shelf(hero.dataset.frames, 26, () => (fresh = true));
    const at = { x: 0.53, y: 0.46 }, to = { ...at };
    let own = 0, clock = 0, seen = "", shown = false;

    // Where the picture lies in the section: it covers it, `--at` says which part shows
    const area = () => {
      const { clientWidth: w, clientHeight: h } = hero.querySelector(".stage"), k = Math.max(w / 16, h / 9);
      const share = parseFloat(getComputedStyle(hero).getPropertyValue("--at")) / 100;
      return { w: k * 16, h: k * 9, x: (w - k * 16) * share, y: (h - k * 9) / 2 };
    };
    let box = area();
    addEventListener("resize", () => ((box = area()), (seen = "")));
    hero.addEventListener("pointermove", (e) => {
      const r = hero.getBoundingClientRect();
      to.x = clamp((e.clientX - r.left - box.x) / box.w, 0.02, 0.98);
      to.y = clamp((e.clientY - r.top - box.y) / box.h, TOP, TOP + HIGH);
      own = 6; // seconds until the lantern wanders by itself again
    });

    const draw = () => {
      const fx = clamp(at.x * ACROSS - 0.5, 0, ACROSS - 1), fy = clamp((at.y - TOP) / HIGH, 0, 1) * (DOWN - 1);
      const x = Math.min(Math.floor(fx), ACROSS - 2), y = Math.min(Math.floor(fy), DOWN - 2);
      const u = fx - x, v = fy - y;
      const parts = [[x, y, (1 - u) * (1 - v)], [x + 1, y, u * (1 - v)], [x, y + 1, (1 - u) * v], [x + 1, y + 1, u * v]];
      const drawn = blend(canvas, parts.map(([a, b, w]) => [shelf.take(`${b}-${a}`), w]));
      if (drawn && !shown) {
        shown = true;
        glow.hidden = false;
        hero.querySelector(".how").hidden = false;
        hero.dataset.live = "";
      }
    };
    loop(hero, (dt) => {
      own -= dt;
      if (own < 0 && !calm.matches) {
        clock += dt;
        to.x = 0.58 + 0.27 * Math.sin(clock * 0.42);
        to.y = 0.4 + 0.24 * Math.sin(clock * 0.61 + 0.8);
      }
      const k = 1 - Math.exp(-dt * (own > 0 ? 9 : 2.5));
      at.x += (to.x - at.x) * k;
      at.y += (to.y - at.y) * k;
      const now = `${at.x.toFixed(4)} ${at.y.toFixed(4)}`;
      if (now === seen && !fresh) return;
      seen = now;
      fresh = false;
      draw();
      glow.style.transform = `translate(${box.x + at.x * box.w}px, ${box.y + at.y * box.h}px)`;
    });

    // Every second place first, the rest follows
    const all = [...Array(ACROSS * DOWN).keys()].map((i) => [i % ACROSS, Math.floor(i / ACROSS)]);
    const rank = ([x, y]) => (x % 2) + (y % 2);
    all.sort((a, b) => rank(a) - rank(b));
    if (!thrifty) addEventListener("load", () => shelf.fill(all.map(([x, y]) => `${y}-${x}`)));
  }

  // ---- The sun: 48 pictures from dawn to night for each weather
  const day = document.querySelector("#live[data-frames]");
  if (day) {
    const COUNT = 48;
    const canvas = day.querySelector("canvas"), hour = day.querySelector("#hour"), sun = day.querySelector(".sun");
    const now = day.querySelector("#now"), sky = day.querySelector("#sky"), arc = day.querySelector(".arc");
    const [from, until] = [+hour.min, +hour.max];
    const share = { fair: 1, storm: 0, snow: 0 };
    let fresh = true, touched = false, near = false, at = +hour.value, way = 1, last = "";
    const shelf = new Shelf(day.dataset.frames, 14, () => (fresh = true));
    const picked = () => day.querySelector("[name=sky]:checked").value;
    const fill = () => near && !thrifty && shelf.fill([...Array(COUNT).keys()].map((i) => `${picked()}-${i}`));

    arc.hidden = false;
    day.querySelector("fieldset").hidden = false;
    hour.addEventListener("input", () => (touched = true));
    for (const r of day.querySelectorAll("[name=sky]")) {
      r.addEventListener("change", () => {
        sky.textContent = `"${picked()}"`;
        fresh = true;
        fill();
      });
    }
    new IntersectionObserver(([e], eye) => {
      if (!e.isIntersecting) return;
      near = true;
      eye.disconnect();
      fill();
    }, { rootMargin: "100%" }).observe(day);

    loop(day, (dt) => {
      if (!touched && !calm.matches) {
        // Until somebody takes the sun, the day passes by itself
        const next = +hour.value + way * dt * 0.9;
        if (next > 20.6 || next < 5.4) way = -way;
        hour.step = "any";
        hour.value = next;
      }
      at += (+hour.value - at) * (1 - Math.exp(-dt * 10));
      let moving = false;
      for (const w in share) {
        const goal = w === picked() ? 1 : 0;
        if (Math.abs(goal - share[w]) > 0.004) moving = true;
        share[w] += (goal - share[w]) * (1 - Math.exp(-dt * 6));
      }
      const place = at.toFixed(3);
      if (place === last && !moving && !fresh) return;
      last = place;
      fresh = false;
      const t = clamp((at - from) / (until - from), 0, 1), f = t * (COUNT - 1), i = Math.min(Math.floor(f), COUNT - 2);
      const parts = [];
      for (const w in share) {
        if (share[w] < 0.01) continue;
        parts.push([shelf.take(`${w}-${i}`), share[w] * (1 - f + i)], [shelf.take(`${w}-${i + 1}`), share[w] * (f - i)]);
      }
      blend(canvas, parts);
      // The same curve as the path in the drawing
      sun.style.left = `${100 * t}%`;
      sun.style.top = `${100 * ((1 - t) ** 2 - 1.6 * t * (1 - t) + t * t)}%`;
      now.textContent = at.toFixed(2);
      hour.setAttribute("aria-valuetext", `${Math.floor(at)}:${String(Math.floor((at % 1) * 60)).padStart(2, "0")}`);
    });
  }

  // ---- The starters: the choice writes the command
  const wall = document.querySelector(".starters");
  const copy = wall.querySelector("#copy"), kind = wall.querySelector("#kind");
  for (const r of wall.querySelectorAll("[name=start]")) {
    const show = () => {
      kind.textContent = r.value;
      wall.querySelector("#about").textContent = r.dataset.about;
      copy.textContent = "Copy";
    };
    r.addEventListener("change", show);
    if (r.checked) show();
  }
  copy.hidden = !navigator.clipboard;
  copy.onclick = async () => {
    await navigator.clipboard.writeText(`skald new mygame --kind ${kind.textContent}`);
    copy.textContent = "Copied";
  };
})();
