// Everything here is optional: without JavaScript the site shows still pictures and has no search.
const $ = (s, e = document) => e.querySelector(s);

// Hero video: only if motion is welcome, and it can be paused
const film = $("#loop"), hold = $("#pause");
if (film) {
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  const show = () => (hold.textContent = film.paused ? "Play video" : "Pause video");
  const play = () => {
    if (!film.src) film.src = film.dataset.src;
    film.play().catch(() => {});
  };
  film.onplay = () => film.classList.add("on");
  film.onplaying = film.onpause = show;
  hold.onclick = () => (film.paused ? play() : film.pause());
  hold.hidden = false;
  show();
  if (!calm.matches && !navigator.connection?.saveData) play();
  calm.onchange = () => calm.matches && film.pause();
}

// Contents: closed at first on small screens
const menu = $(".side details");
if (menu && matchMedia("(max-width: 60rem)").matches) menu.open = false;

// Current section in the right column
const toc = new Map([...document.querySelectorAll(".toc a")].map((a) => [a.hash.slice(1), a]));
if (toc.size) {
  const heads = [...toc.keys()].map((i) => document.getElementById(i));
  let last;
  const mark = () => {
    let now = heads[0];
    for (const h of heads) if (h.getBoundingClientRect().top < 120) now = h;
    if (now === last) return;
    last && toc.get(last.id).removeAttribute("aria-current");
    const a = toc.get(now.id);
    a.setAttribute("aria-current", "true");
    const box = $(".toc");
    if (a.offsetTop < box.scrollTop || a.offsetTop > box.scrollTop + box.clientHeight - 40) box.scrollTop = a.offsetTop - 80;
    last = now;
  };
  addEventListener("scroll", mark, { passive: true });
  mark();
}

// Search
const form = $("#search");
if (form) {
  const q = $("#q"), list = $("#found");
  let index, at = -1;
  form.hidden = false;
  const load = () => (index ??= fetch("search.json").then((r) => r.json()));
  const mark = (el, text, words) => {
    const rx = new RegExp("(" + words.map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|") + ")", "gi");
    text.split(rx).forEach((t, i) => {
      if (i % 2) el.append(Object.assign(document.createElement("mark"), { textContent: t }));
      else el.append(t);
    });
  };
  const close = () => {
    list.hidden = true;
    q.setAttribute("aria-expanded", "false");
    q.removeAttribute("aria-activedescendant");
    at = -1;
  };
  const pick = (n) => {
    const all = [...list.querySelectorAll("a")];
    if (!all.length) return;
    all[at]?.setAttribute("aria-selected", "false");
    at = (n + all.length) % all.length;
    all[at].setAttribute("aria-selected", "true");
    all[at].scrollIntoView({ block: "nearest" });
    q.setAttribute("aria-activedescendant", all[at].id);
  };
  const find = async () => {
    const words = q.value.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return close();
    const hits = [];
    for (const [url, page, head, text] of await load()) {
      const [p, h, t] = [page, head, text].map((s) => s.toLowerCase());
      let score = 0;
      for (const w of words) {
        const s = (h.includes(w) ? 20 : 0) + (h.split(/\W+/).includes(w) ? 20 : 0) + (p.includes(w) ? 6 : 0) + Math.min(5, t.split(w).length - 1);
        if (!s) { score = 0; break; }
        score += s;
      }
      if (score) hits.push([score, url, page, head, text]);
    }
    hits.sort((a, b) => b[0] - a[0]);
    list.replaceChildren();
    at = -1;
    for (const [i, [, url, page, head, text]] of hits.slice(0, 12).entries()) {
      const li = document.createElement("li"), a = document.createElement("a");
      li.role = "none";
      Object.assign(a, { href: url, id: "hit" + i, role: "option", tabIndex: -1 });
      const b = document.createElement("strong"), s = document.createElement("span"), w = document.createElement("small");
      mark(b, head || page, words);
      w.textContent = head ? page : "";
      const k = Math.max(0, Math.min(...words.map((x) => text.toLowerCase().indexOf(x)).filter((x) => x >= 0), 1e9) - 40);
      mark(s, (k > 0 && k < 1e8 ? "… " : "") + text.slice(k < 1e8 ? k : 0, (k < 1e8 ? k : 0) + 130), words);
      a.append(b, w, s);
      li.append(a);
      list.append(li);
    }
    if (!hits.length) list.append(Object.assign(document.createElement("li"), { textContent: "Nothing found", className: "none" }));
    list.hidden = false;
    q.setAttribute("aria-expanded", "true");
  };
  q.onfocus = load;
  q.oninput = find;
  q.onkeydown = (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      pick(at + (e.key === "ArrowDown" ? 1 : at < 0 ? 0 : -1));
    } else if (e.key === "Escape") {
      close();
      q.blur();
    }
  };
  form.onsubmit = (e) => {
    e.preventDefault();
    const all = list.querySelectorAll("a");
    (all[at] ?? all[0])?.click();
  };
  list.onclick = close;
  addEventListener("click", (e) => form.contains(e.target) || close());
  addEventListener("keydown", (e) => {
    if (e.key === "/" && !e.ctrlKey && !e.metaKey && !/INPUT|TEXTAREA/.test(document.activeElement.tagName)) {
      e.preventDefault();
      q.focus();
    }
  });
}
